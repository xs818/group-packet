use serde::{Deserialize, Serialize};

#[derive(Serialize, Clone, Deserialize)]
pub struct UserInfoDetail {
    pub id: i64,
    pub username: Option<String>,
}

use crate::dto::request::ChainType;

#[derive(Serialize, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NonceResponse {
    pub nonce: String,
    pub message: String,
    pub chain_id: u64,
    pub expires_in: u64, // Expiration time (seconds)
    pub chain_type: ChainType,
}

#[derive(Serialize, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyLoginResponse {
    pub token: String,
    pub token_type: String,
    pub expires_in: i64, // JWT expiration time (seconds)
    pub user_info: UserInfoDetail,
}

#[derive(Serialize, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NonceData {
    pub nonce: String,
    pub wallet_address: String,
    pub chain_type: ChainType,
    pub created_at: i64,
    pub chain_id: u64,
}
