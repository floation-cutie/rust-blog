#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().json().init();
    let (listener, app) = rust_blog_web_server::start(None).await?;
    rust_blog_web_server::serve(listener, app).await
}
