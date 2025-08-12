use crate::{
    error::AppError,
    models::{MonitorRequest, MonitorStatus},
    services::phantom::PhantomService,
};
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct MonitorSession {
    pub id: String,
    pub token_address: String,
    pub buy_price: Option<f64>,
    pub sell_price: Option<f64>,
    pub buy_amount: Option<f64>,
    pub sell_amount: Option<f64>,
    pub buy_times: u32,
    pub sell_times: u32,
    pub monitor_buy: bool,
    pub monitor_sell: bool,
    pub auto_trade: bool,
    pub check_interval: u32,
    pub signal_cooldown: u32,
    pub buy_count: u32,
    pub sell_count: u32,
    pub last_check_time: Option<chrono::DateTime<chrono::Utc>>,
    pub last_check_price: Option<f64>,
    pub is_active: bool,
}

#[allow(dead_code)]
pub struct MonitorService {
    sessions: Arc<RwLock<std::collections::HashMap<String, MonitorSession>>>,
    phantom_service: Arc<PhantomService>,
}

impl MonitorService {
    #[allow(dead_code)]
    pub fn new(phantom_service: Arc<PhantomService>) -> Self {
        Self {
            sessions: Arc::new(RwLock::new(std::collections::HashMap::new())),
            phantom_service,
        }
    }

    // 启动监控
    #[allow(dead_code)]
    pub async fn start_monitoring(&self, request: MonitorRequest) -> Result<String, AppError> {
        // 验证请求参数
        self.validate_monitor_request(&request)?;

        let session_id = Uuid::new_v4().to_string();
        let session = MonitorSession {
            id: session_id.clone(),
            token_address: request.token_address,
            buy_price: request.buy_price,
            sell_price: request.sell_price,
            buy_amount: request.buy_amount,
            sell_amount: request.sell_amount,
            buy_times: request.buy_times.unwrap_or(1),
            sell_times: request.sell_times.unwrap_or(1),
            monitor_buy: request.monitor_buy,
            monitor_sell: request.monitor_sell,
            auto_trade: request.auto_trade,
            check_interval: request.check_interval,
            signal_cooldown: request.signal_cooldown,
            buy_count: 0,
            sell_count: 0,
            last_check_time: None,
            last_check_price: None,
            is_active: true,
        };

        // 保存监控会话
        {
            let mut sessions = self.sessions.write().await;
            sessions.insert(session_id.clone(), session);
        }

        // 启动监控任务
        self.start_monitor_task(session_id.clone()).await;

        Ok(session_id)
    }

    // 停止监控
    #[allow(dead_code)]
    pub async fn stop_monitoring(&self, session_id: &str) -> Result<(), AppError> {
        let mut sessions = self.sessions.write().await;
        
        if let Some(session) = sessions.get_mut(session_id) {
            session.is_active = false;
            Ok(())
        } else {
            Err(AppError::MonitorError("监控会话不存在".to_string()))
        }
    }

    // 获取监控状态
    #[allow(dead_code)]
    pub async fn get_monitor_status(&self, session_id: &str) -> Result<MonitorStatus, AppError> {
        let sessions = self.sessions.read().await;
        
        if let Some(session) = sessions.get(session_id) {
            Ok(MonitorStatus {
                is_active: session.is_active,
                token_address: session.token_address.clone(),
                buy_count: session.buy_count,
                sell_count: session.sell_count,
                last_check_time: session.last_check_time,
                last_check_price: session.last_check_price,
                monitor_buy: session.monitor_buy,
                monitor_sell: session.monitor_sell,
                auto_trade: session.auto_trade,
            })
        } else {
            Err(AppError::MonitorError("监控会话不存在".to_string()))
        }
    }

    // 验证监控请求
    fn validate_monitor_request(&self, request: &MonitorRequest) -> Result<(), AppError> {
        if request.token_address.is_empty() {
            return Err(AppError::BadRequest("代币地址不能为空".to_string()));
        }

        if !request.monitor_buy && !request.monitor_sell {
            return Err(AppError::BadRequest("至少需要启用买入或卖出监控".to_string()));
        }

        if request.monitor_buy {
            if let Some(buy_price) = request.buy_price {
                if buy_price <= 0.0 {
                    return Err(AppError::BadRequest("买入价格必须大于0".to_string()));
                }
            } else {
                return Err(AppError::BadRequest("启用买入监控时必须设置买入价格".to_string()));
            }
        }

        if request.monitor_sell {
            if let Some(sell_price) = request.sell_price {
                if sell_price <= 0.0 {
                    return Err(AppError::BadRequest("卖出价格必须大于0".to_string()));
                }
            } else {
                return Err(AppError::BadRequest("启用卖出监控时必须设置卖出价格".to_string()));
            }
        }

        if request.monitor_buy && request.monitor_sell {
            if let (Some(buy_price), Some(sell_price)) = (request.buy_price, request.sell_price) {
                if buy_price >= sell_price {
                    return Err(AppError::BadRequest("买入价格必须低于卖出价格".to_string()));
                }
            }
        }

        if request.check_interval < 1 || request.check_interval > 3600 {
            return Err(AppError::BadRequest("检查间隔必须在1-3600秒之间".to_string()));
        }

        if request.signal_cooldown > 3600 {
            return Err(AppError::BadRequest("信号冷却时间不能超过3600秒".to_string()));
        }

        Ok(())
    }

    // 启动监控任务
    async fn start_monitor_task(&self, session_id: String) {
        let sessions = Arc::clone(&self.sessions);
        let phantom_service = Arc::clone(&self.phantom_service);
        
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(
                std::time::Duration::from_secs(1) // 默认1秒检查一次
            );
            
            loop {
                interval.tick().await;
                
                // 检查会话是否仍然活跃
                let should_continue = {
                    let sessions = sessions.read().await;
                    if let Some(session) = sessions.get(&session_id) {
                        session.is_active
                    } else {
                        false
                    }
                };
                
                if !should_continue {
                    break;
                }
                
                // 执行价格检查
                if let Err(e) = Self::check_price_and_execute(
                    &sessions,
                    &phantom_service,
                    &session_id
                ).await {
                    tracing::error!("监控任务错误: {}", e);
                }
            }
        });
    }

    // 检查价格并执行操作
    async fn check_price_and_execute(
        sessions: &Arc<RwLock<std::collections::HashMap<String, MonitorSession>>>,
        phantom_service: &Arc<PhantomService>,
        session_id: &str,
    ) -> Result<(), AppError> {
        let mut sessions = sessions.write().await;
        
        if let Some(session) = sessions.get_mut(session_id) {
            // 获取当前价格
            let price_data = phantom_service.get_token_price(&session.token_address).await?;
            let current_price = price_data.price;
            
            // 更新最后检查时间和价格
            session.last_check_time = Some(chrono::Utc::now());
            session.last_check_price = Some(current_price);
            
            // 检查买入条件
            if session.monitor_buy && session.buy_count < session.buy_times {
                if let Some(buy_price) = session.buy_price {
                    if current_price <= buy_price {
                        tracing::info!("买入信号触发: 当前价格 {} <= 买入价格 {}", current_price, buy_price);
                        session.buy_count += 1;
                        
                        // 这里可以添加自动买入逻辑
                        if session.auto_trade {
                            // TODO: 执行自动买入
                        }
                    }
                }
            }
            
            // 检查卖出条件
            if session.monitor_sell && session.sell_count < session.sell_times {
                if let Some(sell_price) = session.sell_price {
                    if current_price >= sell_price {
                        tracing::info!("卖出信号触发: 当前价格 {} >= 卖出价格 {}", current_price, sell_price);
                        session.sell_count += 1;
                        
                        // 这里可以添加自动卖出逻辑
                        if session.auto_trade {
                            // TODO: 执行自动卖出
                        }
                    }
                }
            }
            
            // 检查是否完成所有监控任务
            let buy_completed = !session.monitor_buy || session.buy_count >= session.buy_times;
            let sell_completed = !session.monitor_sell || session.sell_count >= session.sell_times;
            
            if buy_completed && sell_completed {
                tracing::info!("监控任务完成: 买入 {} / {}, 卖出 {} / {}", 
                    session.buy_count, session.buy_times, 
                    session.sell_count, session.sell_times);
                session.is_active = false;
            }
        }
        
        Ok(())
    }
}
