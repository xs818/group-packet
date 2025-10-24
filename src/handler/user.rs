use crate::chain::verify_chain_signature;
use crate::chain::{evm::*, solana::*};
use crate::dto::request::{GetNonceRequest, VerifyLoginRequest};
use crate::dto::response::{NonceData, NonceResponse, UserInfoDetail, VerifyLoginResponse};
use crate::entity::{user, user_wallet};
use crate::handler::prelude::*;
use crate::midle_ware::jwt::{AuthPayload, TokenManager, authorize};
use alloy::primitives::{
    Address, B256, Signature, U256, address,
    utils::{Unit, format_ether},
};
use base64::{Engine as _, engine::general_purpose};
use chrono::{Timelike, Utc};
use fake::Dummy;
use fake::faker::internet::en::{Password, SafeEmail, Username};
use garde::Validate;
use rand::Rng;
use sea_orm::{Set, TransactionTrait};
use serde::{Deserialize, Serialize};
use std::str::FromStr;

pub async fn get_nonce(Json(request): Json<GetNonceRequest>) -> impl IntoResponse {
    // Validate request parameters
    if let Err(err) = request.validate() {
        return ApiResponse::custom(
            StatusCode::UNPROCESSABLE_ENTITY,
            format!("Parameter validation failed: {}", err),
        );
    }

    let address = Address::from_str(&request.wallet_address);

    let address_result = match address {
        Ok(address) => address,
        Err(e) => {
            return ApiResponse::custom(
                StatusCode::BAD_REQUEST,
                format!("Invalid wallet address: {}", e),
            );
        }
    };

    // Generate a secure random nonce
    let nonce = generate_secure_nonce();

    // Set timestamp
    let issued_at = Utc::now();
    let expiration_time = issued_at + chrono::Duration::minutes(5); // Expires in 5 minutes

    // Create SIWE message
    let siwe_message = SiweMessage {
        domain: APPCONFIG.server.domain.clone(),
        address: address_result,
        statement: Some("Sign in to authenticate your wallet".to_string()),
        uri: format!("https://{}", APPCONFIG.server.domain),
        version: "1".to_string(),
        chain_id: request.chain_id,
        nonce: nonce.clone(),
        issued_at,
        expiration_time: Some(expiration_time),
        not_before: None,
        request_id: None,
        resources: vec![],
    };

    let message = siwe_message.prepare_message();

    // Store nonce to Redis, associated with wallet address and chain type, set expiration time
    let wallet_key = match request.chain_type {
        crate::dto::request::ChainType::Solana => request.wallet_address.clone(),
        _ => request.wallet_address.to_lowercase(), // Convert EVM address to lowercase
    };
    let cache_key = format!("nonce:{}:{}", request.chain_type.as_u8(), wallet_key);
    let cache = CacheManager::instance().await;

    // Store nonce to Redis, set expiration time
    // Storage format: {"nonce": "xxx", "wallet_address": "xxx", "chain_type": "xxx", "created_at": timestamp}
    let nonce_data = NonceData {
        nonce: nonce.clone(),
        wallet_address: request.wallet_address,
        chain_type: request.chain_type.clone(),
        chain_id: request.chain_id,
        created_at: Utc::now().timestamp_millis(),
    };

    let expires_in = 300;

    let _ = cache
        .set_string_ex(
            &cache_key,
            &serde_json::to_string(&nonce_data).unwrap_or_else(|_| "{}".to_string()),
            expires_in,
        )
        .await;

    let response = NonceResponse {
        nonce,
        message,
        chain_id: request.chain_id,
        expires_in: expiration_time.timestamp() as u64,
        chain_type: request.chain_type,
    };

    ApiResponse::ok(response)
}

/// Generate secure random nonce
fn generate_secure_nonce() -> String {
    // Generate 6 bytes of random data, convert to Base64 to get 8-character nonce
    let mut rng = rand::rng();
    let mut nonce_bytes = [0u8; 6];
    for i in 0..6 {
        nonce_bytes[i] = rng.random_range(0..=255);
    }

    // Use Base64 encoding, more compact
    general_purpose::STANDARD.encode(nonce_bytes)
}

pub async fn verify_login(Json(req): Json<VerifyLoginRequest>) -> impl IntoResponse {
    // Validate request parameters
    if let Err(err) = req.validate() {
        return ApiResponse::custom(
            StatusCode::UNPROCESSABLE_ENTITY,
            format!("Parameter validation failed: {}", err),
        );
    }

    let message = match &req.message {
        Some(message) => message.as_str(),
        None => {
            return ApiResponse::custom(
                StatusCode::BAD_REQUEST,
                "Message cannot be empty".to_string(),
            );
        }
    };

    let siwe_message = match SiweMessage::from_str(message) {
        Ok(message) => message,
        Err(e) => {
            return ApiResponse::custom(
                StatusCode::BAD_REQUEST,
                format!("Message format error: {}", e),
            );
        }
    };

    if let Err(e) = siwe_message.validate_time() {
        return ApiResponse::custom(
            StatusCode::BAD_REQUEST,
            format!("Message time error: {}", e),
        );
    }

    // Get nonce data from Redis
    let wallet_key = match req.chain_type {
        crate::dto::request::ChainType::Solana => req.wallet_address.clone(),
        _ => req.wallet_address.to_lowercase(), // Convert EVM address to lowercase
    };
    let cache_key = format!("nonce:{}:{}", req.chain_type.as_u8(), wallet_key);
    let cache = CacheManager::instance().await;

    // Get and delete nonce (one-time use)
    let nonce_data: NonceData = match cache.get_oneuse_value(&cache_key).await {
        Ok(data) => data,
        Err(_) => {
            return ApiResponse::custom(
                StatusCode::BAD_REQUEST,
                "Nonce does not exist or has expired".to_string(),
            );
        }
    };

    info!(
        "nonce_data: {}",
        serde_json::to_string(&nonce_data).unwrap_or_else(|_| "{}".to_string())
    );

    if nonce_data.nonce != req.nonce {
        return ApiResponse::custom(StatusCode::BAD_REQUEST, "Nonce does not match".to_string());
    }

    if nonce_data.chain_id != siwe_message.chain_id {
        return ApiResponse::custom(
            StatusCode::BAD_REQUEST,
            "Chain ID does not match".to_string(),
        );
    }

    // Verify signature
    if let Err(err) = verify_chain_signature(&req) {
        return ApiResponse::custom(
            StatusCode::BAD_REQUEST,
            format!("Signature verification failed: {}", err),
        );
    }

    // Create or get user info
    let user_info = match create_or_get_user(&req, &siwe_message).await {
        Ok(user) => user,
        Err(e) => {
            error!("Failed to create or get user: {}", e);
            return ApiResponse::custom(
                StatusCode::INTERNAL_SERVER_ERROR,
                "User info processing failed".to_string(),
            );
        }
    };

    // Generate JWT token
    let token_id = chrono::Utc::now().timestamp_millis() as i64;
    let auth_payload = AuthPayload {
        id: user_info.id as i64,
        address: req.wallet_address.clone(),
        username: user_info.username.clone(),
        chain_id: siwe_message.chain_id,
        chain_type: req.chain_type.to_string(),
        did: user_info.id as i64, // Use user ID as device ID
        rid: 1,                   // Role ID, can be adjusted as needed
    };

    let auth_body = match authorize(auth_payload, token_id).await {
        Ok(auth) => auth,
        Err(e) => {
            error!("JWT token generation failed: {:?}", e);
            return ApiResponse::custom(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Token generation failed".to_string(),
            );
        }
    };

    // Store JWT token to Redis
    if let Err(e) = TokenManager::store_token(
        &auth_body.token,
        user_info.id as i64,
        &req.wallet_address,
        siwe_message.chain_id,
        &req.chain_type.to_string(),
        auth_body.exp_in as i32,
    )
    .await
    {
        error!("Token storage failed: {:?}", e);
        return ApiResponse::custom(
            StatusCode::INTERNAL_SERVER_ERROR,
            "server error.".to_string(),
        );
    }

    let response = VerifyLoginResponse {
        token: auth_body.token,
        token_type: "Bearer".to_string(),
        expires_in: auth_body.exp_in,
        user_info: UserInfoDetail {
            id: user_info.id as i64,
            username: user_info.username,
        },
    };

    ApiResponse::ok(response)
}

/// Create or get user info
async fn create_or_get_user(
    req: &VerifyLoginRequest,
    siwe_message: &SiweMessage,
) -> Result<user::Model> {
    let db = DB().await;
    let wallet_address = req.wallet_address.to_lowercase();
    let chain_id = siwe_message.chain_id;

    // First check if user with this wallet address already exists
    let existing_wallet = user_wallet::Entity::find()
        .filter(user_wallet::Column::WalletAddress.eq(&wallet_address))
        .filter(user_wallet::Column::ChainId.eq(chain_id.to_string()))
        .one(db)
        .await?;

    if let Some(wallet) = existing_wallet {
        // If wallet already exists, update last used time and return user info
        let user_id = wallet.user_id;
        let mut wallet_active: user_wallet::ActiveModel = wallet.into();
        wallet_active.last_used_at = Set(Some(Utc::now()));
        wallet_active.save(db).await?;

        // Get user info
        let user = user::Entity::find_by_id(user_id)
            .one(db)
            .await?
            .ok_or("User does not exist")?;

        return Ok(user);
    }

    // If wallet does not exist, create new user and wallet record
    let now = Utc::now();

    // Create user
    let new_user = user::ActiveModel {
        username: Set(Some(format!("user_{}", &wallet_address[..8]))),
        display_name: Set(Some(format!("User {}", &wallet_address[..8]))),
        status: Set(1),     // Normal status
        role: Set(1),       // Regular user
        kyc_status: Set(1), // Unverified
        last_login_at: Set(Some(now)),
        created_at: Set(now),
        updated_at: Set(now),
        ..Default::default()
    };

    let user_result = new_user.insert(db).await?;

    // Create wallet record
    let new_wallet = user_wallet::ActiveModel {
        user_id: Set(user_result.id),
        wallet_address: Set(wallet_address),
        chain_id: Set(chain_id.to_string()),
        wallet_type: Set(req.chain_type.to_string()),
        is_primary: Set(1), // Primary wallet
        connected_at: Set(now),
        last_used_at: Set(Some(now)),
        status: Set(1), // Normal status
        ..Default::default()
    };

    new_wallet.insert(db).await?;

    Ok(user_result)
}

pub async fn get_user_info(id: i64) -> Result<UserInfoDetail> {
    // Convert i64 to i32, because id in database is i32 type
    let user_id = id as i32;

    // Query user info
    let user = user::Entity::find_by_id(user_id)
        .one(DB().await)
        .await?
        .ok_or_else(|| Error::not_found("User does not exist"))?;

    Ok(UserInfoDetail {
        id: user.id as i64,
        username: user.username,
    })
}

/// User logout, revoke token
pub async fn logout(Json(req): Json<serde_json::Value>) -> impl IntoResponse {
    let token = match req.get("token").and_then(|t| t.as_str()) {
        Some(token) => token,
        None => {
            return ApiResponse::custom(
                StatusCode::BAD_REQUEST,
                "Token cannot be empty".to_string(),
            );
        }
    };

    match TokenManager::revoke_token(token).await {
        Ok(_) => ApiResponse::ok(serde_json::json!({
            "message": "Logout successful"
        })),
        Err(e) => {
            error!("Token revocation failed: {:?}", e);
            ApiResponse::custom(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Logout failed".to_string(),
            )
        }
    }
}
