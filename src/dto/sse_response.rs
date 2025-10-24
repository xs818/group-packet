use crate::dto::group_response::{
    GroupProgressInfo, InviteStats, ParticipantInfo, TierPricingRuleResponse,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// SSE event types for group status updates
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GroupEventType {
    /// Group status changed (active, completed, expired, cancelled)
    StatusChanged,
    /// New participant joined the group
    ParticipantJoined,
    /// Participant left the group
    ParticipantLeft,
    /// Price tier changed based on participant count
    TierChanged,
    /// Group progress updated
    ProgressUpdated,
    /// Group activity expired
    Expired,
    /// Group activity completed (reached max participants)
    Completed,
    /// Group activity cancelled
    Cancelled,
    /// Heartbeat event to keep connection alive
    Heartbeat,
}

/// SSE event data for group status updates
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupEventData {
    /// Event type
    pub event_type: GroupEventType,
    /// Activity ID
    pub activity_id: i32,
    /// Timestamp when event occurred
    pub timestamp: DateTime<Utc>,
    /// Event-specific data
    pub data: GroupEventPayload,
}

/// Payload for different event types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "type")]
pub enum GroupEventPayload {
    /// Status change event
    StatusChanged {
        old_status: String,
        new_status: String,
        reason: Option<String>,
    },
    /// Participant joined event
    ParticipantJoined {
        participant: ParticipantInfo,
        new_participant_count: i32,
        new_price: String,
        new_tier: Option<TierPricingRuleResponse>,
    },
    /// Participant left event
    ParticipantLeft {
        participant: ParticipantInfo,
        new_participant_count: i32,
        new_price: String,
        new_tier: Option<TierPricingRuleResponse>,
    },
    /// Tier changed event
    TierChanged {
        old_tier: Option<TierPricingRuleResponse>,
        new_tier: Option<TierPricingRuleResponse>,
        old_price: String,
        new_price: String,
        participant_count: i32,
    },
    /// Progress updated event
    ProgressUpdated { progress: GroupProgressInfo },
    /// Group expired event
    Expired {
        final_participant_count: i32,
        final_price: String,
        final_tier: Option<TierPricingRuleResponse>,
    },
    /// Group completed event
    Completed {
        final_participant_count: i32,
        final_price: String,
        final_tier: Option<TierPricingRuleResponse>,
        completion_time: DateTime<Utc>,
    },
    /// Group cancelled event
    Cancelled {
        reason: String,
        cancelled_at: DateTime<Utc>,
    },
    /// Heartbeat event
    Heartbeat { server_time: DateTime<Utc> },
}

/// SSE connection configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SseConnectionConfig {
    /// Activity ID to monitor
    pub activity_id: i32,
    /// Heartbeat interval in seconds (default: 30)
    pub heartbeat_interval: Option<u64>,
    /// Connection timeout in seconds (default: 300)
    pub timeout: Option<u64>,
    /// Whether to include participant details in events
    pub include_participants: Option<bool>,
    /// Whether to include tier details in events
    pub include_tiers: Option<bool>,
}

/// SSE connection status
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SseConnectionStatus {
    /// Connection ID
    pub connection_id: String,
    /// Activity ID being monitored
    pub activity_id: i32,
    /// Connection start time
    pub connected_at: DateTime<Utc>,
    /// Last event timestamp
    pub last_event_at: Option<DateTime<Utc>>,
    /// Total events sent
    pub events_sent: u64,
    /// Connection status
    pub status: String, // "connected", "disconnected", "error"
}

/// Real-time group status summary for SSE
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RealtimeGroupStatus {
    /// Activity ID
    pub activity_id: i32,
    /// Current status
    pub status: String,
    /// Current participant count
    pub current_participants: i32,
    /// Maximum participants
    pub max_participants: i32,
    /// Progress percentage
    pub progress_percentage: f64,
    /// Current price
    pub current_price: String,
    /// Current tier
    pub current_tier: Option<TierPricingRuleResponse>,
    /// Remaining time in seconds
    pub remaining_time: i64,
    /// Last updated timestamp
    pub last_updated: DateTime<Utc>,
    /// Recent participants (last 5)
    pub recent_participants: Vec<ParticipantInfo>,
    /// Invite statistics
    pub invite_stats: InviteStats,
}

/// SSE error response
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SseError {
    /// Error code
    pub code: String,
    /// Error message
    pub message: String,
    /// Timestamp
    pub timestamp: DateTime<Utc>,
}

impl GroupEventData {
    /// Create a new group event
    pub fn new(event_type: GroupEventType, activity_id: i32, data: GroupEventPayload) -> Self {
        Self {
            event_type,
            activity_id,
            timestamp: Utc::now(),
            data,
        }
    }

    /// Create a heartbeat event
    pub fn heartbeat(activity_id: i32) -> Self {
        Self::new(
            GroupEventType::Heartbeat,
            activity_id,
            GroupEventPayload::Heartbeat {
                server_time: Utc::now(),
            },
        )
    }

    /// Create a status changed event
    pub fn status_changed(
        activity_id: i32,
        old_status: String,
        new_status: String,
        reason: Option<String>,
    ) -> Self {
        Self::new(
            GroupEventType::StatusChanged,
            activity_id,
            GroupEventPayload::StatusChanged {
                old_status,
                new_status,
                reason,
            },
        )
    }

    /// Create a participant joined event
    pub fn participant_joined(
        activity_id: i32,
        participant: ParticipantInfo,
        new_participant_count: i32,
        new_price: String,
        new_tier: Option<TierPricingRuleResponse>,
    ) -> Self {
        Self::new(
            GroupEventType::ParticipantJoined,
            activity_id,
            GroupEventPayload::ParticipantJoined {
                participant,
                new_participant_count,
                new_price,
                new_tier,
            },
        )
    }

    /// Create a tier changed event
    pub fn tier_changed(
        activity_id: i32,
        old_tier: Option<TierPricingRuleResponse>,
        new_tier: Option<TierPricingRuleResponse>,
        old_price: String,
        new_price: String,
        participant_count: i32,
    ) -> Self {
        Self::new(
            GroupEventType::TierChanged,
            activity_id,
            GroupEventPayload::TierChanged {
                old_tier,
                new_tier,
                old_price,
                new_price,
                participant_count,
            },
        )
    }

    /// Create a progress updated event
    pub fn progress_updated(activity_id: i32, progress: GroupProgressInfo) -> Self {
        Self::new(
            GroupEventType::ProgressUpdated,
            activity_id,
            GroupEventPayload::ProgressUpdated { progress },
        )
    }
}
