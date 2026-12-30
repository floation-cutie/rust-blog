//! Local authoring only. This binary is never linked into web-server.
mod author;
mod watch;

use std::{
    env, fs,
    net::Ipv4Addr,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, anyhow, ensure};
use axum::{
    Router,
    body::{Body, Bytes, to_bytes},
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

fn private_file(slug: &str, create: bool) -> Result<PathBuf> {
    ensure!(
        slug.split('-').all(|part| !part.is_empty()
            && part.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())),
        "use SLUG=lowercase-words"
    );
    let home = PathBuf::from(env::var_os("HOME").context("missing HOME")?);
    let drafts = env::current_dir()?.join("content/drafts");
    let legacy = home.join(".local/share/rust-blog/drafts");
    draft_path(&drafts, &legacy, slug, create)
}

fn draft_path(drafts: &Path, legacy: &Path, slug: &str, create: bool) -> Result<PathBuf> {
    let file = format!("{slug}.md");
    let local = drafts.join(&file);
    let old = legacy.join(&file);
    ensure!(legacy.is_absolute() && !legacy.is_symlink(), "expected a private directory");
    ensure!(
        !drafts.is_symlink() && !drafts.parent().is_some_and(Path::is_symlink),
        "content and content/drafts must be real directories"
    );
    ensure!(!local.is_symlink() && !old.is_symlink(), "expected a regular draft");

    // Never silently publish one of two drafts with the same name.
    if old.try_exists()? {
        ensure!(
            !local.try_exists()?,
            "{file} exists in content/drafts and ~/.local/share/rust-blog/drafts. Choose one before continuing."
        );
        ensure!(!create, "draft already exists at {}", old.display());
        let dir = legacy.canonicalize()?;
        ensure!(
            !dir.ancestors().any(|p| p.join(".git").exists()),
            "keep legacy drafts outside Git"
        );
        return Ok(dir.join(file));
    }
    if create && !drafts.try_exists()? {
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new().mode(0o700).create(drafts)?;
    }
    Ok(local)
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

async fn dispatch(app: Router, version: String, host: &str, request: Request) -> Response {
    if request.headers().get(header::HOST).and_then(|value| value.to_str().ok()) != Some(host) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let mut response = if request.uri().path() == "/__dev/version" {
        version.clone().into_response()
    } else {
        app.oneshot(request).await.unwrap()
    };
    if response
        .headers()
        .get(header::CONTENT_TYPE)
        .is_some_and(|v| v.as_bytes().starts_with(b"text/html"))
    {
        let body = std::mem::take(response.body_mut());
        let bytes = to_bytes(body, usize::MAX).await.unwrap();
        let script = format!(
            r#"<script data-version="{version}">{}</script></body>"#,
            include_str!("reload.js")
        );
        *response.body_mut() =
            Body::from(String::from_utf8_lossy(&bytes).replace("</body>", &script));
        response.headers_mut().remove(header::CONTENT_LENGTH);
    }
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, "no-store".parse().unwrap());
    headers.insert(header::REFERRER_POLICY, "no-referrer".parse().unwrap());
    headers.insert(header::CONTENT_SECURITY_POLICY, "default-src 'self'; script-src 'self' 'unsafe-inline'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'".parse().unwrap());
    response
}

pub async fn run() -> Result<()> {
    let draft = match env::args().nth(1).as_deref() {
        Some("dev") => None,
        Some("publish") => return author::publish(&env::var("SLUG").context("set SLUG")?),
        Some("new") => return author::new(&env::var("SLUG").context("set SLUG")?),
        Some("preview") => Some(private_file(&env::var("SLUG").context("set SLUG")?, false)?),
        _ => anyhow::bail!("use make dev or make preview SLUG=..."),
    };
    let port = match env::var("RUST_BLOG_PREVIEW_PORT") {
        Ok(value) => value.parse::<u16>()?,
        Err(_) if draft.is_some() => 8082,
        Err(_) => 8081,
    };
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await?;
    let route = if let Some(path) = &draft {
        ensure!(path.is_file() && !path.is_symlink(), "draft not found or not a regular file");
        let id = env::var("RUST_BLOG_PREVIEW_ID")
            .ok()
            .filter(|s| s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit()))
            .unwrap_or(token()?);
        format!("/__draft/{id}")
    } else {
        "/".into()
    };
    let preview = Preview { host: listener.local_addr()?.to_string(), draft, route };
    let host = preview.host.clone();
    let url = format!("http://{}{}", host, preview.route);
    let current = watch::start(preview)?;
    println!("Local preview only: {url}");
    let service = Router::new().fallback(move |request: Request| {
        let (app, version) = current.read().unwrap().clone();
        let host = host.clone();
        async move { dispatch(app, version, &host, request).await }
    });
    axum::serve(listener, service).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{Body, to_bytes};

    #[test]
    fn local_drafts_coexist_with_legacy_drafts_without_shadowing_them() -> Result<()> {
        let root = env::temp_dir().join(token()?);
        let drafts = root.join("checkout/content/drafts");
        let legacy = root.join("legacy");
        fs::create_dir_all(drafts.parent().unwrap())?;
        fs::create_dir_all(&legacy)?;
        let resolve = |create| draft_path(&drafts, &legacy, "example", create);
        let local = drafts.join("example.md");
        let old = legacy.join("example.md");

        assert_eq!(resolve(true)?, local);
        assert!(drafts.is_dir());
        fs::write(&old, "Private")?;
        assert_eq!(resolve(false)?, old.canonicalize()?);
        assert!(resolve(true).is_err());
        fs::write(&local, "Another draft")?;
        assert!(resolve(false).is_err());
        assert!(resolve(true).is_err());
        fs::remove_file(old)?;
        assert_eq!(resolve(false)?, local);
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[test]
    fn refuse_links_from_the_draft_directory_into_posts() -> Result<()> {
        use std::os::unix::fs::symlink;
        let root = env::temp_dir().join(token()?);
        let drafts = root.join("content/drafts");
        let posts = root.join("content/posts");
        fs::create_dir_all(&posts)?;
        let resolve = |create| draft_path(&drafts, &root.join("legacy"), "example", create);
        symlink(&posts, &drafts)?;
        assert!(resolve(true).is_err());
        assert!(resolve(false).is_err());
        fs::remove_file(&drafts)?;
        fs::create_dir(&drafts)?;
        symlink(posts.join("example.md"), drafts.join("example.md"))?;
        assert!(resolve(true).is_err());
        assert!(resolve(false).is_err());
        fs::remove_dir_all(root)?;
        Ok(())
    }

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
            let response = dispatch(app.clone(), "test".into(), host, request(host, url)).await;
            assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
            let body = to_bytes(response.into_body(), usize::MAX).await?;
            assert_eq!(String::from_utf8(body.to_vec())?.contains("Example"), url == "/private");
        }
        let forbidden =
            dispatch(app, "test".into(), host, request("example.org", "/private")).await;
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
