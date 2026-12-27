use rust_blog_adapters_postgres::{MIGRATIONS, record_view};
use sqlx::PgPool;
use testcontainers::{
    GenericImage, ImageExt,
    core::{IntoContainerPort, WaitFor},
    runners::AsyncRunner,
};

#[tokio::test]
#[ignore = "requires Docker with PostgreSQL 17"]
async fn migrate_and_record_views() -> Result<(), Box<dyn std::error::Error>> {
    // Initialization logs go to stdout. The final server reports readiness on stderr.
    let db = GenericImage::new("postgres", "17-alpine")
        .with_exposed_port(5432.tcp())
        .with_wait_for(WaitFor::message_on_stderr("database system is ready to accept connections"))
        .with_env_var("POSTGRES_PASSWORD", "test-only")
        .start()
        .await?;
    let port = db.get_host_port_ipv4(5432).await?;
    let pool = PgPool::connect(&format!("postgres://postgres:test-only@127.0.0.1:{port}/postgres"))
        .await?;
    MIGRATIONS.run(&pool).await?;
    MIGRATIONS.run(&pool).await?;
    assert_eq!(record_view(&pool, "one").await?, 1);
    assert_eq!(record_view(&pool, "one").await?, 2);
    assert_eq!(record_view(&pool, "two").await?, 1);
    pool.close().await;
    Ok(())
}
