use axum::{
    extract::Path,
    Json,
};
use std::sync::Arc;

use crate::{
    error::AppResult,
    models::{ApiResponse, WalletImportRequest, WalletInfo},
    services::wallet::WalletService,
};

#[allow(dead_code)]
pub struct WalletHandler {
    wallet_service: Arc<WalletService>,
}

impl WalletHandler {
    #[allow(dead_code)]
    pub fn new(wallet_service: Arc<WalletService>) -> Self {
        Self { wallet_service }
    }

    // 导入钱包
    #[allow(dead_code)]
    pub async fn import_wallet(
        &self,
        Json(request): Json<WalletImportRequest>,
    ) -> AppResult<Json<ApiResponse<WalletInfo>>> {
        if request.private_key.is_empty() {
            return Ok(Json(ApiResponse::error("私钥不能为空".to_string())));
        }

        let wallet_info = self.wallet_service.import_wallet(request).await?;

        Ok(Json(ApiResponse::success(wallet_info)))
    }

    // 获取钱包余额
    #[allow(dead_code)]
    pub async fn get_wallet_balance(
        &self,
        Path(public_key): Path<String>,
    ) -> AppResult<Json<ApiResponse<WalletInfo>>> {
        if public_key.is_empty() {
            return Ok(Json(ApiResponse::error("公钥不能为空".to_string())));
        }

        let wallet_info = self.wallet_service.get_wallet_info(&public_key).await?;

        Ok(Json(ApiResponse::success(wallet_info)))
    }
}

// 静态处理函数
pub async fn import_wallet_handler(
    Json(_request): Json<WalletImportRequest>,
) -> AppResult<Json<ApiResponse<WalletInfo>>> {
    let mock_wallet_info = WalletInfo {
        public_key: "模拟公钥".to_string(),
        balance: 1.5,
        token_balances: std::collections::HashMap::new(),
    };
    
    Ok(Json(ApiResponse::success(mock_wallet_info)))
}

pub async fn get_wallet_balance_handler(
    Path(public_key): Path<String>,
) -> AppResult<Json<ApiResponse<WalletInfo>>> {
    let mock_wallet_info = WalletInfo {
        public_key,
        balance: 1.5,
        token_balances: std::collections::HashMap::new(),
    };
    
    Ok(Json(ApiResponse::success(mock_wallet_info)))
}
