use axum::{body::Bytes, http::header::CONTENT_TYPE};
use axum_test::TestServer;
use rust_blog_application::BlogApplication;
use rust_blog_domain::Post;
use rust_blog_ports::PostRepository;
use rust_blog_web_api::router;

struct Samples(Vec<Post>);
impl PostRepository for Samples {
    fn list_posts(&self) -> &[Post] {
        &self.0
    }
}

fn server() -> TestServer {
    let app = BlogApplication::new(Samples(vec![rust_blog_testkit::sample_post()]));
    TestServer::new(
        router(app, "http://localhost:8080".into(), Bytes::from_static(b"body{}")).unwrap(),
    )
    .unwrap()
}

#[tokio::test]
async fn pages_escape_metadata_and_render_compiled_html() {
    let server = server();
    let home = server.get("/").await;
    home.assert_status_ok();
    home.assert_text_contains(r#"<html lang="en">"#);
    home.assert_text_contains("/posts/sample");
    home.assert_text_contains("May 10, 2026");
    home.assert_text_contains("/tags/rust");
    assert!(!home.text().contains("<HTML>"));
    server.get("/posts/sample").await.assert_text_contains("<p>Sample post</p>");
    server.get("/tags/rust").await.assert_text_contains("/posts/sample");
    server.get("/tags").await.assert_text_contains("/tags/rust");
    server.get("/static/blog.css").await.assert_text("body{}");
    server.get("/static/ridge.webp").await.assert_header(CONTENT_TYPE, "image/webp");
    for path in ["/posts/missing", "/tags/missing", "/missing"] {
        server.get(path).await.assert_status_not_found();
    }
}

#[tokio::test]
async fn feed_and_status_endpoints() {
    let server = server();
    let xml = server.get("/rss.xml").await;
    xml.assert_header(CONTENT_TYPE, "application/rss+xml; charset=utf-8");
    xml.assert_text_contains("<language>en</language>");
    xml.assert_text_contains("<link>http://localhost:8080/posts/sample</link>");
    xml.assert_text_contains("Sun, 10 May 2026 00:00:00 +0000");
    assert!(!xml.text().contains("A < B & C"));
    server.get("/healthz").await.assert_text("ok");
    let metrics = server.get("/metrics").await;
    metrics.assert_text_contains("blog_posts 1");
    metrics.assert_text_contains("blog_http_requests_total{status=\"200\"} 2");
}
