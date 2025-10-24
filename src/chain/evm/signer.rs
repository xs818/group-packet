use crate::chain::AuthError;
use crate::chain::prelude::*;
use alloy::{
    network::{EthereumWallet, TransactionBuilder},
    primitives::{
        Address, B256, Signature, U256, address,
        utils::{Unit, format_ether},
    },
    providers::{Provider, ProviderBuilder, WsConnect},
    rpc::types::{Filter, Log, TransactionRequest},
    signers::{Signature as AlloySig, Signer, local::PrivateKeySigner},
    sol,
    transports::http::reqwest::Url,
};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::result::Result;
use std::str::FromStr;

/// EVM chain signature verifier
pub struct EvmSignatureVerifier;

impl EvmSignatureVerifier {
    /// Verify EVM signature
    ///
    /// # Parameters
    /// - `wallet_address`: Wallet address
    /// - `message`: Message to verify (usually nonce)
    /// - `signature`: Signature
    ///
    /// # Returns
    /// Returns Ok(()) if signature is valid, otherwise returns error
    pub fn verify_signature(
        wallet_address: &str,
        message: &str,
        signature_hex: &str,
    ) -> Result<(), AuthError> {
        let address = Address::from_str(wallet_address).map_err(|e| AuthError::InvalidAddress)?;

        // Parse signature
        let signature = signature_hex
            .parse::<Signature>()
            .map_err(|_| AuthError::InvalidSignature)?;

        // Calculate message hash (EIP-191: "\x19Ethereum Signed Message:\n" + len + message)
        let message_bytes = message.as_bytes();
        let eth_message = format!("\x19Ethereum Signed Message:\n{}", message_bytes.len());
        let mut eth_message_bytes = eth_message.as_bytes().to_vec();
        eth_message_bytes.extend_from_slice(message_bytes);

        let message_hash = alloy::primitives::keccak256(&eth_message_bytes);

        // Recover signer address
        let recovered_address = signature
            .recover_address_from_prehash(&message_hash)
            .map_err(|_| AuthError::InvalidSignature)?;

        // Verify if address matches
        if recovered_address != address {
            return Err(AuthError::InvalidSignature);
        }

        Ok(())
    }
}

pub struct SiweSignerClient {
    signer: PrivateKeySigner,
    api_base_url: String,
    chain_id: u64,
}
impl SiweSignerClient {
    /// Create signer from private key
    pub fn new(private_key: &str, api_base_url: &str, chain_id: u64) -> Result<Self, AuthError> {
        let signer = private_key
            .parse::<PrivateKeySigner>()
            .map_err(|_| AuthError::InvalidSignature)?;

        Ok(Self {
            signer,
            api_base_url: api_base_url.to_string(),
            chain_id,
        })
    }

    pub async fn sign_message(&self, message: &str) -> Result<String, AuthError> {
        // Use Alloy's sign_message method
        // This automatically adds "\x19Ethereum Signed Message:\n" prefix
        let signature = match self.signer.sign_message(message.as_bytes()).await {
            Ok(signature) => signature,
            Err(e) => return Err(AuthError::InvalidSignature),
        };

        // Convert to hex string (with 0x prefix)
        Ok(signature.to_string())
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    address: String,
    chain_id: u64,
    exp: usize,
}

// SIWE message structure
#[derive(Debug, Clone)]
pub struct SiweMessage {
    pub domain: String,
    pub address: Address,
    pub statement: Option<String>,
    pub uri: String,
    pub version: String,
    pub chain_id: u64,
    pub nonce: String,
    pub issued_at: DateTime<Utc>,
    pub expiration_time: Option<DateTime<Utc>>,
    pub not_before: Option<DateTime<Utc>>,
    pub request_id: Option<String>,
    pub resources: Vec<String>,
}

impl SiweMessage {
    // Parse SIWE message from string
    pub fn from_str(message: &str) -> std::result::Result<Self, AuthError> {
        let lines: Vec<&str> = message.lines().collect();
        if lines.len() < 5 {
            return Err(AuthError::InvalidMessageFormat);
        }

        // Parse first line: "domain wants you to sign in with your Ethereum account:"
        let domain = lines[0]
            .split(" wants you to sign in")
            .next()
            .ok_or(AuthError::InvalidMessageFormat)?
            .to_string();

        // Parse second line: address
        let address = lines[1]
            .trim()
            .parse::<Address>()
            .map_err(|_| AuthError::InvalidAddress)?;

        // Parse optional statement (third line if not empty)
        let statement = if !lines[2].is_empty() {
            Some(lines[2].to_string())
        } else {
            None
        };

        let mut uri = String::new();
        let mut version = String::new();
        let mut chain_id = 0u64;
        let mut nonce = String::new();
        let mut issued_at = Utc::now();
        let mut expiration_time = None;
        let mut not_before = None;
        let mut request_id = None;
        let mut resources = Vec::new();
        let mut in_resources = false;

        // Parse remaining fields
        for line in lines.iter().skip(3) {
            if line.starts_with("URI: ") {
                uri = line.strip_prefix("URI: ").unwrap().to_string();
            } else if line.starts_with("Version: ") {
                version = line.strip_prefix("Version: ").unwrap().to_string();
            } else if line.starts_with("Chain ID: ") {
                chain_id = line
                    .strip_prefix("Chain ID: ")
                    .unwrap()
                    .parse()
                    .map_err(|_| AuthError::InvalidChainId)?;
            } else if line.starts_with("Nonce: ") {
                nonce = line.strip_prefix("Nonce: ").unwrap().to_string();
            } else if line.starts_with("Issued At: ") {
                let time_str = line.strip_prefix("Issued At: ").unwrap();
                issued_at = DateTime::parse_from_rfc3339(time_str)
                    .map_err(|_| AuthError::InvalidMessageFormat)?
                    .with_timezone(&Utc);
            } else if line.starts_with("Expiration Time: ") {
                let time_str = line.strip_prefix("Expiration Time: ").unwrap();
                expiration_time = Some(
                    DateTime::parse_from_rfc3339(time_str)
                        .map_err(|_| AuthError::InvalidMessageFormat)?
                        .with_timezone(&Utc),
                );
            } else if line.starts_with("Not Before: ") {
                let time_str = line.strip_prefix("Not Before: ").unwrap();
                not_before = Some(
                    DateTime::parse_from_rfc3339(time_str)
                        .map_err(|_| AuthError::InvalidMessageFormat)?
                        .with_timezone(&Utc),
                );
            } else if line.starts_with("Request ID: ") {
                request_id = Some(line.strip_prefix("Request ID: ").unwrap().to_string());
            } else if line.starts_with("Resources:") {
                in_resources = true;
            } else if in_resources && line.starts_with("- ") {
                resources.push(line.strip_prefix("- ").unwrap().to_string());
            }
        }

        Ok(Self {
            domain,
            address,
            statement,
            uri,
            version,
            chain_id,
            nonce,
            issued_at,
            expiration_time,
            not_before,
            request_id,
            resources,
        })
    }

    // Generate SIWE message string
    pub fn prepare_message(&self) -> String {
        let mut message = format!(
            "{} wants you to sign in with your Ethereum account:\n{}\n",
            self.domain, self.address
        );

        if let Some(ref statement) = self.statement {
            message.push_str(&format!("\n{}\n", statement));
        } else {
            message.push('\n');
        }

        message.push_str(&format!("URI: {}\n", self.uri));
        message.push_str(&format!("Version: {}\n", self.version));
        message.push_str(&format!("Chain ID: {}\n", self.chain_id));
        message.push_str(&format!("Nonce: {}\n", self.nonce));
        message.push_str(&format!("Issued At: {}", self.issued_at.to_rfc3339()));

        if let Some(exp) = self.expiration_time {
            message.push_str(&format!("\nExpiration Time: {}", exp.to_rfc3339()));
        }

        if let Some(nb) = self.not_before {
            message.push_str(&format!("\nNot Before: {}", nb.to_rfc3339()));
        }

        if let Some(ref req_id) = self.request_id {
            message.push_str(&format!("\nRequest ID: {}", req_id));
        }

        if !self.resources.is_empty() {
            message.push_str("\nResources:");
            for resource in &self.resources {
                message.push_str(&format!("\n- {}", resource));
            }
        }

        message
    }

    // Verify message timeliness
    pub fn validate_time(&self) -> std::result::Result<(), AuthError> {
        let now = Utc::now();

        // Check if expired
        if let Some(exp) = self.expiration_time {
            if now > exp {
                return Err(AuthError::MessageExpired);
            }
        }

        // Check if not yet effective
        if let Some(nb) = self.not_before {
            if now < nb {
                return Err(AuthError::MessageExpired);
            }
        }

        Ok(())
    }
}
