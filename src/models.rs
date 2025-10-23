use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tracing::info;
use uuid::Uuid;

// Old database models (from NOBLEBLOCKS-NEW-Backend)
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct OldUser {
    pub id: Uuid,
    pub noble_id: Option<String>,
    pub first_name: Option<String>,
    pub middle_name: Option<String>,
    pub second_name: Option<String>,
    pub user_name: Option<String>,
    pub user_name_updated_at: Option<DateTime<Utc>>,
    pub avatar_url: Option<String>,
    pub wallpaper_url: Option<String>,
    pub password: Option<String>,
    pub password_updated_at: Option<DateTime<Utc>>,
    pub email: Option<String>,
    pub verified_email: Option<bool>,
    pub email_updated_at: Option<DateTime<Utc>>,
    pub gmail: Option<String>,
    pub gmail_updated_at: Option<DateTime<Utc>>,
    pub principal: Option<String>,
    pub twitter_id: Option<String>,
    pub twitter_username: Option<String>,
    pub telegram_id: Option<i64>,
    pub telegram_username: Option<String>,
    pub web_site: Option<String>,
    pub linkedin: Option<String>,
    pub orc_id: Option<String>,
    pub google_scholar: Option<String>,
    pub gender: Option<i16>,
    pub country: Option<String>,
    pub city: Option<String>,
    pub degree: Option<Vec<Uuid>>,
    pub about_me: Option<String>,
    pub expand_about_me: Option<String>,
    pub stripe_customer_id: Option<String>,
    pub stripe_payment_method_id: Option<String>,
    pub expertise_domains: Option<Vec<String>>,
    pub years_of_experience: Option<i16>,
    pub years_of_experiences: Option<Vec<i16>>,
    pub r_is_like: bool,
    pub r_expertise_domains: Option<Vec<String>>,
    pub r_number_review: Option<i16>,
    pub r_is_before_journals: Option<bool>,
    pub r_journals: Option<Vec<String>>,
    pub r_is_open: Option<bool>,
    pub r_number: Option<i16>,
    pub r_review_style: Option<Vec<i16>>,
    pub e_is_like: bool,
    pub e_years: Option<i16>,
    pub e_is_before_journals: Option<bool>,
    pub e_journals: Option<Vec<String>>,
    pub e_is_open: Option<bool>,
    pub e_number: Option<i16>,
    pub e_decision_making: Option<bool>,
    pub c_is_like: bool,
    pub c_years: Option<i16>,
    pub c_article_types: Option<Vec<Uuid>>,
    pub c_formatting_styles: Option<Vec<String>>,
    pub c_number: Option<i16>,
    pub allowed_comments: Option<bool>,
    pub on_notification: Option<bool>,
    pub onboarding_step: Option<i32>,
    pub is_active: Option<bool>,
    pub is_suspended: Option<bool>,
    pub suspended_at: Option<DateTime<Utc>>,
    pub count_view: Option<i64>,
    pub count_follower: Option<i64>,
    pub count_following: Option<i64>,
    pub count_review: Option<i64>,
    pub count_edit: Option<i64>,
    pub count_copy_edit: Option<i64>,
    pub rating: Option<i32>,
    pub role_author: Option<bool>,
    pub role_editor: Option<bool>,
    pub role_reviewer: Option<bool>,
    pub role_copy_editor: Option<bool>,
    pub role_bounty_hunter: Option<bool>,
    pub role_admin: Option<bool>,
    pub role_superadmin: Option<bool>,
    pub role_author_unverified: Option<bool>,
    pub role_editor_unverified: Option<bool>,
    pub role_reviewer_unverified: Option<bool>,
    pub role_copy_editor_unverified: Option<bool>,
    pub role_admin_unverified: Option<bool>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct OldPost {
    pub id: Uuid,
    pub user_id: Uuid,
    pub post_type: i16,
    pub title: Option<String>,
    pub description: Option<String>,
    pub ai_error_json: Option<String>,
    pub hashtags: Option<Vec<String>>,
    pub attached_links: Option<Vec<String>>,
    pub country: Option<String>,
    pub city: Option<String>,
    pub employments: Option<Vec<String>>,
    pub event_start_at: Option<DateTime<Utc>>,
    pub event_end_at: Option<DateTime<Utc>>,
    pub shower_type: Option<i16>,
    pub shower_ids: Option<Vec<Uuid>>,
    pub count_like: Option<i32>,
    pub count_comment: Option<i32>,
    pub count_repost: Option<i32>,
    pub count_view: Option<i64>,
    pub reporter_ids: Option<Vec<Uuid>>,
    pub is_completed: Option<bool>,
    pub from_nobleblock: Option<bool>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct OldComment {
    pub id: Uuid,
    pub user_id: Uuid,
    pub parent_is_post: bool,
    pub parent_id: Uuid,
    pub description: Option<String>,
    pub attached_links: Option<Vec<String>>,
    pub count_like: Option<i32>,
    pub count_comment: Option<i32>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub post_id: Uuid,
}

// New database models (from current project)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewUser {
    pub id: Uuid,
    pub username: Option<String>,
    pub email: String,
    pub password_hash: String,
    pub password_updated_at: DateTime<Utc>,
    pub noble_id: String,
    pub avatar_url: Option<String>,
    pub is_active: bool,
    pub last_login: DateTime<Utc>,
    pub name: Option<String>,
    pub gender: i16, // Changed from Option<i16> to i16 with default
    pub degree: Option<String>,
    pub location: Option<String>,
    pub orc_id: Option<String>,
    pub bio: Option<String>,
    pub expanded_bio: Option<String>,
    pub author: Option<String>,
    pub editor: Option<String>,
    pub twitter_username: Option<String>,
    pub twitter_id: Option<String>,
    pub linkedin: Option<String>,
    pub github: Option<String>,
    pub website: Option<String>,
    pub blog_url: Option<String>,
    pub google_scholar: Option<String>,
    pub gmail: Option<String>,
    pub telegram_username: Option<String>,
    pub telegram_id: Option<String>,
    pub public_profile: bool,
    pub show_email_address: bool,
    pub show_affiliation: bool,
    pub show_research_interests: bool,
    pub show_publications: bool,
    pub show_metrics: bool,
    pub show_recent_activity: bool,
    pub allow_direct_messages: bool,
    pub marketing_emails: bool,
    pub anonymous_data_sharing: bool,
    pub notify_new_reviews: bool,
    pub notify_comments_on_work: bool,
    pub notify_mentions: bool,
    pub notify_direct_messages: bool,
    pub notify_product_updates: bool,
    pub notify_research_highlights: bool,
    pub notify_community_news: bool,
    pub allow_auto_publish_preprints: bool,
    pub allow_orcid_integration: bool,
    pub default_publishing_license: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewPost {
    pub id: Uuid,
    pub user_id: Uuid,
    pub post_type: i16, // Will need to map from old post_type
    pub title: Option<String>,
    pub content: Option<String>, // Maps from description
    pub category_ids: Option<Vec<Uuid>>, // Will need to map from hashtags
    pub attached_links: Option<Vec<String>>,
    pub country: Option<String>,
    pub city: Option<String>,
    pub employments: Option<Vec<String>>,
    pub event_start_at: Option<DateTime<Utc>>,
    pub event_end_at: Option<DateTime<Utc>>,
    pub visibility: i16, // Will need to map from shower_type
    pub count_like: i32,
    pub count_comment: i32,
    pub count_repost: i32,
    pub count_view: i64,
    pub count_download: i64,
    pub count_citation: i32,
    pub ai_error_json: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewComment {
    pub id: Uuid,
    pub post_id: Uuid,
    pub user_id: Uuid,
    pub parent_id: Option<Uuid>,
    pub content: Option<String>,
    pub attached_links: Option<Vec<String>>,
    pub count_like: i32,
    pub count_comment: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub subcomments_count: i32,
}

// Mapping functions
impl From<OldUser> for NewUser {
    fn from(old_user: OldUser) -> Self {
        let now = Utc::now();
        
        // Combine name fields
        let name = match (old_user.first_name, old_user.middle_name, old_user.second_name) {
            (Some(first), Some(middle), Some(last)) => Some(format!("{} {} {}", first, middle, last)),
            (Some(first), Some(middle), None) => Some(format!("{} {}", first, middle)),
            (Some(first), None, Some(last)) => Some(format!("{} {}", first, last)),
            (Some(first), None, None) => Some(first),
            (None, Some(middle), Some(last)) => Some(format!("{} {}", middle, last)),
            (None, Some(middle), None) => Some(middle),
            (None, None, Some(last)) => Some(last),
            (None, None, None) => None,
        };

        // Map gender (old uses Option<i16>, new uses i16)
        let gender = old_user.gender.unwrap_or(0); // Default to 0 if None

        // Map location (combine country and city)
        let location = match (old_user.country, old_user.city) {
            (Some(country), Some(city)) => Some(format!("{}, {}", city, country)),
            (Some(country), None) => Some(country),
            (None, Some(city)) => Some(city),
            (None, None) => None,
        };

        // Map degree (convert Vec<Uuid> to String)
        let degree = old_user.degree
            .map(|degrees| degrees.iter().map(|d| d.to_string()).collect::<Vec<_>>().join(", "));

        // Map website fields
        let website = old_user.web_site;
        let blog_url = None; // Not available in old schema

        // Map telegram_id from i64 to String
        let telegram_id = old_user.telegram_id.map(|id| id.to_string());

        // Note: Role fields are not stored in the new database schema

        // Map status
        let is_active = old_user.is_active.unwrap_or(true);
        let is_suspended = old_user.is_suspended.unwrap_or(false);

        // Map notification settings
        let notify_new_reviews = old_user.r_is_like;
        let notify_comments_on_work = old_user.allowed_comments.unwrap_or(true);
        let notify_mentions = true; // Default value
        let notify_direct_messages = true; // Default value
        let notify_product_updates = old_user.on_notification.unwrap_or(true);
        let notify_research_highlights = old_user.on_notification.unwrap_or(true);
        let notify_community_news = old_user.on_notification.unwrap_or(true);

        // Map privacy settings
        let public_profile = !is_suspended;
        let show_email_address = old_user.verified_email.unwrap_or(false);
        let show_affiliation = true; // Default value
        let show_research_interests = old_user.expertise_domains.is_some();
        let show_publications = true; // Default value
        let show_metrics = true; // Default value
        let show_recent_activity = true; // Default value
        let allow_direct_messages = old_user.allowed_comments.unwrap_or(true);
        let marketing_emails = old_user.on_notification.unwrap_or(false);
        let anonymous_data_sharing = false; // Default value

        // Map publishing settings
        let allow_auto_publish_preprints = old_user.role_author.unwrap_or(false);
        let allow_orcid_integration = old_user.orc_id.is_some();
        let default_publishing_license = "CC BY 4.0".to_string(); // Default license
        
        let email = old_user.email.clone().unwrap_or_else(|| old_user.gmail.clone().unwrap());

        NewUser {
            id: old_user.id,
            username: old_user.user_name,
            email,
            password_hash: old_user.password.unwrap_or_else(|| "".to_string()),
            password_updated_at: old_user.password_updated_at.unwrap_or(now),
            noble_id: old_user.noble_id.unwrap(),
            avatar_url: old_user.avatar_url,
            is_active,
            last_login: now, // Use current time as last login
            name,
            gender,
            degree,
            location,
            orc_id: old_user.orc_id,
            bio: old_user.about_me,
            expanded_bio: old_user.expand_about_me,
            author: None, // Not available in old schema
            editor: None, // Not available in old schema
            twitter_username: old_user.twitter_username,
            twitter_id: old_user.twitter_id,
            linkedin: old_user.linkedin,
            github: None, // Not available in old schema
            website,
            blog_url,
            google_scholar: old_user.google_scholar,
            gmail: old_user.gmail,
            telegram_username: old_user.telegram_username,
            telegram_id,
            public_profile,
            show_email_address,
            show_affiliation,
            show_research_interests,
            show_publications,
            show_metrics,
            show_recent_activity,
            allow_direct_messages,
            marketing_emails,
            anonymous_data_sharing,
            notify_new_reviews,
            notify_comments_on_work,
            notify_mentions,
            notify_direct_messages,
            notify_product_updates,
            notify_research_highlights,
            notify_community_news,
            allow_auto_publish_preprints,
            allow_orcid_integration,
            default_publishing_license,
            created_at: old_user.created_at.unwrap_or(now),
            updated_at: old_user.updated_at.unwrap_or(now),
        }
    }
}

impl From<OldPost> for NewPost {
    fn from(old_post: OldPost) -> Self {
        let now = Utc::now();

        // Map post_type (assuming same mapping for now)
        let post_type = old_post.post_type;

        // Map content from description
        let content = old_post.description;

        // Map category_ids from hashtags (convert String to Uuid)
        let category_ids = old_post.hashtags.map(|hashtags| {
            hashtags
                .into_iter()
                .filter_map(|tag| Uuid::parse_str(&tag).ok())
                .collect()
        });

        // Map visibility from shower_type
        let visibility = old_post.shower_type.unwrap_or(2); // Default to public

        // Map counts with defaults
        let count_like = old_post.count_like.unwrap_or(0);
        let count_comment = old_post.count_comment.unwrap_or(0);
        let count_repost = old_post.count_repost.unwrap_or(0);
        let count_view = old_post.count_view.unwrap_or(0);
        let count_download = 0; // Not available in old schema
        let count_citation = 0; // Not available in old schema

        NewPost {
            id: old_post.id,
            user_id: old_post.user_id,
            post_type,
            title: old_post.title,
            content,
            category_ids,
            attached_links: old_post.attached_links,
            country: old_post.country,
            city: old_post.city,
            employments: old_post.employments,
            event_start_at: old_post.event_start_at,
            event_end_at: old_post.event_end_at,
            visibility,
            count_like,
            count_comment,
            count_repost,
            count_view,
            count_download,
            count_citation,
            ai_error_json: old_post.ai_error_json,
            created_at: old_post.created_at.unwrap_or(now),
            updated_at: old_post.updated_at.unwrap_or(now),
        }
    }
}

impl From<OldComment> for NewComment {
    fn from(old_comment: OldComment) -> Self {
        let now = Utc::now();

        // Map content from description
        let content = old_comment.description;

        // Map parent_id - if parent_is_post is true, then parent_id is the post_id
        // Otherwise, it's a comment reply, so parent_id should be the parent comment id
        let parent_id = if old_comment.parent_is_post {
            None // Top-level comment
        } else {
            Some(old_comment.parent_id) // Reply to another comment
        };

        // Map counts with defaults
        let count_like = old_comment.count_like.unwrap_or(0);
        let count_comment = old_comment.count_comment.unwrap_or(0);
        let subcomments_count = 0; // Will be calculated separately if needed

        NewComment {
            id: old_comment.id,
            post_id: old_comment.post_id,
            user_id: old_comment.user_id,
            parent_id,
            content,
            attached_links: old_comment.attached_links,
            count_like,
            count_comment,
            created_at: old_comment.created_at.unwrap_or(now),
            updated_at: old_comment.updated_at.unwrap_or(now),
            subcomments_count,
        }
    }
}
