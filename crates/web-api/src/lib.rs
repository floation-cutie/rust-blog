use std::time::Duration;

use askama::Template;
use axum::{
    Router,
    body::Bytes,
    extract::{Path, State},
    http::{StatusCode, header::CONTENT_TYPE},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use prometheus::{IntCounterVec, IntGauge, Opts, Registry, TextEncoder};
use rust_blog_application::{BlogApplication, Topic};
use rust_blog_domain::Post;
use time::format_description::well_known::Rfc2822;
use tower_http::trace::TraceLayer;

const SITE_TITLE: &str = "Wesley's Blog";

#[derive(Clone)]
struct Site {
    app: BlogApplication,
    origin: String,
    icp_number: String,
    metrics: Registry,
}

pub fn router(
    app: BlogApplication,
    origin: String,
    css: Bytes,
    icp_number: String,
) -> Result<Router, prometheus::Error> {
    let metrics = Registry::new();
    let count = IntGauge::new("blog_posts", "Number of published articles")?;
    let status = app.status();
    count.set(status.published_posts as i64);
    metrics.register(Box::new(count))?;
    let requests =
        IntCounterVec::new(Opts::new("blog_http_requests_total", "HTTP responses"), &["status"])?;
    metrics.register(Box::new(requests.clone()))?;
    let trace = TraceLayer::new_for_http()
        .on_response(move |response: &Response, latency: Duration, _span: &tracing::Span| {
            let status = response.status();
            requests.with_label_values(&[status.as_str()]).inc();
            tracing::info!(
                status = status.as_u16(),
                duration_us = latency.as_micros() as u64,
                "request"
            );
        })
        .make_span_with(tower_http::trace::DefaultMakeSpan::new().level(tracing::Level::INFO));

    Ok(Router::new()
        .route("/", get(home))
        .route("/posts/{slug}", get(article))
        .route("/tags", get(tags))
        .route("/tags/{tag}", get(tags))
        .route("/about", get(async || page(About {})))
        .route("/rss.xml", get(feed))
        .route("/healthz", get(move || async move { status.health }))
        .route("/metrics", get(metrics_text))
        .route(
            "/static/blog.css",
            get(move || async move { ([(CONTENT_TYPE, "text/css; charset=utf-8")], css) }),
        )
        .fallback(async || error_page(StatusCode::NOT_FOUND))
        .layer(trace)
        .with_state(Site { app, origin, icp_number, metrics }))
}

#[derive(Template)]
#[template(path = "index.html")]
struct Index<'a> {
    posts: &'a [Post],
    icp_number: &'a str,
}

#[derive(Template)]
#[template(path = "article.html")]
struct Article<'a> {
    post: &'a Post,
}

#[derive(Template)]
#[template(path = "tags.html")]
struct Tags<'a> {
    posts: Vec<&'a Post>,
    topics: Vec<Topic<'a>>,
    total: usize,
    tag: Option<&'a str>,
}

const TOPIC_DATE: &[time::format_description::BorrowedFormatItem<'static>] =
    time::macros::format_description!("[month repr:short] [day padding:none], [year]");

#[derive(Template)]
#[template(path = "about.html")]
struct About {}

#[derive(Template)]
#[template(path = "error.html")]
struct ErrorPage {
    status: u16,
    message: &'static str,
}

#[derive(Template)]
#[template(path = "rss.xml")]
struct Feed<'a> {
    origin: &'a str,
    entries: Vec<(&'a Post, String)>,
}

fn page(template: impl Template) -> Response {
    match template.render() {
        Ok(html) => Html(html).into_response(),
        Err(err) => internal_error(err),
    }
}

fn internal_error(err: impl std::fmt::Display) -> Response {
    tracing::error!(error = %err, "response failed");
    error_page(StatusCode::INTERNAL_SERVER_ERROR)
}

fn error_page(status: StatusCode) -> Response {
    let message = if status == StatusCode::NOT_FOUND {
        "Page not found"
    } else {
        "Page temporarily unavailable"
    };
    let html =
        ErrorPage { status: status.as_u16(), message }.render().unwrap_or_else(|_| message.into());
    (status, Html(html)).into_response()
}

async fn home(State(site): State<Site>) -> Response {
    page(Index { posts: site.app.list_posts(), icp_number: site.icp_number.trim() })
}

async fn article(State(site): State<Site>, Path(slug): Path<String>) -> Response {
    match site.app.get_post_by_slug(&slug) {
        Some(post) => page(Article { post }),
        None => error_page(StatusCode::NOT_FOUND),
    }
}

async fn tags(State(site): State<Site>, tag: Option<Path<String>>) -> Response {
    let tag = tag.as_ref().map(|Path(name)| name.as_str());
    let catalog = site.app.list_posts();
    let posts = match tag {
        Some(name) => site.app.list_posts_by_tag(name),
        None => catalog.iter().collect(),
    };
    if tag.is_some() && posts.is_empty() {
        return error_page(StatusCode::NOT_FOUND);
    }
    page(Tags { posts, topics: site.app.topics(), total: catalog.len(), tag })
}

async fn metrics_text(State(site): State<Site>) -> Response {
    match TextEncoder::new().encode_to_string(&site.metrics.gather()) {
        Ok(text) => {
            ([(CONTENT_TYPE, "text/plain; version=0.0.4; charset=utf-8")], text).into_response()
        }
        Err(err) => internal_error(err),
    }
}

async fn feed(State(site): State<Site>) -> Response {
    let mut entries = Vec::new();
    for post in site.app.feed() {
        match post.date().midnight().assume_utc().format(&Rfc2822) {
            Ok(date) => entries.push((post, date)),
            Err(err) => return internal_error(err),
        }
    }
    match (Feed { origin: &site.origin, entries }).render() {
        Ok(xml) => ([(CONTENT_TYPE, "application/rss+xml; charset=utf-8")], xml).into_response(),
        Err(err) => internal_error(err),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn error_page_does_not_expose_private_details() {
        let response = internal_error("private failure");
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let html = axum::body::to_bytes(response.into_body(), 65536).await.unwrap();
        let text = std::str::from_utf8(&html).unwrap();
        assert!(text.contains("500"));
        assert!(!text.contains("private failure"));
    }
}
