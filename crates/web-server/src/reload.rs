//! The host stages immutable, verified releases and atomically renames a relative
//! symlink over `current`. Never follow that link separately for each post.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, RwLock},
    thread,
    time::Duration,
};

use anyhow::{Context, Result, ensure};
use rust_blog_application::BlogApplication;
use rust_blog_web_api::Snapshot;

use super::Catalog;

fn target(root: &Path) -> Result<String> {
    let current = root.join("current");
    let link = match fs::read_link(&current) {
        // Docker Desktop can cache the old directory entry after the host
        // replaces the symlink. Refresh that entry and retry readlink once.
        Err(error) if error.kind() == std::io::ErrorKind::InvalidInput => {
            for entry in fs::read_dir(root)? {
                if entry?.file_name() == "current" {
                    break;
                }
            }
            fs::read_link(&current)
        }
        result => result,
    }
    .context("cannot read current content link")?;
    let digest = link
        .to_str()
        .and_then(|path| path.strip_prefix("releases/"))
        .filter(|id| {
            id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        })
        .context("expected current -> releases/<lowercase SHA-256>")?;
    Ok(digest.to_owned())
}

fn load(root: &Path, digest: &str) -> Result<Arc<Snapshot>> {
    let releases = root.join("releases");
    let dir = releases.join(digest);
    ensure!(
        releases.symlink_metadata()?.is_dir() && dir.symlink_metadata()?.is_dir(),
        "release directories cannot be links"
    );
    for entry in fs::read_dir(&dir)? {
        ensure!(entry?.file_type()?.is_file(), "expected regular content files");
    }
    let app = BlogApplication::new(Catalog::load(&dir)?);
    Ok(Arc::new(Snapshot::new(app, Some(digest))?))
}

fn refresh(root: &Path, seen: &mut String, current: &RwLock<Arc<Snapshot>>) -> Result<()> {
    let digest = target(root)?;
    if digest == *seen {
        return Ok(());
    }
    let next = load(root, &digest);
    ensure!(target(root)? == digest, "content release superseded during load");
    // Releases are immutable. Do not parse a rejected bundle on every tick.
    *seen = digest;
    let next = next?;
    // Drop the previous catalog outside the write lock, even with no active readers.
    let previous = std::mem::replace(&mut *current.write().unwrap(), next);
    drop(previous);
    tracing::info!(digest = %seen, "content activated");
    Ok(())
}

pub(super) fn watch(root: PathBuf) -> Result<impl Fn() -> Arc<Snapshot> + Send + Sync + 'static> {
    let mut seen = target(&root)?;
    let initial = load(&root, &seen)?;
    ensure!(target(&root)? == seen, "content release changed during startup");
    let current = Arc::new(RwLock::new(initial));
    let weak = Arc::downgrade(&current);
    thread::Builder::new().name("content-reload".into()).spawn(move || {
        let mut last_error = None;
        loop {
            thread::sleep(Duration::from_secs(1));
            let Some(current) = weak.upgrade() else { break };
            match refresh(&root, &mut seen, &current) {
                Ok(()) => last_error = None,
                Err(error) => {
                    let message = format!("{error:#}");
                    if last_error.as_ref() != Some(&message) {
                        tracing::warn!(error = %message, "keeping previous content");
                        last_error = Some(message);
                    }
                }
            }
        }
    })?;
    Ok(move || current.read().unwrap().clone())
}

#[cfg(all(test, unix))]
mod tests {
    use std::{os::unix::fs::symlink, time::Instant};

    use super::*;
    use crate::tests::encoded;
    use rust_blog_domain::CONTENT_INDEX_FILE;

    fn point(root: &Path, link: &str) -> Result<()> {
        symlink(link, root.join("next"))?;
        fs::rename(root.join("next"), root.join("current"))?;
        Ok(())
    }

    #[test]
    fn invalid_releases_leave_the_previous_snapshot_live() -> Result<()> {
        let root = std::env::temp_dir().join(format!("blog-invalid-{}", std::process::id()));
        fs::create_dir(&root)?;
        let mut seen = "a".repeat(64);
        let first = root.join("releases").join(&seen);
        fs::create_dir_all(&first)?;
        fs::write(first.join(CONTENT_INDEX_FILE), encoded("first"))?;
        fs::write(first.join("first.html"), "first")?;
        point(&root, &format!("releases/{seen}"))?;
        let original = load(&root, &seen)?;
        let current = RwLock::new(original.clone());
        refresh(&root, &mut seen, &current)?;
        assert!(Arc::ptr_eq(&original, &current.read().unwrap()));

        // A genuine non-link must still fail after refreshing the directory entry.
        fs::remove_file(root.join("current"))?;
        fs::write(root.join("current"), format!("releases/{seen}"))?;
        assert!(refresh(&root, &mut seen, &current).is_err());
        assert!(Arc::ptr_eq(&original, &current.read().unwrap()));

        for link in ["../private", "/tmp/posts", "releases/../drafts", "releases/short"] {
            point(&root, link)?;
            assert!(refresh(&root, &mut seen, &current).is_err());
        }
        for (letter, data) in [("b", vec![1]), ("c", encoded("missing")), ("d", encoded("link"))] {
            let name = format!("releases/{}", letter.repeat(64));
            let dir = root.join(&name);
            fs::create_dir(&dir)?;
            fs::write(dir.join(CONTENT_INDEX_FILE), data)?;
            if letter == "d" {
                symlink(first.join("first.html"), dir.join("link.html"))?;
            }
            point(&root, &name)?;
            assert!(watch(root.clone()).is_err());
            assert!(refresh(&root, &mut seen, &current).is_err());
            refresh(&root, &mut seen, &current)?; // Do not retry the same bad release.
            assert!(Arc::ptr_eq(&original, &current.read().unwrap()));
        }
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[test]
    fn worker_replaces_the_snapshot_while_a_reader_holds_the_old_one() -> Result<()> {
        let root = std::env::temp_dir().join(format!("blog-worker-{}", std::process::id()));
        fs::create_dir(&root)?;
        let publish = |letter: &str| -> Result<()> {
            let name = format!("releases/{}", letter.repeat(64));
            let dir = root.join(&name);
            fs::create_dir_all(&dir)?;
            fs::write(dir.join(CONTENT_INDEX_FILE), encoded(letter))?;
            fs::write(dir.join(format!("{letter}.html")), letter)?;
            point(&root, &name)
        };
        publish("a")?;
        let read = watch(root.clone())?;
        let held = read();
        publish("b")?;
        let deadline = Instant::now() + Duration::from_secs(5);
        while Arc::ptr_eq(&held, &read()) {
            ensure!(Instant::now() < deadline, "timed out waiting for reload");
            thread::sleep(Duration::from_millis(20));
        }
        drop(read);
        fs::remove_dir_all(root)?;
        Ok(())
    }
}
