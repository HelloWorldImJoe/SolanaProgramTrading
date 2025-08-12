use crate::{
    config::Config,
    error::AppError,
    models::{
        PhantomHistoryResponse, PhantomPriceResponse, PhantomSearchResponse,
        TokenSearchResult,
    },
};
use reqwest::Client;
use std::sync::Arc;

#[allow(dead_code)]
pub struct PhantomService {
    client: Client,
    config: Arc<Config>,
}

impl PhantomService {
    #[allow(dead_code)]
    pub fn new(config: Arc<Config>) -> Self {
        Self {
            client: Client::new(),
            config,
        }
    }

    // 搜索代币
    #[allow(dead_code)]
    pub async fn search_token(&self, query: &str) -> Result<Vec<TokenSearchResult>, AppError> {
        let url = format!(
            "{}/search/v1?query={}&chainIds=solana:101&platform=extension&pageSize=10&searchTypes=fungible&searchContext=explore",
            self.config.phantom.api_url,
            urlencoding::encode(query)
        );

        let response = self
            .client
            .get(&url)
            .header("Accept", "application/json")
            .header(
                "User-Agent",
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
            )
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(AppError::PhantomApiError(format!(
                "搜索API失败: {}",
                response.status()
            )));
        }

        let search_data: PhantomSearchResponse = response.json().await?;

        let results = search_data
            .results
            .into_iter()
            .map(|result| {
                let token = result.data.data;
                TokenSearchResult {
                    address: token.mint_address,
                    name: token.name,
                    symbol: token.symbol,
                    logo_uri: token.logo_uri,
                    market_cap: token.market_cap,
                    volume_24h: token.volume_24h_usd,
                }
            })
            .collect();

        Ok(results)
    }

    // 获取代币价格
    #[allow(dead_code)]
    pub async fn get_token_price(&self, token_address: &str) -> Result<PhantomPriceResponse, AppError> {
        let url = format!(
            "{}/price/v1/solana:101/address/{}",
            self.config.phantom.api_url, token_address
        );

        let response = self
            .client
            .get(&url)
            .header("Accept", "application/json")
            .header(
                "User-Agent",
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
            )
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(AppError::PhantomApiError(format!(
                "价格API失败: {}",
                response.status()
            )));
        }

        let price_data: PhantomPriceResponse = response.json().await?;
        Ok(price_data)
    }

    // 获取代币历史价格
    #[allow(dead_code)]
    pub async fn get_token_history(
        &self,
        token_address: &str,
        time_type: &str,
    ) -> Result<PhantomHistoryResponse, AppError> {
        let url = format!(
            "{}/price-history/v1?token=solana:101/address:{}&type={}",
            self.config.phantom.api_url, token_address, time_type
        );

        let response = self
            .client
            .get(&url)
            .header("Accept", "application/json")
            .header(
                "User-Agent",
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
            )
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(AppError::PhantomApiError(format!(
                "历史价格API失败: {}",
                response.status()
            )));
        }

        let history_data: PhantomHistoryResponse = response.json().await?;
        Ok(history_data)
    }
}
