use axum::{
    routing::{get, post},
    Router,
};
use std::net::SocketAddr;

use tower_http::cors::{Any, CorsLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod config;
mod error;
mod handlers;
mod models;
mod services;
mod utils;

use config::Config;

#[tokio::main]
async fn main() {
    // 初始化日志
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    // 加载配置
    let config = Config::load().expect("Failed to load configuration");

    // 创建CORS中间件
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // 创建路由
    let app = Router::new()
        .route("/health", get(health_check))
        .route("/api/token/search", post(handlers::token::search_token_handler))
        .route("/api/token/info", get(handlers::token::get_token_info_handler))
        .route("/api/token/price", get(handlers::token::get_token_price_handler))
        .route("/api/token/history", get(handlers::token::get_token_history_handler))
        .route("/api/monitor/start", post(handlers::monitor::start_monitoring_handler))
        .route("/api/monitor/stop/{session_id}", post(handlers::monitor::stop_monitoring_handler))
        .route("/api/monitor/status/{session_id}", get(handlers::monitor::get_monitor_status_handler))
        .route("/api/trade/buy", post(handlers::trade::execute_buy_handler))
        .route("/api/trade/sell", post(handlers::trade::execute_sell_handler))
        .route("/api/trade/tip", post(handlers::trade::send_tip_handler))
        .route("/api/wallet/import", post(handlers::wallet::import_wallet_handler))
        .route("/api/wallet/balance/{public_key}", get(handlers::wallet::get_wallet_balance_handler))
        .layer(cors);

    // 绑定地址
    let addr = SocketAddr::from(([127, 0, 0, 1], config.server.port));
    tracing::info!("🚀 Solana Trading Server starting on {}", addr);

    // 启动服务器
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn health_check() -> &'static str {
    "OK"
}
