use std::{
    fs::File,
    io::{Read, Seek},
    path::PathBuf,
};

use super::*;

impl Bundle {
    /// The host serializes publishers and owns the root. Staging never touches
    /// current. Publish the directory name only after writing the entire snapshot.
    pub fn stage(
        input: impl Read + Seek,
        digest: &str,
        commit: &str,
        root: &Path,
    ) -> Result<PathBuf> {
        let bundle = Self::verify(input, digest, commit)?;
        fs::create_dir_all(root)?;
        ensure!(root.symlink_metadata()?.is_dir(), "expected a real release root");
        let releases = root.join("releases");
        fs::create_dir_all(&releases)?;
        ensure!(releases.symlink_metadata()?.is_dir(), "expected a real releases directory");
        let dest = releases.join(digest);
        match dest.symlink_metadata() {
            Ok(_) => {
                // A retry may reuse an intact release, never overwrite a damaged one.
                Self::load_release(&dest, digest)?;
                return Ok(dest);
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }

        let tmp = releases.join(format!(".{digest}-{}", std::process::id()));
        fs::create_dir(&tmp)?;
        let write = || -> Result<()> {
            for (name, data) in bundle.files() {
                File::create_new(tmp.join(name))?.write_all(data)?;
            }
            fs::rename(&tmp, &dest)?;
            Ok(())
        };
        if let Err(error) = write() {
            let _ = fs::remove_dir_all(&tmp);
            return Err(error);
        }
        Ok(dest)
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::tests::encoded;
    use std::{io::Cursor, os::unix::fs::symlink};

    #[test]
    fn reject_misnamed_files_and_oversized_inputs_before_reading() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("blog-limits-{}", std::process::id()));
        fs::create_dir(&dir)?;
        let index = dir.join(CONTENT_INDEX_FILE);
        fs::write(&index, encoded(&["rust"]))?;
        fs::write(dir.join("Rust.html"), "rust")?;
        assert!(Bundle::pack(&dir, &"a".repeat(40)).is_err());
        for (path, limit) in [
            (MANIFEST, MAX_MANIFEST as u64),
            (CONTENT_INDEX_FILE, MAX_INDEX as u64),
            ("rust.html", MAX_ARCHIVE),
        ] {
            let file = dir.join(path);
            File::create(&file)?.set_len(limit + 1)?;
            assert!(check_directory(&dir).is_err());
            fs::remove_file(file)?;
        }
        fs::remove_dir_all(dir)?;
        Ok(())
    }

    #[test]
    fn verify_before_staging_and_never_change_current() -> Result<()> {
        let root = std::env::temp_dir().join(format!("blog-stage-{}", std::process::id()));
        let compiled = root.join("compiled");
        fs::create_dir_all(&compiled)?;
        fs::write(compiled.join(CONTENT_INDEX_FILE), encoded(&["rust"]))?;
        fs::write(compiled.join("rust.html"), "rust")?;
        let commit = "1".repeat(40);
        let bundle = Bundle::pack(&compiled, &commit)?;
        let digest = bundle.digest()?;
        let mut bytes = vec![];
        bundle.write(&mut bytes)?;
        let stage = |id: &str| Bundle::stage(Cursor::new(&bytes), id, &commit, &root);

        let current = root.join("current");
        symlink("releases/old", &current)?;
        let releases = root.join("releases");
        assert!(stage(&"a".repeat(64)).is_err());
        assert!(!releases.exists());
        symlink(&compiled, &releases)?;
        assert!(stage(&digest).is_err());
        fs::remove_file(&releases)?;
        let dir = stage(&digest)?;
        assert_eq!(dir, releases.join(&digest));
        assert_eq!(stage(&digest)?, dir);
        assert_eq!(Bundle::load_release(&dir, &digest)?[0].html(), "rust");

        let html = dir.join("rust.html");
        fs::hard_link(&html, root.join("other"))?;
        assert!(stage(&digest).is_err());
        fs::remove_file(root.join("other"))?;
        fs::write(&html, "changed")?;
        assert!(stage(&digest).is_err());
        assert_eq!(fs::read_to_string(&html)?, "changed");
        assert_eq!(fs::read_link(current)?, Path::new("releases/old"));
        fs::remove_dir_all(root)?;
        Ok(())
    }
}
