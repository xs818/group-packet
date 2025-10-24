use axum::{
    RequestPartsExt, async_trait,
    extract::FromRequestParts,
    http::{StatusCode, request::Parts},
    response::{IntoResponse, Response},
};
use axum_extra::{
    TypedHeader,
    headers::{Authorization, authorization::Bearer},
};
use chrono::Local;

use crate::cache::CacheManager;
use crate::common::ApiResponse;
use crate::config::APPCONFIG;
use crate::handler::user;
use jsonwebtoken::{
    DecodingKey, EncodingKey, Header, Validation, decode, encode, errors::ErrorKind,
};
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};

// use crate::service::sys::s_sys_user;

pub struct Keys {
    pub encoding: EncodingKey,
    pub decoding: DecodingKey,
}
pub static KEYS: Lazy<Keys> = Lazy::new(|| {
    let secret = &APPCONFIG.auth.jwt.secret;
    Keys::new(secret.as_bytes())
});
impl Keys {
    fn new(secret: &[u8]) -> Self {
        Self {
            encoding: EncodingKey::from_secret(secret),
            decoding: DecodingKey::from_secret(secret),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserInfo {
    pub id: i64,
    pub address: String,
    pub chain_id: u64,
    pub chain_type: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct AuthPayload {
    pub id: i64,
    pub address: String,
    pub username: Option<String>,
    pub chain_id: u64,
    pub chain_type: String,
    pub did: i64,
    pub rid: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub id: i64,
    pub address: String,
    pub chain_id: u64,
    pub chain_type: String,
    pub exp: i64,
}

#[async_trait]
impl<S> FromRequestParts<S> for UserInfo
where
    S: Send + Sync,
{
    type Rejection = AuthError;
    /// Inject user info into request
    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let token_v = get_bear_token(parts).await?;
        // Decode the user data

        let token_data = match decode::<Claims>(&token_v, &KEYS.decoding, &Validation::default()) {
            Ok(token) => {
                // Verify if token exists in Redis (not expired and not revoked)
                match TokenManager::validate_token(&token_v).await {
                    Ok(exists) => {
                        if !exists {
                            return Err(AuthError::CheckOutToken);
                        }
                    }
                    Err(_) => {
                        return Err(AuthError::CheckOutToken);
                    }
                }
                token
            }

            Err(err) => match *err.kind() {
                ErrorKind::InvalidToken => {
                    return Err(AuthError::InvalidToken);
                }
                ErrorKind::ExpiredSignature => {
                    return Err(AuthError::MissingCredentials);
                }
                _ => {
                    tracing::info!("AuthError:{:?}", err);
                    return Err(AuthError::TokenParseError);
                }
            },
        };
        let claims: Claims = token_data.claims;

        let userinfo = user::get_user_info(claims.id).await;

        let userinfo = match userinfo {
            Ok(user) => user,
            Err(err) => {
                tracing::info!("AuthError:{:?}", err);
                return Err(AuthError::NoneRole);
            }
        };
        tracing::info!(" userinfo.id:{:?}", userinfo.id);
        let user = UserInfo {
            id: userinfo.id,
            address: claims.address,
            chain_id: claims.chain_id,
            chain_type: claims.chain_type,
        };
        parts.extensions.insert(user.clone());
        Ok(user)
    }
}

pub async fn get_bear_token(parts: &mut Parts) -> Result<String, AuthError> {
    // Extract the token from the authorization header
    let auth_header = parts
        .headers
        .get("Authorization")
        .ok_or(AuthError::InvalidToken)?;

    let auth_str = auth_header.to_str().map_err(|_| AuthError::InvalidToken)?;

    let bearer_data = auth_str
        .strip_prefix("Bearer ")
        .ok_or(AuthError::InvalidToken)?;

    Ok(bearer_data.to_owned())
}

pub async fn authorize(payload: AuthPayload, _: i64) -> Result<AuthBody, AuthError> {
    if payload.address.is_empty() {
        return Err(AuthError::MissingCredentials);
    }
    let iat = Local::now();

    let exp = iat.timestamp() + APPCONFIG.auth.jwt.expiration;

    let claims = Claims {
        id: payload.id,
        address: payload.address,
        chain_id: payload.chain_id,
        chain_type: payload.chain_type,
        exp: exp,
    };
    // Create the authorization token
    let token = encode(&Header::default(), &claims, &KEYS.encoding)
        .map_err(|_| AuthError::WrongCredentials)?;

    // Send the authorized token
    Ok(AuthBody::new(
        token,
        claims.exp,
        APPCONFIG.auth.jwt.expiration,
    ))
}

#[derive(Debug)]
pub enum AuthError {
    WrongCredentials,
    MissingCredentials,
    TokenCreation,
    InvalidToken,
    ExpiredToken,
    CheckOutToken,
    NoneRole,
    DatabaseError,
    TokenParseError,
}
impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            AuthError::WrongCredentials => (StatusCode::UNAUTHORIZED, "Wrong credentials"),
            AuthError::MissingCredentials => (StatusCode::UNAUTHORIZED, "Missing credentials"),
            AuthError::TokenCreation => (StatusCode::INTERNAL_SERVER_ERROR, "Token creation error"),
            AuthError::InvalidToken => (StatusCode::UNAUTHORIZED, "Invalid token"),
            AuthError::ExpiredToken => (StatusCode::UNAUTHORIZED, "Token expired"),
            AuthError::CheckOutToken => {
                (StatusCode::UNAUTHORIZED, "The account has been logged out")
            }
            AuthError::NoneRole => (
                StatusCode::FORBIDDEN,
                "This account does not have permission",
            ),
            AuthError::DatabaseError => (StatusCode::INTERNAL_SERVER_ERROR, "Database error"),
            AuthError::TokenParseError => (StatusCode::UNAUTHORIZED, "Token parse error"),
        };
        ApiResponse::custom(status, error_message.to_owned())
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AuthBody {
    pub token: String,
    pub token_type: String,
    pub exp: i64,
    pub exp_in: i64,
}
impl AuthBody {
    fn new(access_token: String, exp: i64, exp_in: i64) -> Self {
        Self {
            token: access_token,
            token_type: "Bearer".to_string(),
            exp,
            exp_in,
        }
    }
}

/// Token management related functions
pub struct TokenManager;

impl TokenManager {
    /// Store token to Redis
    pub async fn store_token(
        token: &str,
        user_id: i64,
        address: &str,
        chain_id: u64,
        chain_type: &str,
        expires_in: i32,
    ) -> Result<(), AuthError> {
        let token_key = format!("token:{}", token);
        let token_data = serde_json::json!({
            "user_id": user_id,
            "address": address,
            "chain_id": chain_id,
            "chain_type": chain_type,
            "created_at": chrono::Utc::now().timestamp(),
            "expires_at": chrono::Utc::now().timestamp() + expires_in as i64
        });

        let cache = CacheManager::instance().await;
        match cache
            .set_value_ex(&token_key, &token_data, expires_in)
            .await
        {
            Ok(_) => Ok(()),
            Err(_) => Err(AuthError::TokenCreation),
        }
    }

    /// Verify if token exists in Redis
    pub async fn validate_token(token: &str) -> Result<bool, AuthError> {
        let token_key = format!("token:{}", token);
        let cache = CacheManager::instance().await;
        Ok(cache.contains_key(&token_key).await)
    }

    /// Revoke token (delete from Redis)
    pub async fn revoke_token(token: &str) -> Result<(), AuthError> {
        let token_key = format!("token:{}", token);
        let cache = CacheManager::instance().await;
        match cache.remove(&token_key).await {
            Ok(_) => Ok(()),
            Err(_) => Err(AuthError::DatabaseError),
        }
    }

    /// Get token info
    pub async fn get_token_info(token: &str) -> Result<serde_json::Value, AuthError> {
        let token_key = format!("token:{}", token);
        let cache = CacheManager::instance().await;
        match cache.get_value::<serde_json::Value>(&token_key).await {
            Ok(data) => Ok(data),
            Err(_) => Err(AuthError::InvalidToken),
        }
    }

    /// Revoke all tokens for user
    pub async fn revoke_user_tokens(_user_id: i64) -> Result<(), AuthError> {
        // This needs to be implemented based on actual situation, may need to maintain a user token list
        // Or scan all tokens to find tokens belonging to this user
        // For simplicity, return success for now
        Ok(())
    }
}
