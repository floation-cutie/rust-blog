//! Local authoring only. This binary is never linked into web-server.
use std::{
    env, fs,
    net::Ipv4Addr,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, anyhow, ensure};
use axum::{
    Router,
    body::Bytes,
    extract::Request,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use rust_blog_application::BlogApplication;
use rust_blog_domain::Post;
use rust_blog_ports::PostRepository;
use tokio::net::TcpListener;
use tower::ServiceExt;

const POSTS: &str = "content/posts";
const CSS: &str = "bazel-bin/frontend/blog.css";

struct Catalog(Vec<Post>);

impl PostRepository for Catalog {
    fn list_posts(&self) -> &[Post] {
        &self.0
    }
}

fn catalog(paths: Vec<PathBuf>) -> Result<Catalog> {
    let mut posts = Vec::new();
    rust_blog_content_build::render(paths, |meta, html| {
        posts.push(Post::new(meta, html).map_err(|e| anyhow!(e))?);
        Ok(())
    })?;
    Ok(Catalog(posts))
}

fn sources(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut posts = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if entry.path().extension().is_some_and(|ext| ext == "md") {
            ensure!(entry.file_type()?.is_file(), "expected a regular Markdown file");
            posts.push(entry.path());
        }
    }
    Ok(posts)
}

fn private_file(slug: &str) -> Result<PathBuf> {
    ensure!(
        slug.split('-').all(|part| !part.is_empty()
            && part.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())),
        "use SLUG=lowercase-words"
    );
    let home = PathBuf::from(env::var_os("HOME").context("missing HOME")?);
    let dir = home.join(".local/share/rust-blog/drafts");
    ensure!(dir.is_absolute() && !dir.is_symlink(), "expected a private directory");
    let dir = dir.canonicalize().context("create ~/.local/share/rust-blog/drafts first")?;
    ensure!(!dir.starts_with(env::current_dir()?), "keep drafts outside the checkout");
    Ok(dir.join(format!("{slug}.md")))
}

fn token() -> Result<String> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(|e| anyhow!("{e}"))?;
    Ok(format!("{:032x}", u128::from_ne_bytes(bytes)))
}

struct Preview {
    host: String,
    draft: Option<PathBuf>,
    route: String,
}

impl Preview {
    fn snapshot(&self, posts: &Path, css: Bytes) -> Result<Router> {
        let site = |data, css| {
            rust_blog_web_api::router(
                BlogApplication::new(data),
                format!("http://{}", self.host),
                css,
                String::new(),
            )
        };
        let mut app = site(catalog(sources(posts)?)?, css.clone())?;
        if let Some(path) = &self.draft {
            // Only the one unguessable URL dispatches to this isolated catalog.
            // RSS, topics, home and even /posts/{slug} keep using the published one.
            if path.try_exists()? {
                ensure!(path.symlink_metadata()?.is_file(), "expected a regular draft file");
                let draft = catalog(vec![path.clone()])?;
                let slug = draft.0[0].slug();
                ensure!(path.file_stem().unwrap() == slug, "draft slug and filename must match");
                let uri = format!("/posts/{slug}").parse::<axum::http::Uri>()?;
                let private = site(draft, css)?;
                app = app.route(
                    &self.route,
                    get(move |mut request: Request| async move {
                        *request.uri_mut() = uri;
                        private.oneshot(request).await.unwrap()
                    }),
                );
            }
        }
        Ok(app)
    }
}

async fn dispatch(app: Router, host: &str, request: Request) -> Response {
    if request.headers().get(header::HOST).and_then(|value| value.to_str().ok()) != Some(host) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let mut response = app.oneshot(request).await.unwrap();
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, "no-store".parse().unwrap());
    headers.insert(header::REFERRER_POLICY, "no-referrer".parse().unwrap());
    headers.insert(header::CONTENT_SECURITY_POLICY, "default-src 'self'; script-src 'self' 'unsafe-inline'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'".parse().unwrap());
    response
}

pub async fn run() -> Result<()> {
    let draft = match env::args().nth(1).as_deref() {
        Some("dev") => None,
        Some("preview") => Some(private_file(&env::var("SLUG").context("set SLUG")?)?),
        _ => anyhow::bail!("use make dev or make preview SLUG=..."),
    };
    let port = if draft.is_some() { 8082 } else { 8081 };
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await?;
    let route = if draft.is_some() { format!("/__draft/{}", token()?) } else { "/".into() };
    let preview = Preview { host: listener.local_addr()?.to_string(), draft, route };
    let app = preview.snapshot(Path::new(POSTS), fs::read(CSS)?.into())?;
    println!("Local preview only: http://{}{}", preview.host, preview.route);
    let service = Router::new().fallback(move |request: Request| {
        let app = app.clone();
        let host = preview.host.clone();
        async move { dispatch(app, &host, request).await }
    });
    axum::serve(listener, service).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{Body, to_bytes};

    fn request(host: &str, path: &str) -> Request {
        Request::builder().uri(path).header(header::HOST, host).body(Body::empty()).unwrap()
    }

    #[tokio::test]
    async fn one_private_route_never_enters_the_public_catalog() -> Result<()> {
        let root = env::temp_dir().join(token()?);
        let posts = root.join("posts");
        fs::create_dir_all(&posts)?;
        let path = root.join("example.md");
        let text = "---\nslug: example\ntitle: Example\ndate: 2026-01-01\ntags: [rust]\nsummary: Test\n---\nPrivate sentinel";
        fs::write(&path, text)?;
        let host = "127.0.0.1:8082";
        let preview =
            Preview { host: host.into(), draft: Some(path.clone()), route: "/private".into() };
        let app = preview.snapshot(&posts, Bytes::new())?;
        for url in ["/", "/rss.xml", "/tags", "/tags/rust", "/posts/example", "/private"] {
            let response = dispatch(app.clone(), host, request(host, url)).await;
            assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
            let body = to_bytes(response.into_body(), usize::MAX).await?;
            assert_eq!(String::from_utf8(body.to_vec())?.contains("Example"), url == "/private");
        }
        let forbidden = dispatch(app, host, request("example.org", "/private")).await;
        assert_eq!(forbidden.status(), StatusCode::FORBIDDEN);
        fs::write(&path, "invalid")?;
        assert!(preview.snapshot(&posts, Bytes::new()).is_err());
        fs::remove_file(&path)?;
        let app = preview.snapshot(&posts, Bytes::new())?;
        assert_eq!(app.oneshot(request(host, "/private")).await?.status(), StatusCode::NOT_FOUND);
        fs::remove_dir_all(root)?;
        Ok(())
    }
}
