#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let report = std::env::args().nth(1).unwrap_or_else(|| "loadtest.html".into());
    let loopback = ([127, 0, 0, 1], 0).into();
    let (listener, app) = rust_blog_web_server::start(Some(loopback)).await?;
    let port = listener.local_addr()?.port();
    let server = tokio::spawn(rust_blog_web_server::serve(listener, app));
    let result = rust_blog_loadtest::smoke(port, report).await;
    server.abort();
    result
}
