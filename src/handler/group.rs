use crate::dto::group_request::*;
use crate::dto::group_response::*;
use crate::entity::{group_activity, tier_pricing, user, user_participation, user_wallet};
use crate::handler::prelude::*;
use crate::midle_ware::jwt::UserInfo;
use chrono::{Duration, Utc};
use rust_decimal::Decimal;
use sea_orm::{ColumnTrait, ConnectionTrait, EntityTrait, QueryOrder};
use serde_json;
use std::str::FromStr;
use uuid::Uuid;

/// Initialize group session
pub async fn init_group_session(Json(request): Json<InitGroupSessionRequest>) -> impl IntoResponse {
    let session_id = request
        .session_id
        .unwrap_or_else(|| Uuid::new_v4().to_string());
    let now = Utc::now();
    let expires_at = now + Duration::hours(24); // 24 hours expiration

    // Store session info to Redis
    let cache = CacheManager::instance().await;
    let session_key = format!("group_session:{}", session_id);

    let session_info = GroupSessionInfo {
        session_id: session_id.clone(),
        created_at: now,
        updated_at: now,
        expires_at,
        status: "active".to_string(),
        current_step: 1,
    };

    let session_data = serde_json::to_string(&session_info).unwrap_or_else(|_| "{}".to_string());

    let _ = cache
        .set_string_ex(&session_key, &session_data, 86400) // 24 hours expiration
        .await;

    ApiResponse::ok(session_info)
}

/// Save product info
pub async fn save_product_info(Json(request): Json<ProductInfoRequest>) -> impl IntoResponse {
    // Validate request parameters
    if let Err(err) = request.validate() {
        return ApiResponse::custom(
            StatusCode::UNPROCESSABLE_ENTITY,
            format!("Parameter validation failed: {}", err),
        );
    }

    // Verify if session exists
    let cache = CacheManager::instance().await;
    let session_key = format!("group_session:{}", request.session_id);

    let session_data: GroupSessionInfo = match cache.get_value(&session_key).await {
        Ok(data) => data,
        Err(_) => {
            return ApiResponse::custom(
                StatusCode::BAD_REQUEST,
                "Session does not exist or has expired".to_string(),
            );
        }
    };

    if session_data.status != "active" {
        return ApiResponse::custom(
            StatusCode::BAD_REQUEST,
            "Session has expired or is completed".to_string(),
        );
    }

    // Save product info to session
    let product_info = ProductInfoResponse {
        session_id: request.session_id.clone(),
        title: request.title,
        description: request.description,
        image_url: request.image_url,
        image_id: request.image_id,
        image_info: None, // Will be set when image is uploaded
        nft_address: request.nft_address,
        updated_at: Utc::now(),
    };

    let product_key = format!("group_product:{}", request.session_id);
    let product_data = serde_json::to_string(&product_info).unwrap_or_else(|_| "{}".to_string());

    let _ = cache
        .set_string_ex(&product_key, &product_data, 86400)
        .await;

    // Update session status
    let mut updated_session = session_data;
    updated_session.current_step = 2;
    updated_session.status = "active".to_string();

    let session_data = serde_json::to_string(&updated_session).unwrap_or_else(|_| "{}".to_string());

    let _ = cache
        .set_string_ex(&session_key, &session_data, 86400)
        .await;

    ApiResponse::ok(product_info)
}

/// Save group rules
pub async fn save_group_rules(Json(request): Json<GroupRulesRequest>) -> impl IntoResponse {
    // Validate request parameters
    if let Err(err) = request.validate() {
        return ApiResponse::custom(
            StatusCode::UNPROCESSABLE_ENTITY,
            format!("Parameter validation failed: {}", err),
        );
    }

    // Verify if session exists
    let cache = CacheManager::instance().await;
    let session_key = format!("group_session:{}", request.session_id);

    let session_data: GroupSessionInfo = match cache.get_value(&session_key).await {
        Ok(data) => data,
        Err(_) => {
            return ApiResponse::custom(
                StatusCode::BAD_REQUEST,
                "Session does not exist or has expired".to_string(),
            );
        }
    };

    if session_data.status != "active" || session_data.current_step < 2 {
        return ApiResponse::custom(
            StatusCode::BAD_REQUEST,
            "Please complete product information first".to_string(),
        );
    }

    // Convert tier rules
    let tier_rules: Vec<TierPricingRuleResponse> = request
        .tier_rules
        .iter()
        .map(|rule| TierPricingRuleResponse {
            tier_level: rule.tier_level,
            min_participants: rule.min_participants,
            max_participants: rule.max_participants,
            price: rule.price.clone(),
        })
        .collect();

    // Save group rules to session
    let group_rules = GroupRulesResponse {
        session_id: request.session_id.clone(),
        token_address: request.token_address,
        token_symbol: request.token_symbol,
        initial_price: request.initial_price,
        min_participants: request.min_participants,
        max_participants: request.max_participants,
        invite_reward_percent: request.invite_reward_percent,
        duration_hours: request.duration_hours,
        tier_rules: tier_rules.clone(),
        updated_at: Utc::now(),
    };

    let rules_key = format!("group_rules:{}", request.session_id);
    let rules_data = serde_json::to_string(&group_rules).unwrap_or_else(|_| "{}".to_string());

    let _ = cache.set_string_ex(&rules_key, &rules_data, 86400).await;

    // Update session status
    let mut updated_session = session_data;
    updated_session.current_step = 3;
    updated_session.status = "active".to_string();

    let session_data = serde_json::to_string(&updated_session).unwrap_or_else(|_| "{}".to_string());

    let _ = cache
        .set_string_ex(&session_key, &session_data, 86400)
        .await;

    ApiResponse::ok(group_rules)
}

/// Create group activity
#[axum::debug_handler]
pub async fn create_group_activity(
    user_info: UserInfo,
    Json(request): Json<CreateGroupRequest>,
) -> impl IntoResponse {
    // Validate request parameters
    if let Err(err) = request.validate() {
        return ApiResponse::custom(
            StatusCode::UNPROCESSABLE_ENTITY,
            format!("Parameter validation failed: {}", err),
        );
    }

    // Verify if session exists
    let cache = CacheManager::instance().await;
    let session_key = format!("group_session:{}", request.session_id);

    let session_data: GroupSessionInfo = match cache.get_value(&session_key).await {
        Ok(data) => data,
        Err(_) => {
            return ApiResponse::custom(
                StatusCode::BAD_REQUEST,
                "Session does not exist or has expired".to_string(),
            );
        }
    };

    if session_data.status != "active" || session_data.current_step < 3 {
        return ApiResponse::custom(
            StatusCode::BAD_REQUEST,
            "Please complete product information and group rules first".to_string(),
        );
    }

    // Get product info
    let product_key = format!("group_product:{}", request.session_id);
    let product_info: ProductInfoResponse = match cache.get_value(&product_key).await {
        Ok(data) => data,
        Err(_) => {
            return ApiResponse::custom(
                StatusCode::BAD_REQUEST,
                "Product information does not exist".to_string(),
            );
        }
    };

    // Get group rules
    let rules_key = format!("group_rules:{}", request.session_id);
    let group_rules: GroupRulesResponse = match cache.get_value(&rules_key).await {
        Ok(data) => data,
        Err(_) => {
            return ApiResponse::custom(
                StatusCode::BAD_REQUEST,
                "Group rules do not exist".to_string(),
            );
        }
    };

    // Generate share code
    let share_code = generate_share_code();
    let share_url = format!("{}/group/{}", APPCONFIG.server.domain, share_code);

    // Calculate time
    let now = Utc::now();
    let end_time = now + Duration::hours(group_rules.duration_hours as i64);

    // Create group activity
    let db = DB().await;
    let activity = group_activity::ActiveModel {
        title: Set(product_info.title.clone()),
        description: Set(product_info.description.clone()),
        image_url: Set(product_info.image_url.clone().unwrap_or_default()),
        nft_address: Set(product_info.nft_address.clone()),
        creator_id: Set(user_info.id as i32),
        token_address: Set(group_rules.token_address),
        token_symbol: Set(group_rules.token_symbol.clone()),
        initial_price: Set(Decimal::from_str(&group_rules.initial_price).unwrap_or_default()),
        min_participants: Set(Decimal::from(group_rules.min_participants)),
        max_participants: Set(Decimal::from(group_rules.max_participants)),
        invite_reward_percent: Set(
            Decimal::from_f64_retain(group_rules.invite_reward_percent).unwrap_or_default()
        ),
        start_time: Set(now),
        end_time: Set(end_time),
        created_at: Set(now),
        updated_at: Set(now),
        status: Set(1), // 1-active
        activity_type: Set(request.activity_type),
        share_code: Set(share_code.clone()),
        metadata: Set(Some(
            serde_json::to_string(&group_rules.tier_rules).unwrap_or_default(),
        )),
        ..Default::default()
    };

    let activity_result = match activity.insert(db).await {
        Ok(activity) => activity,
        Err(e) => {
            error!("Failed to create group activity: {}", e);
            return ApiResponse::custom(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to create group activity".to_string(),
            );
        }
    };

    // Create tier pricing rules
    for tier_rule in &group_rules.tier_rules {
        let tier_pricing = tier_pricing::ActiveModel {
            activity_id: Set(activity_result.id),
            tier_level: Set(tier_rule.tier_level),
            min_participants: Set(Decimal::from(tier_rule.min_participants)),
            max_participants: Set(Decimal::from(tier_rule.max_participants)),
            price: Set(Decimal::from_str(&tier_rule.price).unwrap_or_default()),
            created_at: Set(now),
            ..Default::default()
        };

        if let Err(e) = tier_pricing.insert(db).await {
            error!("Failed to create tier pricing rules: {}", e);
            // Here we can choose to rollback or continue
        }
    }

    // Get creator info
    let creator = match user::Entity::find_by_id(user_info.id as i32).one(db).await {
        Ok(Some(user)) => user,
        Ok(None) => {
            return ApiResponse::custom(StatusCode::NOT_FOUND, "User does not exist".to_string());
        }
        Err(e) => {
            error!("Failed to query user info: {}", e);
            return ApiResponse::custom(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to query user info".to_string(),
            );
        }
    };

    // Build group card info
    let group_card = GroupCardInfo {
        activity_id: activity_result.id,
        title: product_info.title,
        description: product_info.description,
        image_url: product_info.image_url,
        nft_address: product_info.nft_address,
        creator_id: user_info.id as i32,
        creator_name: creator.username.unwrap_or_default(),
        token_symbol: group_rules.token_symbol.clone(),
        current_price: group_rules.initial_price,
        min_participants: group_rules.min_participants,
        max_participants: group_rules.max_participants,
        current_participants: 0,
        invite_reward_percent: group_rules.invite_reward_percent,
        start_time: now,
        end_time,
        remaining_time: (end_time - now).num_seconds(),
        status: "active".to_string(),
        share_code: share_code.clone(),
        share_url,
        tier_rules: group_rules.tier_rules,
    };

    // Update session status to completed
    let mut updated_session = session_data;
    updated_session.status = "completed".to_string();
    updated_session.current_step = 4;

    let session_data = serde_json::to_string(&updated_session).unwrap_or_else(|_| "{}".to_string());

    let _ = cache
        .set_string_ex(&session_key, &session_data, 86400)
        .await;

    let response = CreateGroupResponse {
        activity_id: activity_result.id,
        group_card,
        success: true,
        message: "Group activity created successfully".to_string(),
    };

    ApiResponse::ok(response)
}

/// Get session status
pub async fn get_session_status(Path(session_id): Path<String>) -> impl IntoResponse {
    let cache = CacheManager::instance().await;
    let session_key = format!("group_session:{}", session_id);

    let session_data: GroupSessionInfo = match cache.get_value(&session_key).await {
        Ok(data) => data,
        Err(_) => {
            return ApiResponse::custom(
                StatusCode::NOT_FOUND,
                "Session does not exist".to_string(),
            );
        }
    };

    // Get product info (if exists)
    let product_key = format!("group_product:{}", session_id);
    let product_info: Option<ProductInfoResponse> = cache.get_value(&product_key).await.ok();

    // Get group rules (if exists)
    let rules_key = format!("group_rules:{}", session_id);
    let group_rules: Option<GroupRulesResponse> = cache.get_value(&rules_key).await.ok();

    let status = SessionStatus {
        session_id,
        status: session_data.status,
        current_step: session_data.current_step,
        product_info,
        group_rules,
        created_at: session_data.created_at,
        updated_at: session_data.updated_at,
    };

    ApiResponse::ok(status)
}

/// Get group progress by activity ID
pub async fn get_group_progress(Path(activity_id): Path<i32>) -> impl IntoResponse {
    let db = DB().await;

    // Get group activity
    let activity = match group_activity::Entity::find_by_id(activity_id)
        .one(db)
        .await
    {
        Ok(Some(activity)) => activity,
        Ok(None) => {
            return ApiResponse::custom(
                StatusCode::NOT_FOUND,
                "Group activity not found".to_string(),
            );
        }
        Err(e) => {
            error!("Failed to query group activity: {}", e);
            return ApiResponse::custom(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to query group activity".to_string(),
            );
        }
    };

    // Get creator info
    let creator = match user::Entity::find_by_id(activity.creator_id).one(db).await {
        Ok(Some(user)) => user,
        Ok(None) => {
            return ApiResponse::custom(StatusCode::NOT_FOUND, "Creator not found".to_string());
        }
        Err(e) => {
            error!("Failed to query creator info: {}", e);
            return ApiResponse::custom(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to query creator info".to_string(),
            );
        }
    };

    // Get current participants
    let participants = match user_participation::Entity::find()
        .filter(user_participation::Column::ActivityId.eq(activity_id))
        .filter(user_participation::Column::Status.eq(1)) // 1 = active
        .order_by_desc(user_participation::Column::JoinedAt)
        .all(db)
        .await
    {
        Ok(participants) => participants,
        Err(e) => {
            error!("Failed to query participants: {}", e);
            return ApiResponse::custom(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to query participants".to_string(),
            );
        }
    };

    let current_participants = participants.len() as i32;

    // Get tier pricing rules
    let tier_rules = match tier_pricing::Entity::find()
        .filter(tier_pricing::Column::ActivityId.eq(activity_id))
        .order_by_asc(tier_pricing::Column::TierLevel)
        .all(db)
        .await
    {
        Ok(rules) => rules
            .into_iter()
            .map(|rule| TierPricingRuleResponse {
                tier_level: rule.tier_level,
                min_participants: rule
                    .min_participants
                    .to_string()
                    .parse::<i32>()
                    .unwrap_or(0),
                max_participants: rule
                    .max_participants
                    .to_string()
                    .parse::<i32>()
                    .unwrap_or(0),
                price: rule.price.to_string(),
            })
            .collect(),
        Err(e) => {
            error!("Failed to query tier rules: {}", e);
            Vec::new()
        }
    };

    // Calculate current price and tier
    let (current_price, current_tier, next_tier) = calculate_current_price_and_tier(
        &tier_rules,
        current_participants,
        &activity.initial_price,
    );

    // Calculate progress percentage
    let max_participants = activity
        .max_participants
        .to_string()
        .parse::<i32>()
        .unwrap_or(0);
    let progress_percentage = if max_participants > 0 {
        (current_participants as f64 / max_participants as f64) * 100.0
    } else {
        0.0
    };

    // Calculate remaining time
    let now = Utc::now();
    let remaining_time = if now < activity.end_time {
        (activity.end_time - now).num_seconds()
    } else {
        0
    };

    // Determine status
    let status = if now > activity.end_time {
        "expired".to_string()
    } else if current_participants >= max_participants {
        "completed".to_string()
    } else if activity.status == 0 {
        "cancelled".to_string()
    } else {
        "active".to_string()
    };

    // Get participant info
    let mut participant_infos: Vec<ParticipantInfo> = Vec::new();
    for p in participants {
        // Get user info for each participant through user_wallet
        let user_wallet_info = user_wallet::Entity::find()
            .filter(user_wallet::Column::WalletAddress.eq(&p.user_address))
            .one(db)
            .await
            .ok()
            .flatten();

        let user_info = if let Some(wallet) = user_wallet_info {
            user::Entity::find_by_id(wallet.user_id)
                .one(db)
                .await
                .ok()
                .flatten()
        } else {
            None
        };

        let participant_info = ParticipantInfo {
            user_id: user_info.as_ref().map(|u| u.id).unwrap_or(0),
            username: user_info
                .as_ref()
                .and_then(|u| u.username.clone())
                .unwrap_or_else(|| "Unknown".to_string()),
            wallet_address: p.user_address,
            joined_at: p.joined_at,
            invite_count: 0, // TODO: Calculate invite count
            reward_amount: p.paid_amount.to_string(),
        };
        participant_infos.push(participant_info);
    }

    // Calculate invite stats (simplified for now)
    let invite_stats = InviteStats {
        total_invites: 0, // TODO: Calculate from invitation_relation table
        successful_invites: 0,
        total_rewards: "0".to_string(),
        pending_rewards: "0".to_string(),
    };

    // Generate share URL
    let share_url = format!("{}/group/{}", APPCONFIG.server.domain, activity.share_code);

    let progress_info = GroupProgressInfo {
        activity_id: activity.id,
        title: activity.title,
        description: activity.description,
        image_url: if activity.image_url.is_empty() {
            None
        } else {
            Some(activity.image_url)
        },
        nft_address: activity.nft_address,
        creator_id: activity.creator_id,
        creator_name: creator.username.unwrap_or_else(|| "Unknown".to_string()),
        token_symbol: activity.token_symbol,
        current_price,
        min_participants: activity
            .min_participants
            .to_string()
            .parse::<i32>()
            .unwrap_or(0),
        max_participants: max_participants,
        current_participants,
        progress_percentage,
        invite_reward_percent: activity
            .invite_reward_percent
            .to_string()
            .parse::<f64>()
            .unwrap_or(0.0),
        start_time: activity.start_time,
        end_time: activity.end_time,
        remaining_time,
        status,
        share_code: activity.share_code,
        share_url,
        tier_rules,
        current_tier,
        next_tier,
        participants: participant_infos,
        invite_stats,
    };

    ApiResponse::ok(progress_info)
}

/// Calculate current price and tier based on participants
fn calculate_current_price_and_tier(
    tier_rules: &[TierPricingRuleResponse],
    current_participants: i32,
    initial_price: &Decimal,
) -> (
    String,
    Option<TierPricingRuleResponse>,
    Option<TierPricingRuleResponse>,
) {
    if tier_rules.is_empty() {
        return (initial_price.to_string(), None, None);
    }

    // Find current tier
    let current_tier = tier_rules
        .iter()
        .find(|rule| {
            current_participants >= rule.min_participants
                && current_participants <= rule.max_participants
        })
        .cloned();

    // Find next tier
    let next_tier = tier_rules
        .iter()
        .find(|rule| current_participants < rule.min_participants)
        .cloned();

    let current_price = current_tier
        .as_ref()
        .map(|tier| tier.price.clone())
        .unwrap_or_else(|| initial_price.to_string());

    (current_price, current_tier, next_tier)
}

/// Join group activity
pub async fn join_group(
    _user_info: UserInfo,
    Json(request): Json<JoinGroupRequest>,
) -> impl IntoResponse {
    // Validate request parameters
    if let Err(err) = request.validate() {
        return ApiResponse::custom(
            StatusCode::UNPROCESSABLE_ENTITY,
            format!("Parameter validation failed: {}", err),
        );
    }

    let db = DB().await;

    // Get group activity
    let activity = match group_activity::Entity::find_by_id(request.activity_id)
        .one(db)
        .await
    {
        Ok(Some(activity)) => activity,
        Ok(None) => {
            return ApiResponse::custom(
                StatusCode::NOT_FOUND,
                "Group activity not found".to_string(),
            );
        }
        Err(e) => {
            error!("Failed to query group activity: {}", e);
            return ApiResponse::custom(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to query group activity".to_string(),
            );
        }
    };

    // Check if activity is still active
    let now = Utc::now();
    if now > activity.end_time {
        return ApiResponse::custom(
            StatusCode::BAD_REQUEST,
            "Group activity has expired".to_string(),
        );
    }

    if activity.status != 1 {
        return ApiResponse::custom(
            StatusCode::BAD_REQUEST,
            "Group activity is not active".to_string(),
        );
    }

    // Check if user has already joined this activity
    let existing_participation = match user_participation::Entity::find()
        .filter(user_participation::Column::ActivityId.eq(request.activity_id))
        .filter(user_participation::Column::UserAddress.eq(&request.user_address))
        .filter(user_participation::Column::Status.eq(1)) // 1 = active
        .one(db)
        .await
    {
        Ok(Some(_)) => true,
        Ok(None) => false,
        Err(e) => {
            error!("Failed to check existing participation: {}", e);
            return ApiResponse::custom(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to check existing participation".to_string(),
            );
        }
    };

    if existing_participation {
        return ApiResponse::custom(
            StatusCode::BAD_REQUEST,
            "User has already joined this group activity".to_string(),
        );
    }

    // Check if group is full
    let current_participants = match user_participation::Entity::find()
        .filter(user_participation::Column::ActivityId.eq(request.activity_id))
        .filter(user_participation::Column::Status.eq(1))
        .all(db)
        .await
    {
        Ok(participants) => participants.len() as i32,
        Err(e) => {
            error!("Failed to count participants: {}", e);
            return ApiResponse::custom(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to count participants".to_string(),
            );
        }
    };

    let max_participants = activity
        .max_participants
        .to_string()
        .parse::<i32>()
        .unwrap_or(0);
    if current_participants >= max_participants {
        return ApiResponse::custom(
            StatusCode::BAD_REQUEST,
            "Group activity is full".to_string(),
        );
    }

    // Get tier pricing rules
    let tier_rules = match tier_pricing::Entity::find()
        .filter(tier_pricing::Column::ActivityId.eq(request.activity_id))
        .order_by_asc(tier_pricing::Column::TierLevel)
        .all(db)
        .await
    {
        Ok(rules) => rules
            .into_iter()
            .map(|rule| TierPricingRuleResponse {
                tier_level: rule.tier_level,
                min_participants: rule
                    .min_participants
                    .to_string()
                    .parse::<i32>()
                    .unwrap_or(0),
                max_participants: rule
                    .max_participants
                    .to_string()
                    .parse::<i32>()
                    .unwrap_or(0),
                price: rule.price.to_string(),
            })
            .collect(),
        Err(e) => {
            error!("Failed to query tier rules: {}", e);
            Vec::new()
        }
    };

    // Calculate current price and tier
    let (current_price, current_tier, _) = calculate_current_price_and_tier(
        &tier_rules,
        current_participants,
        &activity.initial_price,
    );

    let final_price = Decimal::from_str(&current_price).unwrap_or_default();
    let paid_amount = Decimal::from_str(&request.paid_amount).unwrap_or_default();
    let tier_level = current_tier.map(|t| t.tier_level).unwrap_or(1);

    // Create user participation record
    let participation = user_participation::ActiveModel {
        activity_id: Set(request.activity_id),
        user_address: Set(request.user_address.clone()),
        transaction_hash: Set(request.transaction_hash.clone()),
        paid_amount: Set(paid_amount),
        final_price: Set(final_price),
        refund_amount: Set(Decimal::ZERO), // Will be calculated later if needed
        tier_level: Set(tier_level),
        inviter_id: Set(request.inviter_id),
        joined_at: Set(now),
        refunded_at: Set(None),
        status: Set(1), // 1 = active
        metadata: Set(None),
        ..Default::default()
    };

    let participation_result = match participation.insert(db).await {
        Ok(participation) => participation,
        Err(e) => {
            error!("Failed to create user participation: {}", e);
            return ApiResponse::custom(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to join group activity".to_string(),
            );
        }
    };

    // Get updated group progress
    let group_progress = match get_group_progress_internal(db, request.activity_id).await {
        Ok(progress) => Some(progress),
        Err(e) => {
            error!("Failed to get updated group progress: {}", e);
            None
        }
    };

    let response = JoinGroupResponse {
        participation_id: participation_result.id,
        activity_id: request.activity_id,
        user_address: request.user_address,
        paid_amount: request.paid_amount,
        final_price: current_price,
        tier_level,
        joined_at: now,
        status: "success".to_string(),
        message: "Successfully joined group activity".to_string(),
        group_progress,
    };

    ApiResponse::ok(response)
}

/// Internal function to get group progress (reused from get_group_progress)
async fn get_group_progress_internal(
    db: &impl ConnectionTrait,
    activity_id: i32,
) -> std::result::Result<GroupProgressInfo, String> {
    // Get group activity
    let activity = match group_activity::Entity::find_by_id(activity_id)
        .one(db)
        .await
    {
        Ok(Some(activity)) => activity,
        Ok(None) => return Err("Group activity not found".to_string()),
        Err(e) => {
            error!("Failed to query group activity: {}", e);
            return Err(format!("Failed to query group activity: {}", e));
        }
    };

    // Get creator info
    let creator = match user::Entity::find_by_id(activity.creator_id).one(db).await {
        Ok(Some(user)) => user,
        Ok(None) => return Err("Creator not found".to_string()),
        Err(e) => {
            error!("Failed to query creator info: {}", e);
            return Err(format!("Failed to query creator info: {}", e));
        }
    };

    // Get current participants
    let participants = match user_participation::Entity::find()
        .filter(user_participation::Column::ActivityId.eq(activity_id))
        .filter(user_participation::Column::Status.eq(1)) // 1 = active
        .order_by_desc(user_participation::Column::JoinedAt)
        .all(db)
        .await
    {
        Ok(participants) => participants,
        Err(e) => {
            error!("Failed to query participants: {}", e);
            return Err(format!("Failed to query participants: {}", e));
        }
    };

    let current_participants = participants.len() as i32;

    // Get tier pricing rules
    let tier_rules = match tier_pricing::Entity::find()
        .filter(tier_pricing::Column::ActivityId.eq(activity_id))
        .order_by_asc(tier_pricing::Column::TierLevel)
        .all(db)
        .await
    {
        Ok(rules) => rules
            .into_iter()
            .map(|rule| TierPricingRuleResponse {
                tier_level: rule.tier_level,
                min_participants: rule
                    .min_participants
                    .to_string()
                    .parse::<i32>()
                    .unwrap_or(0),
                max_participants: rule
                    .max_participants
                    .to_string()
                    .parse::<i32>()
                    .unwrap_or(0),
                price: rule.price.to_string(),
            })
            .collect(),
        Err(e) => {
            error!("Failed to query tier rules: {}", e);
            Vec::new()
        }
    };

    // Calculate current price and tier
    let (current_price, current_tier, next_tier) = calculate_current_price_and_tier(
        &tier_rules,
        current_participants,
        &activity.initial_price,
    );

    // Calculate progress percentage
    let max_participants = activity
        .max_participants
        .to_string()
        .parse::<i32>()
        .unwrap_or(0);
    let progress_percentage = if max_participants > 0 {
        (current_participants as f64 / max_participants as f64) * 100.0
    } else {
        0.0
    };

    // Calculate remaining time
    let now = Utc::now();
    let remaining_time = if now < activity.end_time {
        (activity.end_time - now).num_seconds()
    } else {
        0
    };

    // Determine status
    let status = if now > activity.end_time {
        "expired".to_string()
    } else if current_participants >= max_participants {
        "completed".to_string()
    } else if activity.status == 0 {
        "cancelled".to_string()
    } else {
        "active".to_string()
    };

    // Get participant info
    let mut participant_infos: Vec<ParticipantInfo> = Vec::new();
    for p in participants {
        // Get user info for each participant through user_wallet
        let user_wallet_info = user_wallet::Entity::find()
            .filter(user_wallet::Column::WalletAddress.eq(&p.user_address))
            .one(db)
            .await
            .ok()
            .flatten();

        let user_info = if let Some(wallet) = user_wallet_info {
            user::Entity::find_by_id(wallet.user_id)
                .one(db)
                .await
                .ok()
                .flatten()
        } else {
            None
        };

        let participant_info = ParticipantInfo {
            user_id: user_info.as_ref().map(|u| u.id).unwrap_or(0),
            username: user_info
                .as_ref()
                .and_then(|u| u.username.clone())
                .unwrap_or_else(|| "Unknown".to_string()),
            wallet_address: p.user_address,
            joined_at: p.joined_at,
            invite_count: 0, // TODO: Calculate invite count
            reward_amount: p.paid_amount.to_string(),
        };
        participant_infos.push(participant_info);
    }

    // Calculate invite stats (simplified for now)
    let invite_stats = InviteStats {
        total_invites: 0, // TODO: Calculate from invitation_relation table
        successful_invites: 0,
        total_rewards: "0".to_string(),
        pending_rewards: "0".to_string(),
    };

    // Generate share URL
    let share_url = format!("{}/group/{}", APPCONFIG.server.domain, activity.share_code);

    Ok(GroupProgressInfo {
        activity_id: activity.id,
        title: activity.title,
        description: activity.description,
        image_url: if activity.image_url.is_empty() {
            None
        } else {
            Some(activity.image_url)
        },
        nft_address: activity.nft_address,
        creator_id: activity.creator_id,
        creator_name: creator.username.unwrap_or_else(|| "Unknown".to_string()),
        token_symbol: activity.token_symbol,
        current_price,
        min_participants: activity
            .min_participants
            .to_string()
            .parse::<i32>()
            .unwrap_or(0),
        max_participants: max_participants,
        current_participants,
        progress_percentage,
        invite_reward_percent: activity
            .invite_reward_percent
            .to_string()
            .parse::<f64>()
            .unwrap_or(0.0),
        start_time: activity.start_time,
        end_time: activity.end_time,
        remaining_time,
        status,
        share_code: activity.share_code,
        share_url,
        tier_rules,
        current_tier,
        next_tier,
        participants: participant_infos,
        invite_stats,
    })
}

/// Generate share code
fn generate_share_code() -> String {
    // Generate 8-character random string
    use rand::Rng;
    const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    let mut rng = rand::rng();

    (0..8)
        .map(|_| {
            let idx = rng.random_range(0..CHARSET.len());
            CHARSET[idx] as char
        })
        .collect()
}
