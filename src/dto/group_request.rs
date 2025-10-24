use serde::{Deserialize, Serialize};

// ==================== Group related request DTOs ====================

/// Initialize group session request
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InitGroupSessionRequest {
    pub session_id: Option<String>, // Optional, for session recovery
}

/// Product info request
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductInfoRequest {
    pub session_id: String,
    pub title: String,
    pub description: String,
    pub image_url: Option<String>,   // Image URL, optional
    pub image_id: Option<String>,    // Image ID, optional
    pub nft_address: Option<String>, // NFT address, optional
}

impl ProductInfoRequest {
    pub fn validate(&self) -> Result<(), String> {
        if self.title.trim().is_empty() {
            return Err("Product title cannot be empty".to_string());
        }

        if self.title.len() > 100 {
            return Err("Product title length cannot exceed 100 characters".to_string());
        }

        if self.description.trim().is_empty() {
            return Err("Product description cannot be empty".to_string());
        }

        if self.description.len() > 1000 {
            return Err("Product description length cannot exceed 1000 characters".to_string());
        }

        // Validate NFT address format (if provided)
        if let Some(nft_address) = &self.nft_address {
            if !nft_address.trim().is_empty() {
                // Here we can add NFT address format validation logic
                if nft_address.len() < 20 || nft_address.len() > 100 {
                    return Err("NFT address format is incorrect".to_string());
                }
            }
        }

        Ok(())
    }
}

/// Tier pricing rule
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TierPricingRule {
    pub tier_level: i32,
    pub min_participants: i32,
    pub max_participants: i32,
    pub price: String, // Use string to avoid precision issues
}

/// Group rules request
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupRulesRequest {
    pub session_id: String,
    pub token_address: String,
    pub token_symbol: String,
    pub initial_price: String,            // Initial price
    pub min_participants: i32,            // Minimum participants
    pub max_participants: i32,            // Maximum participants
    pub invite_reward_percent: f64,       // Invite reward percentage
    pub duration_hours: i32,              // Validity period (hours)
    pub tier_rules: Vec<TierPricingRule>, // Tier pricing rules
}

impl GroupRulesRequest {
    pub fn validate(&self) -> Result<(), String> {
        if self.token_address.trim().is_empty() {
            return Err("Token address cannot be empty".to_string());
        }

        if self.token_symbol.trim().is_empty() {
            return Err("Token symbol cannot be empty".to_string());
        }

        if self.initial_price.parse::<f64>().is_err() {
            return Err("Initial price format is incorrect".to_string());
        }

        if self.min_participants < 2 {
            return Err("Minimum participants cannot be less than 2".to_string());
        }

        if self.max_participants < self.min_participants {
            return Err(
                "Maximum participants cannot be less than minimum participants".to_string(),
            );
        }

        if self.max_participants > 1000 {
            return Err("Maximum participants cannot exceed 1000".to_string());
        }

        if self.invite_reward_percent < 0.0 || self.invite_reward_percent > 50.0 {
            return Err("Invite reward percentage must be between 0-50".to_string());
        }

        if self.duration_hours < 1 || self.duration_hours > 720 {
            // Maximum 30 days
            return Err("Validity period must be between 1-720 hours".to_string());
        }

        // Validate tier rules
        for (i, rule) in self.tier_rules.iter().enumerate() {
            if rule.tier_level != (i + 1) as i32 {
                return Err(format!("Tier rule {} level must be {}", i + 1, i + 1));
            }

            if rule.min_participants < 1 {
                return Err(format!(
                    "Tier rule {} minimum participants cannot be less than 1",
                    i + 1
                ));
            }

            if rule.max_participants < rule.min_participants {
                return Err(format!(
                    "Tier rule {} maximum participants cannot be less than minimum participants",
                    i + 1
                ));
            }

            if rule.price.parse::<f64>().is_err() {
                return Err(format!("Tier rule {} price format is incorrect", i + 1));
            }
        }

        Ok(())
    }
}

/// Create group final request
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateGroupRequest {
    pub session_id: String,
    pub activity_type: i32, // Activity type: 1-normal group, 2-NFT group, etc.
}

impl CreateGroupRequest {
    pub fn validate(&self) -> Result<(), String> {
        if self.activity_type < 1 || self.activity_type > 10 {
            return Err("Activity type must be between 1-10".to_string());
        }

        Ok(())
    }
}

// ==================== Image upload related request DTOs ====================

/// Image upload request
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageUploadRequest {
    pub session_id: Option<String>, // Optional, for session association
    pub image_type: Option<String>, // Image type: product, avatar, etc.
}

/// Join group request
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JoinGroupRequest {
    pub activity_id: i32,
    pub user_address: String,
    pub transaction_hash: String,
    pub paid_amount: String,     // Amount paid by user
    pub inviter_id: Option<i32>, // Optional inviter ID
}

impl JoinGroupRequest {
    pub fn validate(&self) -> Result<(), String> {
        if self.activity_id <= 0 {
            return Err("Activity ID must be greater than 0".to_string());
        }

        if self.user_address.trim().is_empty() {
            return Err("User address cannot be empty".to_string());
        }

        if self.user_address.len() < 20 || self.user_address.len() > 100 {
            return Err("User address format is incorrect".to_string());
        }

        if self.transaction_hash.trim().is_empty() {
            return Err("Transaction hash cannot be empty".to_string());
        }

        if self.transaction_hash.len() < 10 || self.transaction_hash.len() > 100 {
            return Err("Transaction hash format is incorrect".to_string());
        }

        if self.paid_amount.parse::<f64>().is_err() {
            return Err("Paid amount format is incorrect".to_string());
        }

        let paid_amount = self.paid_amount.parse::<f64>().unwrap();
        if paid_amount <= 0.0 {
            return Err("Paid amount must be greater than 0".to_string());
        }

        Ok(())
    }
}

/// Image info
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ImageInfo {
    pub image_id: String,
    pub image_url: String,
    pub image_name: String,
    pub image_size: u64,
    pub image_type: String,
    pub created_at: String,
}
