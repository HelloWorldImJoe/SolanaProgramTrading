use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;

#[derive(Error, Debug)]
#[allow(dead_code)]
pub enum AppError {
    #[error("内部服务器错误: {0}")]
    Internal(String),
    
    #[error("无效请求: {0}")]
    BadRequest(String),
    
    #[error("未找到: {0}")]
    NotFound(String),
    
    #[error("Solana错误: {0}")]
    SolanaError(String),
    
    #[error("Phantom API错误: {0}")]
    PhantomApiError(String),
    
    #[error("Jupiter API错误: {0}")]
    JupiterApiError(String),
    
    #[error("钱包错误: {0}")]
    WalletError(String),
    
    #[error("交易错误: {0}")]
    TradeError(String),
    
    #[error("监控错误: {0}")]
    MonitorError(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            AppError::Internal(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
            AppError::SolanaError(msg) => (StatusCode::BAD_REQUEST, msg),
            AppError::PhantomApiError(msg) => (StatusCode::BAD_GATEWAY, msg),
            AppError::JupiterApiError(msg) => (StatusCode::BAD_GATEWAY, msg),
            AppError::WalletError(msg) => (StatusCode::BAD_REQUEST, msg),
            AppError::TradeError(msg) => (StatusCode::BAD_REQUEST, msg),
            AppError::MonitorError(msg) => (StatusCode::BAD_REQUEST, msg),
        };

        let body = Json(json!({
            "error": error_message,
            "status": status.as_u16()
        }));

        (status, body).into_response()
    }
}

impl From<anyhow::Error> for AppError {
    fn from(err: anyhow::Error) -> Self {
        AppError::Internal(err.to_string())
    }
}

impl From<reqwest::Error> for AppError {
    fn from(err: reqwest::Error) -> Self {
        AppError::Internal(format!("HTTP请求错误: {}", err))
    }
}

impl From<serde_json::Error> for AppError {
    fn from(err: serde_json::Error) -> Self {
        AppError::BadRequest(format!("JSON解析错误: {}", err))
    }
}

impl From<solana_client::client_error::ClientError> for AppError {
    fn from(err: solana_client::client_error::ClientError) -> Self {
        AppError::SolanaError(err.to_string())
    }
}

impl From<solana_sdk::signature::SignerError> for AppError {
    fn from(err: solana_sdk::signature::SignerError) -> Self {
        AppError::WalletError(err.to_string())
    }
}

impl From<std::str::Utf8Error> for AppError {
    fn from(err: std::str::Utf8Error) -> Self {
        AppError::BadRequest(format!("UTF-8错误: {}", err))
    }
}

impl From<solana_sdk::pubkey::ParsePubkeyError> for AppError {
    fn from(err: solana_sdk::pubkey::ParsePubkeyError) -> Self {
        AppError::BadRequest(format!("公钥解析错误: {}", err))
    }
}

impl From<Box<dyn std::error::Error>> for AppError {
    fn from(err: Box<dyn std::error::Error>) -> Self {
        AppError::Internal(err.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;
