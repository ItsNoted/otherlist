use sqlx::{
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions},
    SqlitePool,
};
use std::{error::Error, path::Path, time::Duration};

pub async fn open(data_dir: &Path) -> Result<SqlitePool, Box<dyn Error>> {
    std::fs::create_dir_all(data_dir)?;
    let options = SqliteConnectOptions::new()
        .filename(data_dir.join("otherlist.db"))
        .create_if_missing(true)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Wal)
        .busy_timeout(Duration::from_secs(5));
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

#[cfg(test)]
pub async fn test_pool() -> SqlitePool {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();
    pool
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn schema_rejects_invalid_visibility() {
        let pool = test_pool().await;
        sqlx::query("INSERT INTO users (username, password_hash) VALUES ('test', 'placeholder')")
            .execute(&pool).await.unwrap();
        let result = sqlx::query("INSERT INTO lists (owner_id, title, kind, visibility) VALUES (1, 'Example', 'standard', 'invalid')")
            .execute(&pool).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn schema_supports_tier_lists() {
        let pool = test_pool().await;
        sqlx::query("INSERT INTO users (username, password_hash) VALUES ('test', 'placeholder')")
            .execute(&pool).await.unwrap();
        sqlx::query("INSERT INTO lists (owner_id, title, kind) VALUES (1, 'Games', 'tier')")
            .execute(&pool).await.unwrap();
        sqlx::query("INSERT INTO tiers (list_id, name, color, position) VALUES (1, 'S', '#ff8888', 0)")
            .execute(&pool).await.unwrap();
        sqlx::query("INSERT INTO items (list_id, title, tier_id) VALUES (1, 'Example', 1)")
            .execute(&pool).await.unwrap();
    }
}
