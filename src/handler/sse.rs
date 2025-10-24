use crate::dto::group_response::*;
use crate::dto::sse_response::*;
use crate::entity::{group_activity, tier_pricing, user, user_participation, user_wallet};
use crate::handler::prelude::*;
use crate::midle_ware::jwt::UserInfo;
use async_stream::stream;
use axum::extract::{Path, Query};
use axum::response::sse::{Event, KeepAlive, Sse};
use chrono::Utc;
use futures::stream::Stream;
use sea_orm::{ColumnTrait, EntityTrait, QueryOrder};
use std::collections::HashMap;
use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tokio::time::interval;
use uuid::Uuid;

/// Connection manager for SSE connections
#[derive(Debug, Clone)]
pub struct SseConnectionManager {
    connections: Arc<RwLock<HashMap<String, SseConnectionStatus>>>,
}

impl SseConnectionManager {
    pub fn new() -> Self {
        Self {
            connections: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn add_connection(&self, connection_id: String, activity_id: i32) {
        let mut connections = self.connections.write().await;
        connections.insert(
            connection_id.clone(),
            SseConnectionStatus {
                connection_id: connection_id.clone(),
                activity_id,
                connected_at: Utc::now(),
                last_event_at: None,
                events_sent: 0,
                status: "connected".to_string(),
            },
        );
    }

    pub async fn remove_connection(&self, connection_id: &str) {
        let mut connections = self.connections.write().await;
        connections.remove(connection_id);
    }

    pub async fn update_connection(&self, connection_id: &str, events_sent: u64) {
        let mut connections = self.connections.write().await;
        if let Some(connection) = connections.get_mut(connection_id) {
            connection.events_sent = events_sent;
            connection.last_event_at = Some(Utc::now());
        }
    }

    pub async fn get_connections_for_activity(&self, activity_id: i32) -> Vec<SseConnectionStatus> {
        let connections = self.connections.read().await;
        connections
            .values()
            .filter(|conn| conn.activity_id == activity_id)
            .cloned()
            .collect()
    }
}

impl Default for SseConnectionManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Global SSE connection manager
static SSE_CONNECTION_MANAGER: once_cell::sync::Lazy<SseConnectionManager> =
    once_cell::sync::Lazy::new(|| SseConnectionManager::new());

/// SSE query parameters
#[derive(Debug, serde::Deserialize)]
pub struct SseQuery {
    /// Heartbeat interval in seconds (default: 30)
    pub heartbeat_interval: Option<u64>,
    /// Connection timeout in seconds (default: 300)
    pub timeout: Option<u64>,
    /// Whether to include participant details in events
    pub include_participants: Option<bool>,
    /// Whether to include tier details in events
    pub include_tiers: Option<bool>,
}

/// Stream group status updates via SSE
pub async fn stream_group_status(
    user_info: UserInfo,
    Path(activity_id): Path<i32>,
    Query(params): Query<SseQuery>,
) -> Sse<impl Stream<Item = std::result::Result<Event, Infallible>>> {
    let connection_id = Uuid::new_v4().to_string();
    let heartbeat_interval = params.heartbeat_interval.unwrap_or(30);
    let timeout = params.timeout.unwrap_or(300);
    let include_participants = params.include_participants.unwrap_or(true);
    let include_tiers = params.include_tiers.unwrap_or(true);

    // Add connection to manager
    SSE_CONNECTION_MANAGER
        .add_connection(connection_id.clone(), activity_id)
        .await;

    // Create the stream
    let stream = stream! {
        let mut events_sent = 0u64;
        let mut last_status: Option<String> = None;
        let mut last_participant_count = 0i32;
        let mut last_price = String::new();
        let mut last_tier: Option<TierPricingRuleResponse> = None;

        // Send initial status
        match get_group_progress_internal_for_sse(activity_id, include_participants, include_tiers).await {
            Ok(progress) => {
                last_status = Some(progress.status.clone());
                last_participant_count = progress.current_participants;
                last_price = progress.current_price.clone();
                last_tier = progress.current_tier.clone();

                let event_data = GroupEventData::progress_updated(activity_id, progress);
                let event_json = serde_json::to_string(&event_data).unwrap_or_else(|_| "{}".to_string());

                yield Ok(Event::default()
                    .event("group-progress")
                    .data(event_json));

                events_sent += 1;
                SSE_CONNECTION_MANAGER.update_connection(&connection_id, events_sent).await;
            }
            Err(e) => {
                let error_event = GroupEventData::new(
                    GroupEventType::StatusChanged,
                    activity_id,
                    GroupEventPayload::StatusChanged {
                        old_status: "unknown".to_string(),
                        new_status: "error".to_string(),
                        reason: Some(e),
                    },
                );
                let event_json = serde_json::to_string(&error_event).unwrap_or_else(|_| "{}".to_string());

                yield Ok(Event::default()
                    .event("group-error")
                    .data(event_json));

                events_sent += 1;
                SSE_CONNECTION_MANAGER.update_connection(&connection_id, events_sent).await;
            }
        }

        // Create heartbeat interval
        let mut heartbeat_interval = interval(Duration::from_secs(heartbeat_interval));
        let mut timeout_interval = interval(Duration::from_secs(timeout));
        let mut check_interval = interval(Duration::from_secs(5)); // Check for changes every 5 seconds

        loop {
            tokio::select! {
                // Heartbeat
                _ = heartbeat_interval.tick() => {
                    let heartbeat_event = GroupEventData::heartbeat(activity_id);
                    let event_json = serde_json::to_string(&heartbeat_event).unwrap_or_else(|_| "{}".to_string());

                    yield Ok(Event::default()
                        .event("heartbeat")
                        .data(event_json));

                    events_sent += 1;
                    SSE_CONNECTION_MANAGER.update_connection(&connection_id, events_sent).await;
                }

                // Timeout
                _ = timeout_interval.tick() => {
                    // Connection timeout, break the loop
                    break;
                }

                // Check for changes
                _ = check_interval.tick() => {
                    match get_group_progress_internal_for_sse(activity_id, include_participants, include_tiers).await {
                        Ok(progress) => {
                            let mut has_changes = false;
                            let mut events_to_send = Vec::new();

                            // Check status change
                            if last_status.as_ref() != Some(&progress.status) {
                                let old_status = last_status.clone().unwrap_or_else(|| "unknown".to_string());
                                let new_status = progress.status.clone();
                                last_status = Some(new_status.clone());

                                let reason = match new_status.as_str() {
                                    "expired" => Some("Group activity has expired".to_string()),
                                    "completed" => Some("Group activity has reached maximum participants".to_string()),
                                    "cancelled" => Some("Group activity has been cancelled".to_string()),
                                    _ => None,
                                };

                                events_to_send.push(GroupEventData::status_changed(
                                    activity_id,
                                    old_status,
                                    new_status,
                                    reason,
                                ));
                                has_changes = true;
                            }

                            // Check participant count change
                            if last_participant_count != progress.current_participants {
                                let old_count = last_participant_count;
                                let new_count = progress.current_participants;
                                last_participant_count = new_count;

                                if new_count > old_count {
                                    // New participant joined
                                    if let Some(participant) = progress.participants.first() {
                                        events_to_send.push(GroupEventData::participant_joined(
                                            activity_id,
                                            participant.clone(),
                                            new_count,
                                            progress.current_price.clone(),
                                            progress.current_tier.clone(),
                                        ));
                                    }
                                } else if new_count < old_count {
                                    // Participant left (this is less common but possible)
                                    // We don't have the specific participant info, so we'll just send a progress update
                                    events_to_send.push(GroupEventData::progress_updated(activity_id, progress.clone()));
                                }
                                has_changes = true;
                            }

                            // Check price/tier change - fix the comparison issue
                            let tier_changed = match (&last_tier, &progress.current_tier) {
                                (Some(old), Some(new)) => old != new,
                                (None, Some(_)) | (Some(_), None) => true,
                                (None, None) => false,
                            };

                            if last_price != progress.current_price || tier_changed {
                                let old_price = last_price.clone();
                                let new_price = progress.current_price.clone();
                                let old_tier = last_tier.take();
                                let new_tier = progress.current_tier.clone();
                                last_price = new_price.clone();
                                last_tier = new_tier.clone();

                                events_to_send.push(GroupEventData::tier_changed(
                                    activity_id,
                                    old_tier,
                                    new_tier,
                                    old_price,
                                    new_price,
                                    progress.current_participants,
                                ));
                                has_changes = true;
                            }

                            // If no specific changes detected but we have a progress update, send it
                            if !has_changes {
                                events_to_send.push(GroupEventData::progress_updated(activity_id, progress));
                            }

                            // Send all events
                            for event_data in events_to_send {
                                let event_json = serde_json::to_string(&event_data).unwrap_or_else(|_| "{}".to_string());

                                yield Ok(Event::default()
                                    .event("group-update")
                                    .data(event_json));

                                events_sent += 1;
                            }

                            SSE_CONNECTION_MANAGER.update_connection(&connection_id, events_sent).await;
                        }
                        Err(e) => {
                            let error_event = GroupEventData::new(
                                GroupEventType::StatusChanged,
                                activity_id,
                                GroupEventPayload::StatusChanged {
                                    old_status: last_status.clone().unwrap_or_else(|| "unknown".to_string()),
                                    new_status: "error".to_string(),
                                    reason: Some(e),
                                },
                            );
                            let event_json = serde_json::to_string(&error_event).unwrap_or_else(|_| "{}".to_string());

                            yield Ok(Event::default()
                                .event("group-error")
                                .data(event_json));

                            events_sent += 1;
                            SSE_CONNECTION_MANAGER.update_connection(&connection_id, events_sent).await;
                        }
                    }
                }
            }
        }

        // Clean up connection
        SSE_CONNECTION_MANAGER.remove_connection(&connection_id).await;
    };

    Sse::new(stream).keep_alive(KeepAlive::default())
}

/// Internal function to get group progress for SSE (similar to get_group_progress_internal but with SSE-specific options)
async fn get_group_progress_internal_for_sse(
    activity_id: i32,
    include_participants: bool,
    include_tiers: bool,
) -> std::result::Result<GroupProgressInfo, String> {
    let db = DB().await;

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
    let (current_price, current_tier, next_tier) = calculate_current_price_and_tier_for_sse(
        &tier_rules,
        current_participants,
        &activity.initial_price,
        include_tiers,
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

    // Get participant info (only if requested)
    let mut participant_infos: Vec<ParticipantInfo> = Vec::new();
    if include_participants {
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
        tier_rules: if include_tiers {
            tier_rules
        } else {
            Vec::new()
        },
        current_tier: if include_tiers { current_tier } else { None },
        next_tier: if include_tiers { next_tier } else { None },
        participants: participant_infos,
        invite_stats,
    })
}

/// Calculate current price and tier for SSE (with optional tier inclusion)
fn calculate_current_price_and_tier_for_sse(
    tier_rules: &[TierPricingRuleResponse],
    current_participants: i32,
    initial_price: &rust_decimal::Decimal,
    include_tiers: bool,
) -> (
    String,
    Option<TierPricingRuleResponse>,
    Option<TierPricingRuleResponse>,
) {
    if !include_tiers || tier_rules.is_empty() {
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

/// Get SSE connection status for an activity
pub async fn get_sse_connections(Path(activity_id): Path<i32>) -> impl IntoResponse {
    let connections = SSE_CONNECTION_MANAGER
        .get_connections_for_activity(activity_id)
        .await;
    ApiResponse::ok(connections)
}
