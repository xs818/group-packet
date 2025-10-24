use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum ChainType {
    #[serde(rename = "ethereum")]
    Ethereum,
    #[serde(rename = "polygon")]
    Polygon,
    #[serde(rename = "bsc")]
    Bsc,
    #[serde(rename = "arbitrum")]
    Arbitrum,
    #[serde(rename = "optimism")]
    Optimism,
    #[serde(rename = "solana")]
    Solana,
    #[serde(rename = "avalanche")]
    Avalanche,
    #[serde(rename = "fantom")]
    Fantom,
}

impl ChainType {
    pub fn is_evm_compatible(&self) -> bool {
        matches!(
            self,
            ChainType::Ethereum
                | ChainType::Polygon
                | ChainType::Bsc
                | ChainType::Arbitrum
                | ChainType::Optimism
                | ChainType::Avalanche
                | ChainType::Fantom
        )
    }

    pub fn as_u8(&self) -> u8 {
        match self {
            ChainType::Ethereum => 1,
            ChainType::Polygon => 2,
            ChainType::Bsc => 3,
            ChainType::Arbitrum => 4,
            ChainType::Optimism => 5,
            ChainType::Solana => 6,
            ChainType::Avalanche => 7,
            ChainType::Fantom => 8,
        }
    }

    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(ChainType::Ethereum),
            2 => Some(ChainType::Polygon),
            3 => Some(ChainType::Bsc),
            4 => Some(ChainType::Arbitrum),
            5 => Some(ChainType::Optimism),
            6 => Some(ChainType::Solana),
            7 => Some(ChainType::Avalanche),
            8 => Some(ChainType::Fantom),
            _ => None,
        }
    }

    /// Get all supported chain_ids for this chain type (including mainnet and testnet)
    pub fn get_expected_chain_ids(&self) -> Vec<u64> {
        match self {
            ChainType::Ethereum => vec![1, 5, 11155111], // Mainnet, Goerli, Sepolia
            ChainType::Polygon => vec![137, 80001],      // Mainnet, Mumbai
            ChainType::Bsc => vec![56, 97],              // Mainnet, Testnet
            ChainType::Arbitrum => vec![42161, 421613],  // One, Goerli
            ChainType::Optimism => vec![10, 420],        // Mainnet, Goerli
            ChainType::Avalanche => vec![43114, 43113],  // Mainnet, Fuji
            ChainType::Fantom => vec![250, 4002],        // Opera, Testnet
            ChainType::Solana => vec![101, 102, 103],    // Mainnet-beta, Testnet, Devnet
        }
    }

    /// Get default chain_id (mainnet)
    pub fn get_default_chain_id(&self) -> u64 {
        match self {
            ChainType::Ethereum => 1,
            ChainType::Polygon => 137,
            ChainType::Bsc => 56,
            ChainType::Arbitrum => 42161,
            ChainType::Optimism => 10,
            ChainType::Avalanche => 43114,
            ChainType::Fantom => 250,
            ChainType::Solana => 101,
        }
    }

    /// Convert to string
    pub fn to_string(&self) -> String {
        match self {
            ChainType::Ethereum => "ethereum".to_string(),
            ChainType::Polygon => "polygon".to_string(),
            ChainType::Bsc => "bsc".to_string(),
            ChainType::Arbitrum => "arbitrum".to_string(),
            ChainType::Optimism => "optimism".to_string(),
            ChainType::Solana => "solana".to_string(),
            ChainType::Avalanche => "avalanche".to_string(),
            ChainType::Fantom => "fantom".to_string(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetNonceRequest {
    pub wallet_address: String,
    pub chain_type: ChainType,
    pub chain_id: u64, // Chain ID, passed from frontend
}

impl GetNonceRequest {
    pub fn validate(&self) -> Result<(), String> {
        // Validate wallet address format
        if self.chain_type.is_evm_compatible() {
            self.validate_evm_address()
        } else {
            match self.chain_type {
                ChainType::Solana => self.validate_solana_address(),
                _ => Err("Unsupported chain type".to_string()),
            }
        }?;

        // Validate if chain_id matches chain_type
        self.validate_chain_id()
    }

    /// Validate if chain_id matches chain_type
    fn validate_chain_id(&self) -> Result<(), String> {
        let expected_chain_ids = self.chain_type.get_expected_chain_ids();

        if !expected_chain_ids.contains(&self.chain_id) {
            return Err(format!(
                "chain_id {} does not match chain_type {:?}, supported chain_ids: {:?}",
                self.chain_id, self.chain_type, expected_chain_ids
            ));
        }

        Ok(())
    }

    fn validate_evm_address(&self) -> Result<(), String> {
        if !self.wallet_address.starts_with("0x") {
            return Err("EVM wallet address must start with 0x".to_string());
        }

        if self.wallet_address.len() != 42 {
            return Err("EVM wallet address length must be 42 characters".to_string());
        }

        // Check if valid hexadecimal characters
        for c in self.wallet_address[2..].chars() {
            if !c.is_ascii_hexdigit() {
                return Err("EVM wallet address contains invalid characters".to_string());
            }
        }

        Ok(())
    }

    fn validate_solana_address(&self) -> Result<(), String> {
        // Solana address length is between 32-44 characters, only contains base58 characters
        if self.wallet_address.len() < 32 || self.wallet_address.len() > 44 {
            return Err(
                "Solana wallet address length must be between 32-44 characters".to_string(),
            );
        }

        // Check if valid base58 characters
        for c in self.wallet_address.chars() {
            if !is_base58_char(c) {
                return Err("Solana wallet address contains invalid characters, only base58 characters allowed".to_string());
            }
        }

        Ok(())
    }
}

fn is_base58_char(c: char) -> bool {
    matches!(c, '1'..='9' | 'A'..='H' | 'J'..='N' | 'P'..='Z' | 'a'..='k' | 'm'..='z')
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyLoginRequest {
    pub wallet_address: String,
    pub chain_type: ChainType,
    pub nonce: String,
    pub signature: String,
    pub message: Option<String>, // Optional custom message
}

impl VerifyLoginRequest {
    pub fn validate(&self) -> Result<(), String> {
        // Validate wallet address format
        if self.chain_type.is_evm_compatible() {
            self.validate_evm_address()
        } else {
            match self.chain_type {
                ChainType::Solana => self.validate_solana_address(),
                _ => Err("Unsupported chain type".to_string()),
            }
        }?;

        // Validate nonce format
        if self.nonce.is_empty() {
            return Err("Nonce cannot be empty".to_string());
        }

        // Validate signature format
        if self.signature.is_empty() {
            return Err("Signature cannot be empty".to_string());
        }

        // Validate EVM signature format
        if self.chain_type.is_evm_compatible() {
            if !self.signature.starts_with("0x") {
                return Err("EVM signature must start with 0x".to_string());
            }
            if self.signature.len() != 132 {
                return Err("EVM signature length must be 132 characters".to_string());
            }
            // Check if valid hexadecimal characters
            for c in self.signature[2..].chars() {
                if !c.is_ascii_hexdigit() {
                    return Err("EVM signature contains invalid characters".to_string());
                }
            }
        }

        // Validate Solana signature format
        if matches!(self.chain_type, ChainType::Solana) {
            if self.signature.len() < 80 || self.signature.len() > 100 {
                return Err("Solana signature length must be between 80-100 characters".to_string());
            }
            // Check if valid base58 characters
            for c in self.signature.chars() {
                if !is_base58_char(c) {
                    return Err("Solana signature contains invalid characters, only base58 characters allowed".to_string());
                }
            }
        }

        Ok(())
    }

    fn validate_evm_address(&self) -> Result<(), String> {
        if !self.wallet_address.starts_with("0x") {
            return Err("EVM wallet address must start with 0x".to_string());
        }

        if self.wallet_address.len() != 42 {
            return Err("EVM wallet address length must be 42 characters".to_string());
        }

        // Check if valid hexadecimal characters
        for c in self.wallet_address[2..].chars() {
            if !c.is_ascii_hexdigit() {
                return Err("EVM wallet address contains invalid characters".to_string());
            }
        }

        Ok(())
    }

    fn validate_solana_address(&self) -> Result<(), String> {
        // Solana address length is between 32-44 characters, only contains base58 characters
        if self.wallet_address.len() < 32 || self.wallet_address.len() > 44 {
            return Err(
                "Solana wallet address length must be between 32-44 characters".to_string(),
            );
        }

        // Check if valid base58 characters
        for c in self.wallet_address.chars() {
            if !is_base58_char(c) {
                return Err("Solana wallet address contains invalid characters, only base58 characters allowed".to_string());
            }
        }

        Ok(())
    }
}
