use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// Token相关模型
#[derive(Debug, Serialize, Deserialize)]
pub struct TokenSearchRequest {
    pub query: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TokenSearchResult {
    pub address: String,
    pub name: String,
    pub symbol: String,
    pub logo_uri: Option<String>,
    pub market_cap: Option<f64>,
    pub volume_24h: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TokenInfo {
    pub address: String,
    pub name: String,
    pub symbol: String,
    pub logo_uri: Option<String>,
    pub price: f64,
    pub price_change_24h: Option<f64>,
    pub market_cap: Option<f64>,
    pub volume_24h: Option<f64>,
    pub last_updated: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TokenPrice {
    pub price: f64,
    pub price_change_24h: Option<f64>,
    pub last_updated: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TokenHistory {
    pub address: String,
    pub history: Vec<PricePoint>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PricePoint {
    pub timestamp: i64,
    pub price: f64,
}

// 监控相关模型
#[derive(Debug, Serialize, Deserialize)]
pub struct MonitorRequest {
    pub token_address: String,
    pub buy_price: Option<f64>,
    pub sell_price: Option<f64>,
    pub buy_amount: Option<f64>,
    pub sell_amount: Option<f64>,
    pub buy_times: Option<u32>,
    pub sell_times: Option<u32>,
    pub monitor_buy: bool,
    pub monitor_sell: bool,
    pub auto_trade: bool,
    pub check_interval: u32,
    pub signal_cooldown: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MonitorStatus {
    pub is_active: bool,
    pub token_address: String,
    pub buy_count: u32,
    pub sell_count: u32,
    pub last_check_time: Option<chrono::DateTime<chrono::Utc>>,
    pub last_check_price: Option<f64>,
    pub monitor_buy: bool,
    pub monitor_sell: bool,
    pub auto_trade: bool,
}

// 交易相关模型
#[derive(Debug, Serialize, Deserialize)]
pub struct BuyRequest {
    pub token_address: String,
    pub amount: f64, // SOL数量
    pub slippage_bps: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SellRequest {
    pub token_address: String,
    pub amount: f64, // 代币数量
    pub slippage_bps: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TradeResponse {
    pub signature: String,
    pub success: bool,
    pub message: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TipRequest {
    pub recipient_address: String,
    pub token: String, // "SOL" 或 "V2EX"
    pub amount: f64,
}

// 钱包相关模型
#[derive(Debug, Serialize, Deserialize)]
pub struct WalletImportRequest {
    pub private_key: String, // Base58编码的私钥
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WalletInfo {
    pub public_key: String,
    pub balance: f64,
    pub token_balances: HashMap<String, f64>,
}

// Phantom API响应模型
#[derive(Debug, Serialize, Deserialize)]
pub struct PhantomSearchResponse {
    pub results: Vec<PhantomSearchResult>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PhantomSearchResult {
    pub data: PhantomTokenData,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PhantomTokenData {
    pub data: PhantomToken,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PhantomToken {
    pub mint_address: String,
    pub name: String,
    pub symbol: String,
    pub logo_uri: Option<String>,
    pub market_cap: Option<f64>,
    pub volume_24h_usd: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PhantomPriceResponse {
    pub price: f64,
    pub price_change_24h: Option<f64>,
    pub last_updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PhantomHistoryResponse {
    pub history: Vec<PhantomHistoryPoint>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PhantomHistoryPoint {
    pub timestamp: i64,
    pub price: f64,
}

// Jupiter API响应模型
#[derive(Debug, Serialize, Deserialize)]
pub struct JupiterQuoteResponse {
    pub input_mint: String,
    pub output_mint: String,
    pub amount: String,
    pub other_amount_threshold: String,
    pub swap_mode: String,
    pub slippage_bps: u32,
    pub platform_fee: Option<JupiterPlatformFee>,
    pub price_impact_pct: f64,
    pub route_plan: Vec<JupiterRouteStep>,
    pub context_slot: u64,
    pub time_taken: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JupiterPlatformFee {
    pub fee_bps: u32,
    pub fee_accounts: HashMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JupiterRouteStep {
    pub swap_info: JupiterSwapInfo,
    pub percent: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JupiterSwapInfo {
    pub amm_key: String,
    pub label: String,
    pub input_mint: String,
    pub output_mint: String,
    pub in_amount: String,
    pub out_amount: String,
    pub fee_amount: String,
    pub fee_mint: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JupiterSwapRequest {
    pub quote_response: JupiterQuoteResponse,
    pub user_public_key: String,
    pub wrap_and_unwrap_sol: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JupiterSwapResponse {
    pub swap_transaction: String,
    pub last_valid_block_height: u64,
}

// 通用响应模型
#[derive(Debug, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub message: String,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            message: "操作成功".to_string(),
        }
    }

    #[allow(dead_code)]
    pub fn error(message: String) -> Self {
        Self {
            success: false,
            data: None,
            message,
        }
    }
}
