use std::{
    env, fs,
    os::unix::process::CommandExt,
    path::Path,
    process::Command,
    sync::{Arc, RwLock, mpsc},
    thread,
    time::Duration,
};

use anyhow::{Result, ensure};
use axum::{Router, http::StatusCode, response::Html};
use notify::{EventKind, RecursiveMode, Watcher};

use super::{CSS, POSTS, Preview, token};

pub type Current = Arc<RwLock<(Router, String)>>;

#[derive(Clone, Copy, Default, Eq, Ord, PartialEq, PartialOrd)]
enum Change {
    #[default]
    Ignore,
    Content,
    Style,
    Code,
}

fn classify(path: &Path, draft: Option<&Path>) -> Change {
    if Some(path) == draft
        || (path.parent().is_some_and(|p| p.ends_with(POSTS))
            && path.extension().is_some_and(|ext| ext == "md"))
    {
        return Change::Content;
    }
    if path.ends_with("frontend/site.css") {
        return Change::Style;
    }
    if matches!(
        path.extension().and_then(|ext| ext.to_str()),
        Some("rs" | "html" | "toml" | "bazel" | "js")
    ) {
        return Change::Code;
    }
    Change::Ignore
}

fn build(change: Change) -> Result<()> {
    let mut command = Command::new(env::var_os("BAZEL").unwrap_or_else(|| "bazel".into()));
    command.env_remove("SLUG").env_remove("RUST_BLOG_PREVIEW_ID");
    if let Some(root) = env::var_os("BAZEL_OUTPUT_USER_ROOT").filter(|s| !s.is_empty()) {
        command.arg(format!("--output_user_root={}", root.to_string_lossy()));
    }
    command.args(["build", "--config=dev", "//frontend:compile_style"]);
    if change == Change::Code {
        command.args(["//crates/tooling/blog:bin", "//crates/web-server:bin"]);
    }
    ensure!(command.status()?.success(), "Bazel build failed");
    Ok(())
}

fn snapshot(preview: &Preview) -> Result<Router> {
    preview.snapshot(Path::new(POSTS), fs::read(CSS)?.into())
}

fn update(change: Change, preview: &Preview, current: &Current) -> Result<()> {
    if change >= Change::Style {
        build(change)?;
    }
    let next = snapshot(preview)?;
    if change == Change::Code {
        // Replace only this process after a successful build. Keep the private
        // link valid through a restart but never pass its ID to Bazel.
        let mut command = Command::new("bazel-bin/crates/tooling/blog/bin");
        if let Some(id) = preview.route.strip_prefix("/__draft/") {
            command.env("RUST_BLOG_PREVIEW_ID", id);
        }
        return Err(command.args(env::args_os().skip(1)).exec().into());
    }
    let version = token()?;
    *current.write().unwrap() = (next, version);
    eprintln!("Preview updated");
    Ok(())
}

pub fn start(preview: Preview) -> Result<Current> {
    let (tx, rx) = mpsc::channel();
    let mut watcher = notify::recommended_watcher(tx)?;
    let root = env::current_dir()?;
    watcher.watch(&root.join("crates"), RecursiveMode::Recursive)?;
    for dir in [root.join(POSTS), root.join("frontend")] {
        watcher.watch(&dir, RecursiveMode::NonRecursive)?;
    }
    if let Some(path) = &preview.draft {
        watcher.watch(path.parent().unwrap(), RecursiveMode::NonRecursive)?;
    }
    let initial = snapshot(&preview).unwrap_or_else(|error| {
        eprintln!("Preview unavailable: {error:#}");
        Router::new().fallback(async || {
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Html("<body>Check the terminal, fix the article and save again.</body>"),
            )
        })
    });
    let current = Arc::new(RwLock::new((initial, token()?)));
    let state = current.clone();
    thread::spawn(move || {
        let _watcher = watcher;
        let action = |event: notify::Result<notify::Event>| match event {
            Ok(event) if matches!(event.kind, EventKind::Access(_)) => Change::Ignore,
            Ok(event) => event
                .paths
                .iter()
                .map(|path| classify(path, preview.draft.as_deref()))
                .max()
                .unwrap_or_default(),
            Err(error) => {
                eprintln!("Watch error: {error}");
                Change::Ignore
            }
        };
        let mut pending = Change::Ignore;
        while let Ok(event) = rx.recv() {
            let mut change = action(event);
            if change == Change::Ignore {
                continue;
            }
            while let Ok(more) = rx.recv_timeout(Duration::from_millis(180)) {
                change = change.max(action(more));
            }
            pending = pending.max(change);
            match update(pending, &preview, &state) {
                Ok(()) => pending = Change::Ignore,
                Err(error) => eprintln!("Keeping previous preview: {error:#}"),
            }
        }
    });
    Ok(current)
}
