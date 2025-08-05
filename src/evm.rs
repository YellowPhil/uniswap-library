use std::{str::FromStr, sync::Arc};

use alloy::{
    primitives::{Address, U160},
    providers::{Provider, ProviderBuilder},
    signers::local::PrivateKeySigner,
    sol,
};
use eyre::{WrapErr};

use crate::{UniswapError};

sol! {
    #[sol(rpc)]
    interface IUniswapV3PoolState {
        /// @notice The 0th storage slot in the pool stores many values, and is exposed as a single method to save gas
        /// when accessed externally.
        /// @return sqrtPriceX96 The current price of the pool as a sqrt(token1/token0) Q64.96 value
        /// tick The current tick of the pool, i.e. according to the last tick transition that was run.
        /// This value may not always be equal to SqrtTickMath.getTickAtSqrtRatio(sqrtPriceX96) if the price is on a tick
        /// boundary.
        /// observationIndex The index of the last oracle observation that was written,
        /// observationCardinality The current maximum number of observations stored in the pool,
        /// observationCardinalityNext The next maximum number of observations, to be updated when the observation.
        /// feeProtocol The protocol fee for both tokens of the pool.
        /// Encoded as two 4 bit values, where the protocol fee of token1 is shifted 4 bits and the protocol fee of token0
        /// is the lower 4 bits. Used as the denominator of a fraction of the swap fee, e.g. 4 means 1/4th of the swap fee.
        /// unlocked Whether the pool is currently locked to reentrancy
        function slot0()
            external
            view
            returns (
                uint160 sqrtPriceX96,
                int24 tick,
                uint16 observationIndex,
                uint16 observationCardinality,
                uint16 observationCardinalityNext,
                uint8 feeProtocol,
                bool unlocked
            );

        function feeGrowthGlobal0X128() external view returns (uint256);
        function feeGrowthGlobal1X128() external view returns (uint256);
        function protocolFees() external view returns (uint128 token0, uint128 token1);
        function liquidity() external view returns (uint128);
        function factory() external view returns (address);
        function token0() external view returns (address);
        function token1() external view returns (address);
        function fee() external view returns (uint24);

    }

}

pub struct Decimals(u8);

pub struct EVMClient<P: Provider> {
    provider: P,
    cache: Arc<dashmap::DashMap<Address, U160>>,
}

pub struct PriceConfig {
    decimals0: Decimals,
    decimals1: Decimals,
    pool_address: Address,
}

impl Default for Decimals {
    fn default() -> Self {
        Self { 0: 18 }
    }
}
impl From<u8> for Decimals {
    fn from(value: u8) -> Self {
        Self {
            0: value
        }
    }
}

impl PriceConfig {
    pub fn new(
        decimals0: Decimals,
        decimals1: Decimals,
        pool_address: &str,
    ) -> Result<Self, UniswapError> {
        let pool_address = Address::from_str(&pool_address).map_err(|_| {
            UniswapError::InvalidAddress("Failed to parse provided address".to_string())
        })?;
        Ok(Self {
            decimals0,
            decimals1,
            pool_address,
        })
    }
}

impl<P: Provider> EVMClient<P> {
    pub async fn new(provider: P) -> Self {
        Self {
            provider,
            cache: Arc::new(dashmap::DashMap::new()),
        }
    }

    // returns the price in the Q64.96 format
    pub async fn get_instant_price(&self, config: &PriceConfig) -> Result<U160, UniswapError> {
        let price = self.cache.get(&config.pool_address);
        if let Some(price) = price {
            return Ok(*price);
        }
        let price = get_token_price(&self.provider, config.pool_address)
            .await
            .map_err(|e| UniswapError::ProviderFail(format!("Failed to get token price: {}", e)))?;

        self.cache.insert(config.pool_address, price);
        // println!("Price: {}", price);
        Ok(price)
    }
    pub async fn get_floating_price(&self, config: &PriceConfig) -> Result<f64, UniswapError> {
        let price = self.get_instant_price(config).await?;
        let integer_part: U160 = price >> 96;
        let fractional_part: U160 = price >> 32;

        let integer_part = integer_part.into_limbs()[0] as f64;
        let fraction_part = fractional_part.into_limbs()[0] as f64 / 2_f64.powi(64) + fractional_part.into_limbs()[1] as f64 / 2_f64.powi(128);

        let price = integer_part + fraction_part;
        let price = price.powi(2);

        let decimal_factor = config.decimals1.0 as i32 - config.decimals0.0 as i32;
        let price = price * 10_f64.powi(decimal_factor);

        // println!("Price: {}", price);
        Ok(price)
    }
}

pub async fn anonymous_provider(rpc_url: &str) -> Result<impl Provider, UniswapError> {
    Ok(ProviderBuilder::new().connect(rpc_url).await.map_err(|_| {
        UniswapError::ProviderFail("Failed to connect to provided RPC URL".to_string())
    })?)
}

pub async fn private_key_provider(
    rpc_url: &str,
    private_key: &str,
) -> Result<impl Provider, UniswapError> {
    Ok(ProviderBuilder::new()
        .wallet(PrivateKeySigner::from_str(private_key).map_err(|_| {
            UniswapError::ProviderFail(
                "Failed to create signer from provided private key".to_string(),
            )
        })?)
        .connect(rpc_url)
        .await
        .map_err(|_| {
            UniswapError::ProviderFail("Could not connect to provided RPC URL".to_string())
        })?)
}

async fn get_token_price(provider: &impl Provider, pool_address: Address) -> eyre::Result<U160> {
    let pool = IUniswapV3PoolState::new(pool_address, provider);
    let slot0 = pool
        .slot0()
        .call()
        .await
        .wrap_err("Failed to get slot0 from pool")?;
    Ok(U160::from(slot0.sqrtPriceX96))
}
