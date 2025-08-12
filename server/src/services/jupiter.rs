use crate::{
    config::Config,
    error::AppError,
    models::{JupiterQuoteResponse, JupiterSwapRequest, JupiterSwapResponse},
};
use reqwest::Client;
use std::sync::Arc;

#[allow(dead_code)]
pub struct JupiterService {
    client: Client,
    config: Arc<Config>,
}

impl JupiterService {
    #[allow(dead_code)]
    pub fn new(config: Arc<Config>) -> Self {
        Self {
            client: Client::new(),
            config,
        }
    }

    // 获取交易报价
    #[allow(dead_code)]
    pub async fn get_quote(
        &self,
        input_mint: &str,
        output_mint: &str,
        amount: u64,
        slippage_bps: u32,
    ) -> Result<JupiterQuoteResponse, AppError> {
        let url = format!(
            "{}?inputMint={}&outputMint={}&amount={}&slippageBps={}",
            self.config.jupiter.quote_api, input_mint, output_mint, amount, slippage_bps
        );

        let response = self
            .client
            .get(&url)
            .header("Accept", "application/json")
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(AppError::JupiterApiError(format!(
                "获取报价失败: {}",
                response.status()
            )));
        }

        let quote: JupiterQuoteResponse = response.json().await?;
        Ok(quote)
    }

    // 创建交易
    #[allow(dead_code)]
    pub async fn create_swap(
        &self,
        swap_request: JupiterSwapRequest,
    ) -> Result<JupiterSwapResponse, AppError> {
        let response = self
            .client
            .post(&self.config.jupiter.swap_api)
            .header("Content-Type", "application/json")
            .json(&swap_request)
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(AppError::JupiterApiError(format!(
                "创建交易失败: {}",
                response.status()
            )));
        }

        let swap_data: JupiterSwapResponse = response.json().await?;
        Ok(swap_data)
    }

    // 获取SOL到代币的报价
    #[allow(dead_code)]
    pub async fn get_sol_to_token_quote(
        &self,
        token_mint: &str,
        sol_amount: f64,
        slippage_bps: u32,
    ) -> Result<JupiterQuoteResponse, AppError> {
        let lamports = (sol_amount * 1_000_000_000.0) as u64; // SOL to lamports
        self.get_quote(
            "So11111111111111111111111111111111111111112", // SOL mint
            token_mint,
            lamports,
            slippage_bps,
        )
        .await
    }

    // 获取代币到SOL的报价
    #[allow(dead_code)]
    pub async fn get_token_to_sol_quote(
        &self,
        token_mint: &str,
        token_amount: f64,
        slippage_bps: u32,
    ) -> Result<JupiterQuoteResponse, AppError> {
        let token_units = (token_amount * 1_000_000.0) as u64; // 假设6位小数
        self.get_quote(
            token_mint,
            "So11111111111111111111111111111111111111112", // SOL mint
            token_units,
            slippage_bps,
        )
        .await
    }
}
