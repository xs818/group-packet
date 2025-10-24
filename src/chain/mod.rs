pub mod evm;
pub mod prelude;
pub mod solana;

use crate::dto::request::{ChainType, VerifyLoginRequest};
use std::result::Result;

// ============ Error Handling ============
#[derive(thiserror::Error, Debug)]
pub enum AuthError {
    #[error("Invalid address format")]
    InvalidAddress,
    #[error("Invalid signature")]
    InvalidSignature,
    #[error("Nonce not found or expired")]
    InvalidNonce,
    #[error("Message expired")]
    MessageExpired,
    #[error("Invalid chain ID")]
    InvalidChainId,
    #[error("Domain mismatch")]
    DomainMismatch,
    #[error("Message format invalid")]
    InvalidMessageFormat,
    #[error("Redis error: {0}")]
    Redis(String),
    #[error("Internal error: {0}")]
    Internal(String),
}

/// Chain signature verifier trait
pub trait ChainSignatureVerifier {
    fn verify_signature(
        wallet_address: &str,
        message: &str,
        signature: &str,
    ) -> Result<(), AuthError>;
}

/// Verify signature based on chain type
pub fn verify_chain_signature(request: &VerifyLoginRequest) -> Result<(), AuthError> {
    match request.chain_type {
        ChainType::Ethereum
        | ChainType::Polygon
        | ChainType::Bsc
        | ChainType::Arbitrum
        | ChainType::Optimism
        | ChainType::Avalanche
        | ChainType::Fantom => {
            // EVM compatible chains use EIP-191 signature verification
            evm::EvmSignatureVerifier::verify_signature(
                &request.wallet_address,
                &request.message.as_ref().unwrap_or(&request.nonce),
                &request.signature,
            )
        }
        ChainType::Solana => {
            // Solana chain uses Ed25519 signature verification
            solana::SolanaSignatureVerifier::verify_signature(
                &request.wallet_address,
                &request.message.as_ref().unwrap_or(&request.nonce),
                &request.signature,
            )
        }
    }
}
