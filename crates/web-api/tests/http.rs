use axum::{body::Bytes, http::header::CONTENT_TYPE};
use axum_test::TestServer;
use rust_blog_application::BlogApplication;
use rust_blog_domain::Post;
use rust_blog_ports::PostRepository;
use rust_blog_web_api::{Snapshot, router, router_with_content};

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
    server_with_filing(posts, "")
}

fn server_with_filing(posts: Vec<Post>, icp_number: &str) -> TestServer {
    let app = BlogApplication::new(Samples(posts));
    TestServer::new(
        router(
            app,
            "http://localhost:8080".into(),
            Bytes::from_static(b"body{}"),
            icp_number.into(),
        )
        .unwrap(),
    )
    .unwrap()
}

#[tokio::test]
async fn filing_is_optional_escaped_and_only_on_the_homepage() {
    let link = r#"href="https://beian.miit.gov.cn/""#;
    for blank in ["", "   "] {
        let home = server_with_filing(vec![], blank).get("/").await;
        assert!(!home.text().contains(link));
    }

    let server =
        server_with_filing(vec![rust_blog_testkit::sample_post()], "  测试ICP备<example>  ");
    let html = server.get("/").await.text();
    let footer = html.split_once("<footer").unwrap().1.split_once("</footer>").unwrap().0;
    assert_eq!(footer.matches(link).count(), 1);
    assert!(footer.contains(">测试ICP备"));
    assert!(!footer.contains("<example>"));
    for path in ["/posts/sample", "/tags", "/about", "/missing", "/rss.xml"] {
        assert!(!server.get(path).await.text().contains(link), "{path}");
    }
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
async fn tag_index_lists_a_multi_tag_post_once_and_escapes_its_title() {
    let response = server().get("/tags").await;
    response.assert_status_ok();
    let html = response.text();
    assert_eq!(html.matches(r#"href="/posts/sample""#).count(), 1);
    assert_eq!(html.matches(r#"<time datetime="2026-05-10">May 10, 2026</time>"#).count(), 1);
    assert!(html.contains(r#"href="/tags/rust""#));
    assert!(html.contains(r#"href="/tags/web""#));
    assert!(!html.contains("<HTML>"));
}

#[tokio::test]
async fn empty_tag_index_has_no_filters() {
    let response = server_with_posts(vec![]).get("/tags").await;
    response.assert_status_ok();
    response.assert_text_contains("No posts published yet.");
    assert!(!response.text().contains("Filter by tag"));
}

#[tokio::test]
async fn each_response_uses_one_snapshot_and_the_same_request_counters() {
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    let snapshot = |posts, digest| {
        Arc::new(Snapshot::new(BlogApplication::new(Samples(posts)), Some(digest)).unwrap())
    };
    let full = snapshot(vec![rust_blog_testkit::sample_post()], "first");
    let empty = snapshot(vec![], "second");
    let reads = Arc::new(AtomicUsize::new(0));
    let calls = reads.clone();
    let server = TestServer::new(
        router_with_content(
            move || match calls.fetch_add(1, Ordering::SeqCst) {
                0..=1 => full.clone(),
                _ => empty.clone(),
            },
            "https://example.org".into(),
            Bytes::new(),
            String::new(),
        )
        .unwrap(),
    )
    .unwrap();

    let tags = server.get("/tags/rust").await;
    tags.assert_text_contains("/posts/sample");
    assert_eq!(reads.load(Ordering::SeqCst), 1);
    let before = server.get("/metrics").await;
    before.assert_text_contains("blog_posts 1");
    before.assert_text_contains(r#"blog_content_info{digest="first"} 1"#);
    server.get("/posts/sample").await.assert_status_not_found();
    server.get("/tags/rust").await.assert_status_not_found();
    assert!(!server.get("/rss.xml").await.text().contains("/posts/sample"));
    assert!(!server.get("/").await.text().contains("/posts/sample"));
    let after = server.get("/metrics").await;
    after.assert_text_contains("blog_posts 0");
    after.assert_text_contains(r#"blog_content_info{digest="second"} 1"#);
    after.assert_text_contains(r#"blog_http_requests_total{status="200"} 4"#);
    assert!(!after.text().contains("first"));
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
