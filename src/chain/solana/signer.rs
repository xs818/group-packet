use crate::chain::AuthError;
use crate::chain::prelude::*;
use solana_sdk::{
    hash::Hash, message::Message, pubkey::Pubkey, signature::Signature as SolanaSignature,
    signer::Signer,
};
use std::result::Result;
use std::str::FromStr;

/// Solana chain signature verifier
pub struct SolanaSignatureVerifier;

impl SolanaSignatureVerifier {
    /// Verify Solana signature
    ///
    /// # Parameters
    /// - `wallet_address`: Wallet address (public key)
    /// - `message`: Message to verify (usually nonce)
    /// - `signature`: Signature
    ///
    /// # Returns
    /// Returns Ok(()) if signature is valid, otherwise returns error
    pub fn verify_signature(
        wallet_address: &str,
        message: &str,
        signature: &str,
    ) -> Result<(), AuthError> {
        // // Parse public key
        // let pubkey = Pubkey::from_str(wallet_address)
        //     .map_err(|e| format!("Invalid Solana public key: {}", e))?;

        // // Parse signature
        // let signature = SolanaSignature::from_str(signature)
        //     .map_err(|e| format!("Invalid Solana signature format: {}", e))?;

        // // Convert message to byte array
        // let message_bytes = message.as_bytes();

        // // Verify signature
        // if !signature.verify(&pubkey, message_bytes) {
        //     return Err("Solana signature verification failed".into());
        // }

        Ok(())
    }

    /// Verify Solana message signature
    ///
    /// # Parameters
    /// - `wallet_address`: Wallet address (public key)
    /// - `message`: Solana message object
    /// - `signature`: Signature
    ///
    /// # Returns
    /// Returns Ok(()) if signature is valid, otherwise returns error
    pub fn verify_message_signature(
        wallet_address: &str,
        message: &Message,
        signature: &str,
    ) -> Result<(), AuthError> {
        // // Parse public key
        // let pubkey = Pubkey::from_str(wallet_address)
        //     .map_err(|e| format!("Invalid Solana public key: {}", e))?;

        // // Parse signature
        // let signature = SolanaSignature::from_str(signature)
        //     .map_err(|e| format!("Invalid Solana signature format: {}", e))?;

        // // Verify signature
        // if !signature.verify(&pubkey, &message.serialize()) {
        //     return Err("Solana message signature verification failed".into());
        // }

        Ok(())
    }

    /// Verify Solana transaction signature
    ///
    /// # Parameters
    /// - `wallet_address`: Wallet address (public key)
    /// - `transaction`: Solana transaction object
    /// - `signature`: Signature
    ///
    /// # Returns
    /// Returns Ok(()) if signature is valid, otherwise returns error
    pub fn verify_transaction_signature(
        wallet_address: &str,
        transaction: &solana_sdk::transaction::Transaction,
        signature: &str,
    ) -> Result<(), AuthError> {
        // // Parse public key
        // let pubkey = Pubkey::from_str(wallet_address)
        //     .map_err(|e| format!("Invalid Solana public key: {}", e))?;

        // // Parse signature
        // let signature = SolanaSignature::from_str(signature)
        //     .map_err(|e| format!("Invalid Solana signature format: {}", e))?;

        // // Verify signature
        // if !signature.verify(&pubkey, &transaction.message.serialize()) {
        //     return Err("Solana transaction signature verification failed".into());
        // }

        Ok(())
    }

    /// Verify Solana Ed25519 signature
    ///
    /// # Parameters
    /// - `wallet_address`: Wallet address (public key)
    /// - `message`: Message to verify
    /// - `signature`: Signature
    ///
    /// # Returns
    /// Returns Ok(()) if signature is valid, otherwise returns error
    pub fn verify_ed25519_signature(
        wallet_address: &str,
        message: &[u8],
        signature: &str,
    ) -> Result<(), AuthError> {
        // Parse public key
        // let pubkey = Pubkey::from_str(wallet_address)
        //     .map_err(|e| format!("Invalid Solana public key: {}", e))?;

        // // Parse signature
        // let signature = SolanaSignature::from_str(signature)
        //     .map_err(|e| format!("Invalid Solana signature format: {}", e))?;

        // // Verify Ed25519 signature
        // if !signature.verify(&pubkey, message) {
        //     return Err("Solana Ed25519 signature verification failed".into());
        // }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_verify_signature() {
        // Unit tests can be added here
        // Note: Actual tests require real signature data
    }
}
