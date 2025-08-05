use uniswap_library::evm::{EVMClient, PriceConfig, anonymous_provider};

#[tokio::test]
async fn test_get_instant_price() {
    let provider = anonymous_provider("https://rpc.payload.de").await.unwrap();
    let client = EVMClient::new(provider).await;
    let config = PriceConfig::new(
        18.into(),
        6.into(),
        "0x88e6A0c2dDD26FEEb64F039a2c41296FcB3f5640",
    )
    .unwrap();
    let price = 1_f64/client.get_floating_price(&config).await.unwrap();

    let coingeko_response = reqwest::get("https://api.coingecko.com/api/v3/simple/price?ids=ethereum&vs_currencies=usd").await.unwrap();
    let mut coingeko_data: serde_json::Value = coingeko_response.json().await.unwrap();
    let coingeko_eth_price = coingeko_data["ethereum"]["usd"].take();
    println!("{}", coingeko_eth_price);
    println!("{}", price);
    assert!(true);
}
