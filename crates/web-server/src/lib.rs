use std::{
    collections::BTreeSet,
    fs,
    net::Ipv4Addr,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, anyhow, ensure};
use axum::Router;
use figment::{Figment, providers::Env};
use rust_blog_application::BlogApplication;
use rust_blog_domain::{CONTENT_INDEX_FILE, Post, PostMetadata};
use rust_blog_ports::PostRepository;
use serde::Deserialize;
use tokio::net::TcpListener;

#[derive(Deserialize)]
#[serde(default)]
struct Config {
    port: u16,
    content_dir: PathBuf,
    css: PathBuf,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            port: 8080,
            content_dir: "content/published_posts".into(),
            css: "frontend/blog.css".into(),
        }
    }
}

struct Catalog(Vec<Post>);

impl PostRepository for Catalog {
    fn list_posts(&self) -> &[Post] {
        &self.0
    }
}

impl Catalog {
    fn load(dir: &Path) -> Result<Self> {
        let index = fs::read(dir.join(CONTENT_INDEX_FILE))
            .with_context(|| format!("cannot load article index from {}", dir.display()))?;
        Self::decode(&index, |slug| {
            let path = dir.join(format!("{slug}.html"));
            fs::read_to_string(&path).with_context(|| path.display().to_string())
        })
    }

    fn decode(index: &[u8], read_html: impl Fn(&str) -> Result<String>) -> Result<Self> {
        let (entries, used): (Vec<PostMetadata>, _) = bincode_next::serde::decode_from_slice(
            index,
            bincode_next::config::standard().with_limit::<{ 16 * 1024 * 1024 }>(),
        )?;
        ensure!(used == index.len(), "trailing data in content index");
        let mut posts = Vec::with_capacity(entries.len());
        let mut slugs = BTreeSet::new();
        for meta in entries {
            // Validate before using a decoded slug in a filesystem path.
            meta.validate().map_err(|e| anyhow!(e))?;
            ensure!(slugs.insert(meta.slug.clone()), "duplicate slug {}", meta.slug);
            let html = read_html(&meta.slug)?;
            posts.push(Post::new(meta, html).map_err(|e| anyhow!(e))?);
        }
        Ok(Self(posts))
    }
}

/// Bind before generating RSS URLs so an ephemeral test port is represented correctly.
pub async fn start(port_override: Option<u16>) -> Result<(TcpListener, Router)> {
    let config: Config = Figment::new().merge(Env::prefixed("BLOG_")).extract()?;
    let catalog = Catalog::load(&config.content_dir)?;
    let css = fs::read(&config.css).with_context(|| config.css.display().to_string())?;
    let listener =
        TcpListener::bind((Ipv4Addr::LOCALHOST, port_override.unwrap_or(config.port))).await?;
    let origin = format!("http://{}", listener.local_addr()?);
    let app = rust_blog_web_api::router(BlogApplication::new(catalog), origin.clone(), css.into())?;
    tracing::info!(%origin, "blog ready");
    Ok((listener, app))
}

pub async fn serve(listener: TcpListener, app: Router) -> Result<()> {
    axum::serve(listener, app).with_graceful_shutdown(shutdown()).await?;
    Ok(())
}

async fn shutdown() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        if let Ok(mut terminate) = signal(SignalKind::terminate()) {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => {},
                _ = terminate.recv() => {},
            }
            return;
        }
    }
    let _ = tokio::signal::ctrl_c().await;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encoded(slug: &str) -> Vec<u8> {
        let meta = PostMetadata {
            slug: slug.into(),
            title: "Rust".into(),
            date: "2026-04-01".into(),
            tags: vec!["rust".into()],
            summary: "Rust post".into(),
        };
        bincode_next::serde::encode_to_vec([meta].as_slice(), bincode_next::config::standard())
            .unwrap()
    }

    #[test]
    fn load_only_valid_indexed_fragments() {
        let catalog =
            Catalog::decode(&encoded("rust"), |slug| Ok(format!("<p>{slug}</p>"))).unwrap();
        let app = BlogApplication::new(catalog);
        assert_eq!(app.list_posts_by_tag("rust")[0].html(), "<p>rust</p>");
        assert!(Catalog::decode(&encoded("../bad"), |_| panic!("invalid path read")).is_err());
        assert!(Catalog::decode(&encoded("missing"), |_| anyhow::bail!("missing")).is_err());
        assert!(Catalog::decode(&[1, 2, 3], |_| panic!("bad index")).is_err());
    }
}
