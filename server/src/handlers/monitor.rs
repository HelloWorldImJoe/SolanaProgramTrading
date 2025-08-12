use axum::{
    extract::Path,
    Json,
};
use std::sync::Arc;

use crate::{
    error::AppResult,
    models::{ApiResponse, MonitorRequest, MonitorStatus},
    services::monitor::MonitorService,
};

#[allow(dead_code)]
pub struct MonitorHandler {
    monitor_service: Arc<MonitorService>,
}

impl MonitorHandler {
    #[allow(dead_code)]
    pub fn new(monitor_service: Arc<MonitorService>) -> Self {
        Self { monitor_service }
    }

    // 启动监控
    #[allow(dead_code)]
    pub async fn start_monitoring(
        &self,
        Json(request): Json<MonitorRequest>,
    ) -> AppResult<Json<ApiResponse<String>>> {
        let session_id = self.monitor_service.start_monitoring(request).await?;

        Ok(Json(ApiResponse::success(session_id)))
    }

    // 停止监控
    #[allow(dead_code)]
    pub async fn stop_monitoring(
        &self,
        Path(session_id): Path<String>,
    ) -> AppResult<Json<ApiResponse<()>>> {
        self.monitor_service.stop_monitoring(&session_id).await?;

        Ok(Json(ApiResponse::success(())))
    }

    // 获取监控状态
    #[allow(dead_code)]
    pub async fn get_monitor_status(
        &self,
        Path(session_id): Path<String>,
    ) -> AppResult<Json<ApiResponse<MonitorStatus>>> {
        let status = self.monitor_service.get_monitor_status(&session_id).await?;

        Ok(Json(ApiResponse::success(status)))
    }
}

// 静态处理函数
pub async fn start_monitoring_handler(
    Json(_request): Json<MonitorRequest>,
) -> AppResult<Json<ApiResponse<String>>> {
    let session_id = uuid::Uuid::new_v4().to_string();
    Ok(Json(ApiResponse::success(session_id)))
}

pub async fn stop_monitoring_handler(
    Path(_session_id): Path<String>,
) -> AppResult<Json<ApiResponse<()>>> {
    Ok(Json(ApiResponse::success(())))
}

pub async fn get_monitor_status_handler(
    Path(_session_id): Path<String>,
) -> AppResult<Json<ApiResponse<MonitorStatus>>> {
    let mock_status = MonitorStatus {
        is_active: true,
        token_address: "9raUVuzeWUk53co63M4WXLWPWE4Xc6Lpn7RS9dnkpump".to_string(),
        buy_count: 0,
        sell_count: 0,
        last_check_time: Some(chrono::Utc::now()),
        last_check_price: Some(0.001),
        monitor_buy: true,
        monitor_sell: true,
        auto_trade: false,
    };
    
    Ok(Json(ApiResponse::success(mock_status)))
}
