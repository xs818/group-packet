use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

// ==================== Group related response DTOs ====================

/// Group session info
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupSessionInfo {
    pub session_id: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub status: String,    // "active", "expired", "completed"
    pub current_step: i32, // Current step: 1-product info, 2-group rules, 3-creation complete
}

/// Product info response
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductInfoResponse {
    pub session_id: String,
    pub title: String,
    pub description: String,
    pub image_url: Option<String>,
    pub image_id: Option<String>,
    pub image_info: Option<ImageInfoResponse>,
    pub nft_address: Option<String>,
    pub updated_at: DateTime<Utc>,
}

/// Image upload response
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageUploadResponse {
    pub image_id: String,
    pub image_url: String,
    pub image_name: String,
    pub image_size: u64,
    pub image_type: String,
    pub uploaded_at: String,
}

/// Image info response
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ImageInfoResponse {
    pub image_id: String,
    pub image_url: String,
    pub image_name: String,
    pub image_size: u64,
    pub image_type: String,
    pub created_at: DateTime<Utc>,
}

/// Group rules response
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupRulesResponse {
    pub session_id: String,
    pub token_address: String,
    pub token_symbol: String,
    pub initial_price: String,
    pub min_participants: i32,
    pub max_participants: i32,
    pub invite_reward_percent: f64,
    pub duration_hours: i32,
    pub tier_rules: Vec<TierPricingRuleResponse>,
    pub updated_at: DateTime<Utc>,
}

/// Tier pricing rule response
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TierPricingRuleResponse {
    pub tier_level: i32,
    pub min_participants: i32,
    pub max_participants: i32,
    pub price: String,
}

/// Group card info
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupCardInfo {
    pub activity_id: i32,
    pub title: String,
    pub description: String,
    pub image_url: Option<String>,
    pub nft_address: Option<String>,
    pub creator_id: i32,
    pub creator_name: String,
    pub token_symbol: String,
    pub current_price: String,
    pub min_participants: i32,
    pub max_participants: i32,
    pub current_participants: i32,
    pub invite_reward_percent: f64,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub remaining_time: i64, // Remaining time (seconds)
    pub status: String,      // "active", "completed", "expired", "cancelled"
    pub share_code: String,
    pub share_url: String,
    pub tier_rules: Vec<TierPricingRuleResponse>,
}

/// Create group response
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateGroupResponse {
    pub activity_id: i32,
    pub group_card: GroupCardInfo,
    pub success: bool,
    pub message: String,
}

/// Group session status
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionStatus {
    pub session_id: String,
    pub status: String,
    pub current_step: i32,
    pub product_info: Option<ProductInfoResponse>,
    pub group_rules: Option<GroupRulesResponse>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Group list item
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupListItem {
    pub activity_id: i32,
    pub title: String,
    pub image_url: Option<String>,
    pub creator_name: String,
    pub token_symbol: String,
    pub current_price: String,
    pub current_participants: i32,
    pub max_participants: i32,
    pub remaining_time: i64,
    pub status: String,
    pub share_code: String,
}

/// Group details
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupDetail {
    pub activity_id: i32,
    pub group_card: GroupCardInfo,
    pub participants: Vec<ParticipantInfo>,
    pub tier_rules: Vec<TierPricingRuleResponse>,
    pub invite_stats: InviteStats,
}

/// Participant info
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParticipantInfo {
    pub user_id: i32,
    pub username: String,
    pub wallet_address: String,
    pub joined_at: DateTime<Utc>,
    pub invite_count: i32,
    pub reward_amount: String,
}

/// Invitation statistics
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InviteStats {
    pub total_invites: i32,
    pub successful_invites: i32,
    pub total_rewards: String,
    pub pending_rewards: String,
}

/// Join group response
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JoinGroupResponse {
    pub participation_id: i32,
    pub activity_id: i32,
    pub user_address: String,
    pub paid_amount: String,
    pub final_price: String,
    pub tier_level: i32,
    pub joined_at: DateTime<Utc>,
    pub status: String, // "success", "failed"
    pub message: String,
    pub group_progress: Option<GroupProgressInfo>, // Updated group progress after joining
}

/// Group progress info
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupProgressInfo {
    pub activity_id: i32,
    pub title: String,
    pub description: String,
    pub image_url: Option<String>,
    pub nft_address: Option<String>,
    pub creator_id: i32,
    pub creator_name: String,
    pub token_symbol: String,
    pub current_price: String,
    pub min_participants: i32,
    pub max_participants: i32,
    pub current_participants: i32,
    pub progress_percentage: f64, // Progress percentage (0-100)
    pub invite_reward_percent: f64,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub remaining_time: i64, // Remaining time (seconds)
    pub status: String,      // "active", "completed", "expired", "cancelled"
    pub share_code: String,
    pub share_url: String,
    pub tier_rules: Vec<TierPricingRuleResponse>,
    pub current_tier: Option<TierPricingRuleResponse>, // Current tier based on participants
    pub next_tier: Option<TierPricingRuleResponse>,    // Next tier if available
    pub participants: Vec<ParticipantInfo>,
    pub invite_stats: InviteStats,
}
