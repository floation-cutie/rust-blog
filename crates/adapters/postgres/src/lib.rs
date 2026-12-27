use sqlx::{PgPool, migrate::Migrator};

pub static MIGRATIONS: Migrator = sqlx::migrate!();

/// Optional runtime counters. Article text and publication metadata stay in Git.
pub async fn record_view(pool: &PgPool, slug: &str) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO post_views (slug, views) VALUES ($1, 1)
         ON CONFLICT (slug) DO UPDATE SET views = post_views.views + 1
         RETURNING views",
    )
    .bind(slug)
    .fetch_one(pool)
    .await
}
