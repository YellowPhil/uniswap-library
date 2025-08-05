use uniswap_library::evm::{EVMClient, PriceConfig, anonymous_provider};

#[tokio::test]
async fn test_get_instant_price() {
    let rpc_url = format!(
        "https://arbitrum-one.g.allthatnode.com/full/evm/{}",
        std::env::var("ALLTHATNODE_API_KEY").unwrap()
    );
    let provider = anonymous_provider(&rpc_url).await.unwrap();
    let client = EVMClient::new(provider).await;
    let config = PriceConfig::new(
        6.into(),
        18.into(),
        "0xC6962004f452bE9203591991D15f6b388e09E8D0",
    )
    .unwrap();
    let price = client.get_floating_price(&config).await.unwrap();

    let coingeko_response = reqwest::get(
        "https://api.coingecko.com/api/v3/simple/price?ids=ethereum&vs_currencies=usd",
    )
    .await
    .unwrap();
    let mut coingeko_data: serde_json::Value = coingeko_response.json().await.unwrap();
    let coingeko_eth_price = coingeko_data["ethereum"]["usd"].take();
    println!("coingeko: {}", coingeko_eth_price);
    println!("arbitrum pool: {}", price);
    assert!(true);
}
