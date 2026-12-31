mod reload;

use std::{
    collections::BTreeSet,
    fs,
    net::{IpAddr, Ipv4Addr, SocketAddr},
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
use url::Url;

#[derive(Deserialize)]
#[serde(default)]
struct Config {
    bind_addr: IpAddr,
    port: u16,
    public_origin: Option<String>,
    icp_number: String,
    content_dir: Option<PathBuf>,
    content_root: Option<PathBuf>,
    css: PathBuf,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            bind_addr: Ipv4Addr::LOCALHOST.into(),
            port: 8080,
            public_origin: None,
            icp_number: String::new(),
            content_dir: None,
            content_root: None,
            css: "frontend/blog.css".into(),
        }
    }
}

impl Config {
    fn socket_addr(&self) -> SocketAddr {
        SocketAddr::new(self.bind_addr, self.port)
    }

    fn rss_origin(&self, listen_addr: SocketAddr) -> Result<String> {
        let Some(value) = self.public_origin.as_deref() else {
            return Ok(format!("http://{listen_addr}"));
        };

        // Reject non-origin input before URL parsing can normalize it away.
        let base = value.strip_suffix('/').unwrap_or(value);
        let authority =
            base.strip_prefix("https://").context("BLOG_PUBLIC_ORIGIN requires HTTPS")?;
        ensure!(
            !authority.contains(['/', '\\', '@', '?', '#'])
                && !authority.contains(char::is_whitespace)
                && !authority.ends_with(':'),
            "BLOG_PUBLIC_ORIGIN must be an HTTPS origin with only a host and optional port"
        );
        let url = Url::parse(base).context("invalid BLOG_PUBLIC_ORIGIN")?;
        Ok(url.origin().ascii_serialization())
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

/// A caller running its own local server can override both the IP and port.
pub async fn start(bind_override: Option<SocketAddr>) -> Result<(TcpListener, Router)> {
    let config: Config = Figment::new().merge(Env::prefixed("BLOG_")).extract()?;
    ensure!(
        config.content_dir.is_none() || config.content_root.is_none(),
        "set only one of BLOG_CONTENT_DIR and BLOG_CONTENT_ROOT"
    );
    let css = fs::read(&config.css).with_context(|| config.css.display().to_string())?;
    let listener = TcpListener::bind(bind_override.unwrap_or(config.socket_addr())).await?;
    let listen_addr = listener.local_addr()?;
    let origin = config.rss_origin(listen_addr)?;
    let app = if let Some(root) = config.content_root {
        let current = reload::watch(root)?;
        rust_blog_web_api::router_with_content(
            current,
            origin.clone(),
            css.into(),
            config.icp_number,
        )?
    } else {
        let dir = config.content_dir.unwrap_or_else(|| "content/published_posts".into());
        rust_blog_web_api::router(
            BlogApplication::new(Catalog::load(&dir)?),
            origin.clone(),
            css.into(),
            config.icp_number,
        )?
    };
    tracing::info!(%listen_addr, %origin, "blog ready");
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

    #[test]
    fn bind_address_and_port_are_independent() {
        let defaults: Config = Figment::new().extract().unwrap();
        assert_eq!(defaults.socket_addr(), SocketAddr::from(([127, 0, 0, 1], 8080)));

        let config = Figment::new().merge(("bind_addr", "0.0.0.0")).merge(("port", 0));
        let configured: Config = config.clone().extract().unwrap();
        assert_eq!(configured.socket_addr(), SocketAddr::from(([0, 0, 0, 0], 0)));
        assert!(config.merge(("bind_addr", "127.0.0.1:80")).extract::<Config>().is_err());
    }

    #[test]
    fn rss_uses_the_bound_port_unless_a_public_origin_is_set() {
        let bound = SocketAddr::from(([127, 0, 0, 1], 43210));
        let mut config = Config { port: 0, ..Config::default() };
        assert_eq!(config.rss_origin(bound).unwrap(), "http://127.0.0.1:43210");
        config.public_origin = Some("https://Notes.Example.org:8443/".into());
        assert_eq!(config.rss_origin(bound).unwrap(), "https://notes.example.org:8443");
    }

    #[test]
    fn invalid_public_origins_fail_instead_of_falling_back_to_localhost() {
        for value in [
            "",
            "example.org",
            "http://example.org",
            "https://",
            "https:///example.org",
            "https://user:password@example.org",
            "https://example.org:99999",
            "https://example.org/posts/..",
            "https://example.org?x=1",
            "https://example.org#part",
        ] {
            let config = Config { public_origin: Some(value.into()), ..Config::default() };
            assert!(config.rss_origin(config.socket_addr()).is_err(), "{value}");
        }
    }

    pub(super) fn encoded(slug: &str) -> Vec<u8> {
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
