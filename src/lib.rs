use alloy::primitives::Address;
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub mod evm;


pub const DEFAULT_ETHEREUM_MAINNET_RPC_URL: &str = "https://rpc.payload.de";


#[derive(Debug, Deserialize, Serialize)]
pub struct Token {
    memo: String,
    name: String,
    address: String,
}

#[derive(Debug, Error)]
pub enum UniswapError {
    #[error("Provider failure: {0}")]
    ProviderFail(String),
    #[error("Invalid address: {0}")]
    InvalidAddress(String),
}

pub trait UniswapClient {
    // async fn price(token: &Token) -> Result<f64, UniswapError> {
    // }
}