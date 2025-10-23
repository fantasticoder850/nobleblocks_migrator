use std::collections::HashMap;

use anyhow::Result;
use crate::database::DatabaseManager;
use crate::models::{OldUser, OldPost, OldComment, NewUser, NewPost, NewComment};
use tracing::{info, error, warn};
use uuid::Uuid;
use sqlx::Row;

pub struct Migrator {
    db_manager: DatabaseManager,
    old_user_id_to_new_user_id: HashMap<Uuid, Uuid>,
}

impl Migrator {
    pub async fn new() -> Result<Self> {
        let db_manager = DatabaseManager::new().await?;
        Ok(Self { db_manager, old_user_id_to_new_user_id: HashMap::new() })
    }

    pub async fn run_migration(&mut self) -> Result<()> {
        info!("Starting migration process");

        // Test database connections
        self.db_manager.test_connections().await?;

        // Get counts before migration
        let old_user_count = self.db_manager.get_user_count_old().await?;
        let old_post_count = self.db_manager.get_post_count_old().await?;
        let old_comment_count = self.db_manager.get_comment_count_old().await?;
        let new_user_count = self.db_manager.get_user_count_new().await?;
        let new_post_count = self.db_manager.get_post_count_new().await?;
        let new_comment_count = self.db_manager.get_comment_count_new().await?;

        info!("Old database: {} users, {} posts, {} comments", old_user_count, old_post_count, old_comment_count);
        info!("New database: {} users, {} posts, {} comments", new_user_count, new_post_count, new_comment_count);

        // Migrate users
        if old_user_count > 0 {
            info!("Starting user migration...");
            self.migrate_users().await?;
            info!("User migration completed");
        } else {
            warn!("No users found in old database");
        }

        // // Migrate posts
        // if old_post_count > 0 {
        //     info!("Starting post migration...");
        //     self.migrate_posts().await?;
        //     info!("Post migration completed");
        // } else {
        //     warn!("No posts found in old database");
        // }

        // // Migrate comments
        // if old_comment_count > 0 {
        //     info!("Starting comment migration...");
        //     self.migrate_comments().await?;
        //     info!("Comment migration completed");
        // } else {
        //     warn!("No comments found in old database");
        // }

        // Get final counts
        let final_user_count = self.db_manager.get_user_count_new().await?;
        let final_post_count = self.db_manager.get_post_count_new().await?;
        let final_comment_count = self.db_manager.get_comment_count_new().await?;

        info!("Migration completed successfully!");
        info!("Final counts - Users: {}, Posts: {}, Comments: {}", final_user_count, final_post_count, final_comment_count);

        Ok(())
    }

    async fn migrate_users(&mut self) -> Result<()> {
        // Fetch all users from old database
        let old_users = sqlx::query_as::<_, OldUser>("SELECT * FROM users ORDER BY created_at")
            .fetch_all(&self.db_manager.old_pool)
            .await?;

        info!("Found {} users to migrate", old_users.len());

        let mut migrated_count = 0;
        let mut error_count = 0;

        for old_user in old_users {
            match self.migrate_user_internal(&old_user).await {
                Ok(_) => {
                    migrated_count += 1;
                    if migrated_count % 100 == 0 {
                        info!("Migrated {} users so far...", migrated_count);
                    }
                }
                Err(e) => {
                    error_count += 1;
                    error!("Failed to migrate user {}: {}", old_user.id, e);
                    // Continue with next user instead of failing completely
                }
            }
        }

        info!("User migration summary: {} migrated, {} errors", migrated_count, error_count);
        Ok(())
    }

    async fn migrate_user_internal(&mut self, old_user: &OldUser) -> Result<()> {
        // Convert old user to new user first to get the actual email that will be inserted
        info!("Migrating user {} with email: {:?}, gmail: {:?}", old_user.id, old_user.email, old_user.gmail);

        if old_user.email.is_none() && old_user.gmail.is_none() {
            warn!("cannot migrate user {} because it has no email or gmail", old_user.id);
            return Ok(());
        }
        let new_user: NewUser = old_user.clone().into();

        // Check if user already exists by the actual email that will be inserted
        let existing_user = sqlx::query("SELECT id FROM users WHERE email = $1")
            .bind(&new_user.email)
            .fetch_optional(&self.db_manager.new_pool)
            .await?;

        if let Some(row) = existing_user {
            let existing_id: Uuid = row.get("id");
            self.old_user_id_to_new_user_id.insert(old_user.id, existing_id);
            warn!("SKIP: User with email {} already exists in new database (ID: {}), skipping user {}", new_user.email, existing_id, old_user.id);
            return Ok(());
        }

        // Insert into new database
        sqlx::query(r#"
            INSERT INTO users (
                id, username, email, password_hash, password_updated_at, is_active, last_login,
                name, gender, degree, location, orc_id, bio, expanded_bio, avatar_url, noble_id,
                twitter_username, twitter_id, linkedin, github, website, blog_url, google_scholar, gmail, telegram_username, telegram_id,
                public_profile, show_email_address, show_affiliation, show_research_interests, show_publications, show_metrics, show_recent_activity, allow_direct_messages, marketing_emails, anonymous_data_sharing,
                notify_new_reviews, notify_comments_on_work, notify_mentions, notify_direct_messages, notify_product_updates, notify_research_highlights, notify_community_news,
                allow_auto_publish_preprints, allow_orcid_integration, default_publishing_license,
                created_at, updated_at, author, editor
            ) VALUES (
                $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21, $22, $23, $24, $25, $26, $27, $28, $29, $30, $31, $32, $33, $34, $35, $36, $37, $38, $39, $40, $41, $42, $43, $44, $45, $46, $47, $48, $49, $50
            )
        "#)
        .bind(new_user.id)
        .bind(new_user.username)
        .bind(new_user.email)
        .bind(new_user.password_hash)
        .bind(new_user.password_updated_at)
        .bind(new_user.is_active)
        .bind(new_user.last_login)
        .bind(new_user.name)
        .bind(new_user.gender)
        .bind(new_user.degree)
        .bind(new_user.location)
        .bind(new_user.orc_id)
        .bind(new_user.bio)
        .bind(new_user.expanded_bio)
        .bind(new_user.avatar_url)
        .bind(new_user.noble_id)
        .bind(new_user.twitter_username)
        .bind(new_user.twitter_id)
        .bind(new_user.linkedin)
        .bind(new_user.github)
        .bind(new_user.website)
        .bind(new_user.blog_url)
        .bind(new_user.google_scholar)
        .bind(new_user.gmail)
        .bind(new_user.telegram_username)
        .bind(new_user.telegram_id)
        .bind(new_user.public_profile)
        .bind(new_user.show_email_address)
        .bind(new_user.show_affiliation)
        .bind(new_user.show_research_interests)
        .bind(new_user.show_publications)
        .bind(new_user.show_metrics)
        .bind(new_user.show_recent_activity)
        .bind(new_user.allow_direct_messages)
        .bind(new_user.marketing_emails)
        .bind(new_user.anonymous_data_sharing)
        .bind(new_user.notify_new_reviews)
        .bind(new_user.notify_comments_on_work)
        .bind(new_user.notify_mentions)
        .bind(new_user.notify_direct_messages)
        .bind(new_user.notify_product_updates)
        .bind(new_user.notify_research_highlights)
        .bind(new_user.notify_community_news)
        .bind(new_user.allow_auto_publish_preprints)
        .bind(new_user.allow_orcid_integration)
        .bind(new_user.default_publishing_license)
        .bind(new_user.created_at)
        .bind(new_user.updated_at)
        .bind(new_user.author)
        .bind(new_user.editor)
        .execute(&self.db_manager.new_pool)
        .await?;

        Ok(())
    }

    async fn migrate_posts(&self) -> Result<()> {
        // Fetch all posts from old database
        let old_posts = sqlx::query_as::<_, OldPost>("SELECT * FROM post ORDER BY created_at")
            .fetch_all(&self.db_manager.old_pool)
            .await?;

        info!("Found {} posts to migrate", old_posts.len());

        let mut migrated_count = 0;
        let mut error_count = 0;

        for old_post in old_posts {
            match self.migrate_single_post(&old_post).await {
                Ok(_) => {
                    migrated_count += 1;
                    if migrated_count % 100 == 0 {
                        info!("Migrated {} posts so far...", migrated_count);
                    }
                }
                Err(e) => {
                    error_count += 1;
                    error!("Failed to migrate post {}: {}", old_post.id, e);
                    // Continue with next post instead of failing completely
                }
            }
        }

        info!("Post migration summary: {} migrated, {} errors", migrated_count, error_count);
        Ok(())
    }

    async fn migrate_single_post(&self, old_post: &OldPost) -> Result<()> {
        // Check if post already exists in new database
        let existing_post = sqlx::query("SELECT id FROM posts WHERE id = $1")
            .bind(old_post.id)
            .fetch_optional(&self.db_manager.new_pool)
            .await?;

        if existing_post.is_some() {
            warn!("Post {} already exists in new database, skipping", old_post.id);
            return Ok(());
        }

        // Check if the user exists in new database
        let user_exists = sqlx::query("SELECT id FROM users WHERE id = $1")
            .bind(old_post.user_id)
            .fetch_optional(&self.db_manager.new_pool)
            .await?;

        let new_user_id = self.old_user_id_to_new_user_id.get(&old_post.user_id).unwrap_or(&Uuid::nil());
        if user_exists.is_none() {
            warn!("User {} not found in new database, skipping post {}", old_post.user_id, old_post.id);
            return Ok(());
        }

        // Convert old post to new post
        let new_post: NewPost = old_post.clone().into();

        // Insert into new database
        sqlx::query(r#"
            INSERT INTO posts (
                id, user_id, post_type, title, content, category_ids, attached_links,
                country, city, employments, event_start_at, event_end_at, visibility,
                count_like, count_comment, count_repost, count_view, count_download, count_citation,
                ai_error_json, created_at, updated_at
            ) VALUES (
                $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21, $22
            )
        "#)
        .bind(new_post.id)
        .bind(new_post.user_id)
        .bind(new_post.post_type)
        .bind(new_post.title)
        .bind(new_post.content)
        .bind(new_post.category_ids)
        .bind(new_post.attached_links)
        .bind(new_post.country)
        .bind(new_post.city)
        .bind(new_post.employments)
        .bind(new_post.event_start_at)
        .bind(new_post.event_end_at)
        .bind(new_post.visibility)
        .bind(new_post.count_like)
        .bind(new_post.count_comment)
        .bind(new_post.count_repost)
        .bind(new_post.count_view)
        .bind(new_post.count_download)
        .bind(new_post.count_citation)
        .bind(new_post.ai_error_json)
        .bind(new_post.created_at)
        .bind(new_post.updated_at)
        .execute(&self.db_manager.new_pool)
        .await?;

        Ok(())
    }

    async fn migrate_comments(&self) -> Result<()> {
        // Fetch all comments from old database
        let old_comments = sqlx::query_as::<_, OldComment>("SELECT * FROM post_comment ORDER BY created_at")
            .fetch_all(&self.db_manager.old_pool)
            .await?;

        info!("Found {} comments to migrate", old_comments.len());

        let mut migrated_count = 0;
        let mut error_count = 0;

        for old_comment in old_comments {
            match self.migrate_single_comment(&old_comment).await {
                Ok(_) => {
                    migrated_count += 1;
                    if migrated_count % 100 == 0 {
                        info!("Migrated {} comments so far...", migrated_count);
                    }
                }
                Err(e) => {
                    error_count += 1;
                    error!("Failed to migrate comment {}: {}", old_comment.id, e);
                    // Continue with next comment instead of failing completely
                }
            }
        }

        info!("Comment migration summary: {} migrated, {} errors", migrated_count, error_count);
        Ok(())
    }

    async fn migrate_single_comment(&self, old_comment: &OldComment) -> Result<()> {
        // Check if comment already exists in new database
        let existing_comment = sqlx::query("SELECT id FROM comments WHERE id = $1")
            .bind(old_comment.id)
            .fetch_optional(&self.db_manager.new_pool)
            .await?;

        if existing_comment.is_some() {
            warn!("Comment {} already exists in new database, skipping", old_comment.id);
            return Ok(());
        }

        // Check if the user exists in new database
        let user_exists = sqlx::query("SELECT id FROM users WHERE id = $1")
            .bind(old_comment.user_id)
            .fetch_optional(&self.db_manager.new_pool)
            .await?;

        if user_exists.is_none() {
            warn!("User {} not found in new database, skipping comment {}", old_comment.user_id, old_comment.id);
            return Ok(());
        }

        // Check if the post exists in new database
        let post_exists = sqlx::query("SELECT id FROM posts WHERE id = $1")
            .bind(old_comment.post_id)
            .fetch_optional(&self.db_manager.new_pool)
            .await?;

        if post_exists.is_none() {
            warn!("Post {} not found in new database, skipping comment {}", old_comment.post_id, old_comment.id);
            return Ok(());
        }

        // Convert old comment to new comment
        let new_comment: NewComment = old_comment.clone().into();

        // Insert into new database
        sqlx::query(r#"
            INSERT INTO comments (
                id, post_id, user_id, parent_id, content, attached_links,
                count_like, count_comment, created_at, updated_at, subcomments_count
            ) VALUES (
                $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11
            )
        "#)
        .bind(new_comment.id)
        .bind(new_comment.post_id)
        .bind(new_comment.user_id)
        .bind(new_comment.parent_id)
        .bind(new_comment.content)
        .bind(new_comment.attached_links)
        .bind(new_comment.count_like)
        .bind(new_comment.count_comment)
        .bind(new_comment.created_at)
        .bind(new_comment.updated_at)
        .bind(new_comment.subcomments_count)
        .execute(&self.db_manager.new_pool)
        .await?;

        Ok(())
    }
}
