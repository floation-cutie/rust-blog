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
    server_with_posts(vec![rust_blog_testkit::sample_post()])
}

fn server_with_posts(posts: Vec<Post>) -> TestServer {
    let app = BlogApplication::new(Samples(posts));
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
    server.get("/static/blog.css").await.assert_text("body{}");
    for path in ["/posts/missing", "/tags/missing", "/missing"] {
        server.get(path).await.assert_status_not_found();
    }
}

#[tokio::test]
async fn topic_index_links_each_matching_post_and_escapes_its_title() {
    let response = server().get("/tags").await;
    response.assert_status_ok();
    let html = response.text();
    for label in ["rust", "web"] {
        assert!(html.contains(&format!(r##"href="#topic-{label}""##)));
        assert!(html.contains(&format!(r#"id="topic-{label}""#)));
        assert!(html.contains(&format!(r#"href="/tags/{label}""#)));
    }
    assert_eq!(html.matches(r#"href="/posts/sample""#).count(), 2);
    assert_eq!(html.matches(r#"<time datetime="2026-05-10">May 10, 2026</time>"#).count(), 2);
    assert!(!html.contains("<HTML>"));
}

#[tokio::test]
async fn empty_topic_index_has_no_jump_links() {
    let response = server_with_posts(vec![]).get("/tags").await;
    response.assert_status_ok();
    response.assert_text_contains("No posts published yet.");
    assert!(!response.text().contains("#topic-"));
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
