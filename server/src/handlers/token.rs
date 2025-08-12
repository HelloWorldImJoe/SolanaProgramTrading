use axum::{
    extract::Query,
    Json,
};
use serde::Deserialize;
use std::sync::Arc;

use crate::{
    error::AppResult,
    models::{
        ApiResponse, TokenInfo, TokenPrice, TokenSearchRequest, TokenSearchResult, TokenHistory,
    },
    services::phantom::PhantomService,
    utils,
};

#[allow(dead_code)]
pub struct TokenHandler {
    phantom_service: Arc<PhantomService>,
}

impl TokenHandler {
    #[allow(dead_code)]
    pub fn new(phantom_service: Arc<PhantomService>) -> Self {
        Self { phantom_service }
    }

    // 搜索代币
    #[allow(dead_code)]
    pub async fn search_token(
        &self,
        Json(request): Json<TokenSearchRequest>,
    ) -> AppResult<Json<ApiResponse<Vec<TokenSearchResult>>>> {
        if request.query.is_empty() {
            return Ok(Json(ApiResponse::error("搜索查询不能为空".to_string())));
        }

        let results = self.phantom_service.search_token(&request.query).await?;

        if results.is_empty() {
            return Ok(Json(ApiResponse::error("未找到匹配的代币".to_string())));
        }

        Ok(Json(ApiResponse::success(results)))
    }

    // 获取代币信息
    #[allow(dead_code)]
    pub async fn get_token_info(
        &self,
        Query(params): Query<TokenInfoParams>,
    ) -> AppResult<Json<ApiResponse<TokenInfo>>> {
        let token_address = params.address;

        if !utils::is_valid_solana_address(&token_address) {
            return Ok(Json(ApiResponse::error("无效的代币地址".to_string())));
        }

        // 获取价格信息
        let price_data = self.phantom_service.get_token_price(&token_address).await?;

        // 搜索代币基本信息
        let search_results = self.phantom_service.search_token(&token_address).await?;
        let token_info = search_results
            .into_iter()
            .find(|t| t.address == token_address)
            .ok_or_else(|| crate::error::AppError::NotFound("代币信息未找到".to_string()))?;

        let token_info = TokenInfo {
            address: token_address,
            name: token_info.name,
            symbol: token_info.symbol,
            logo_uri: token_info.logo_uri,
            price: price_data.price,
            price_change_24h: price_data.price_change_24h,
            market_cap: token_info.market_cap,
            volume_24h: token_info.volume_24h,
            last_updated: price_data.last_updated_at,
        };

        Ok(Json(ApiResponse::success(token_info)))
    }

    // 获取代币价格
    #[allow(dead_code)]
    pub async fn get_token_price(
        &self,
        Query(params): Query<TokenInfoParams>,
    ) -> AppResult<Json<ApiResponse<TokenPrice>>> {
        let token_address = params.address;

        if !utils::is_valid_solana_address(&token_address) {
            return Ok(Json(ApiResponse::error("无效的代币地址".to_string())));
        }

        let price_data = self.phantom_service.get_token_price(&token_address).await?;

        let token_price = TokenPrice {
            price: price_data.price,
            price_change_24h: price_data.price_change_24h,
            last_updated: price_data.last_updated_at,
        };

        Ok(Json(ApiResponse::success(token_price)))
    }

    // 获取代币历史价格
    #[allow(dead_code)]
    pub async fn get_token_history(
        &self,
        Query(params): Query<TokenHistoryParams>,
    ) -> AppResult<Json<ApiResponse<TokenHistory>>> {
        let token_address = params.address;
        let time_type = params.time_type.unwrap_or_else(|| "1H".to_string());

        if !utils::is_valid_solana_address(&token_address) {
            return Ok(Json(ApiResponse::error("无效的代币地址".to_string())));
        }

        let history_data = self.phantom_service.get_token_history(&token_address, &time_type).await?;

        let history = TokenHistory {
            address: token_address,
            history: history_data
                .history
                .into_iter()
                .map(|point| crate::models::PricePoint {
                    timestamp: point.timestamp,
                    price: point.price,
                })
                .collect(),
        };

        Ok(Json(ApiResponse::success(history)))
    }
}

// 静态处理函数
pub async fn search_token_handler(
    Json(_request): Json<TokenSearchRequest>,
) -> AppResult<Json<ApiResponse<Vec<TokenSearchResult>>>> {
    // 临时返回模拟数据
    let mock_results = vec![
        TokenSearchResult {
            address: "9raUVuzeWUk53co63M4WXLWPWE4Xc6Lpn7RS9dnkpump".to_string(),
            name: "V2EX Token".to_string(),
            symbol: "V2EX".to_string(),
            logo_uri: None,
            market_cap: Some(1000000.0),
            volume_24h: Some(50000.0),
        }
    ];
    
    Ok(Json(ApiResponse::success(mock_results)))
}

pub async fn get_token_info_handler(
    Query(params): Query<TokenInfoParams>,
) -> AppResult<Json<ApiResponse<TokenInfo>>> {
    let mock_info = TokenInfo {
        address: params.address,
        name: "V2EX Token".to_string(),
        symbol: "V2EX".to_string(),
        logo_uri: None,
        price: 0.001,
        price_change_24h: Some(5.2),
        market_cap: Some(1000000.0),
        volume_24h: Some(50000.0),
        last_updated: chrono::Utc::now(),
    };
    
    Ok(Json(ApiResponse::success(mock_info)))
}

pub async fn get_token_price_handler(
    Query(_params): Query<TokenInfoParams>,
) -> AppResult<Json<ApiResponse<TokenPrice>>> {
    let mock_price = TokenPrice {
        price: 0.001,
        price_change_24h: Some(5.2),
        last_updated: chrono::Utc::now(),
    };
    
    Ok(Json(ApiResponse::success(mock_price)))
}

pub async fn get_token_history_handler(
    Query(params): Query<TokenHistoryParams>,
) -> AppResult<Json<ApiResponse<TokenHistory>>> {
    let mock_history = TokenHistory {
        address: params.address,
        history: vec![
            crate::models::PricePoint {
                timestamp: chrono::Utc::now().timestamp(),
                price: 0.001,
            }
        ],
    };
    
    Ok(Json(ApiResponse::success(mock_history)))
}

#[derive(Debug, Deserialize)]
pub struct TokenInfoParams {
    pub address: String,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct TokenHistoryParams {
    pub address: String,
    pub time_type: Option<String>,
}
