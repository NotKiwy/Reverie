use sqlx::{postgres::PgPoolOptions, PgPool};

pub async fn __connect(url: &str) -> anyhow::Result<PgPool> {
    PgPoolOptions::new()
        .max_connections(20)
        .connect(url)
        .await
        .map_err(Into::into)
}
