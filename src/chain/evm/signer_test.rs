use crate::chain::evm::SiweSignerClient;
use crate::chain::prelude::*;
use dotenv::dotenv;
use std::env;

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    pub async fn test_sign_message() {
        dotenv().ok();
        let private_key = env::var("PRIVATE_KEY").unwrap();
        let signer = SiweSignerClient::new(&private_key, "https://api.alloy.xyz", 1).unwrap();
        let message = "localhost:7001 wants you to sign in with your Ethereum account:\n0xaefE0fB3ac2fA79C238615b3d42d446E66854E9c\n\nSign in to authenticate your wallet\nURI: https://localhost:7001\nVersion: 1\nChain ID: 1\nNonce: 5zhXI6/I\nIssued At: 2025-10-17T09:39:18.183072+00:00\nExpiration Time: 2025-10-17T09:44:18.183072+00:00";
        let signature = match signer.sign_message(message).await {
            Ok(signature) => signature,
            Err(e) => panic!("Failed to sign message: {}", e),
        };
        println!("signature: {}", signature);
    }
}
