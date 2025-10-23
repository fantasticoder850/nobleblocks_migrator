use anyhow::Result;
use sqlx::{PgPool, Row};
use tracing::info;

pub struct DatabaseManager {
    pub old_pool: PgPool,
    pub new_pool: PgPool,
}

impl DatabaseManager {
    pub async fn new() -> Result<Self> {
        // Get database URLs from environment variables
        let old_database_url = std::env::var("OLD_DATABASE_URL")
            .expect("OLD_DATABASE_URL environment variable not set");
        let new_database_url = std::env::var("NEW_DATABASE_URL")
            .expect("NEW_DATABASE_URL environment variable not set");

        // Old database connection
        let old_pool = PgPool::connect(&old_database_url).await?;
        info!("Connected to old database: {}", old_database_url);

        // New database connection
        let new_pool = PgPool::connect(&new_database_url).await?;
        info!("Connected to new database: {}", new_database_url);

        Ok(Self {
            old_pool,
            new_pool,
        })
    }

    pub async fn test_connections(&self) -> Result<()> {
        // Test old database connection
        let old_result = sqlx::query("SELECT 1 as test")
            .fetch_one(&self.old_pool)
            .await?;
        let old_test: i32 = old_result.get("test");
        info!("Old database test query result: {}", old_test);

        // Test new database connection
        let new_result = sqlx::query("SELECT 1 as test")
            .fetch_one(&self.new_pool)
            .await?;
        let new_test: i32 = new_result.get("test");
        info!("New database test query result: {}", new_test);

        Ok(())
    }

    pub async fn get_user_count_old(&self) -> Result<i64> {
        let result = sqlx::query("SELECT COUNT(*) as count FROM users")
            .fetch_one(&self.old_pool)
            .await?;
        let count: i64 = result.get("count");
        Ok(count)
    }

    pub async fn get_post_count_old(&self) -> Result<i64> {
        let result = sqlx::query("SELECT COUNT(*) as count FROM post")
            .fetch_one(&self.old_pool)
            .await?;
        let count: i64 = result.get("count");
        Ok(count)
    }

    pub async fn get_user_count_new(&self) -> Result<i64> {
        let result = sqlx::query("SELECT COUNT(*) as count FROM users")
            .fetch_one(&self.new_pool)
            .await?;
        let count: i64 = result.get("count");
        Ok(count)
    }

    pub async fn get_post_count_new(&self) -> Result<i64> {
        let result = sqlx::query("SELECT COUNT(*) as count FROM posts")
            .fetch_one(&self.new_pool)
            .await?;
        let count: i64 = result.get("count");
        Ok(count)
    }

    pub async fn get_comment_count_old(&self) -> Result<i64> {
        let result = sqlx::query("SELECT COUNT(*) as count FROM post_comment")
            .fetch_one(&self.old_pool)
            .await?;
        let count: i64 = result.get("count");
        Ok(count)
    }

    pub async fn get_comment_count_new(&self) -> Result<i64> {
        let result = sqlx::query("SELECT COUNT(*) as count FROM comments")
            .fetch_one(&self.new_pool)
            .await?;
        let count: i64 = result.get("count");
        Ok(count)
    }
}
