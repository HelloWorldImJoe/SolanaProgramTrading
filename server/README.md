# Solana Trading Server

这是一个基于Rust和Axum框架构建的Solana交易服务端，提供代币搜索、价格监控、自动交易等功能。

## 功能特性

- 🔍 **代币搜索**: 支持通过地址或符号搜索代币
- 💰 **价格监控**: 实时监控代币价格，支持买入/卖出信号
- 🤖 **自动交易**: 基于价格信号的自动买入/卖出执行
- 💸 **打赏功能**: 支持SOL和V2EX代币打赏
- 🔐 **钱包管理**: 安全的钱包导入和余额查询
- 📊 **价格历史**: 获取代币历史价格数据

## 技术架构

- **框架**: Axum (Rust)
- **异步运行时**: Tokio
- **区块链**: Solana
- **API集成**: Phantom, Jupiter
- **数据格式**: JSON
- **错误处理**: ThisError

## 快速开始

### 环境要求

- Rust 1.70+
- Cargo

### 安装依赖

```bash
cargo build
```

### 运行服务

```bash
cargo run
```

服务将在 `http://127.0.0.1:3000` 启动

### 环境变量

可以通过环境变量覆盖配置：

```bash
export APP_SERVER_PORT=8080
export APP_SOLANA_RPC_URL="https://your-rpc-endpoint.com"
export APP_PHANTOM_API_URL="https://your-phantom-api.com"
```

## API接口

### 健康检查

```
GET /health
```

### 代币相关

#### 搜索代币
```
POST /api/token/search
Content-Type: application/json

{
  "query": "V2EX"
}
```

#### 获取代币信息
```
GET /api/token/info?address=<token_address>
```

#### 获取代币价格
```
GET /api/token/price?address=<token_address>
```

#### 获取价格历史
```
GET /api/token/history?address=<token_address>&time_type=1H
```

### 监控相关

#### 启动监控
```
POST /api/monitor/start
Content-Type: application/json

{
  "token_address": "9raUVuzeWUk53co63M4WXLWPWE4Xc6Lpn7RS9dnkpump",
  "buy_price": 0.001,
  "sell_price": 0.002,
  "buy_amount": 0.01,
  "sell_amount": 100,
  "buy_times": 3,
  "sell_times": 3,
  "monitor_buy": true,
  "monitor_sell": true,
  "auto_trade": false,
  "check_interval": 30,
  "signal_cooldown": 60
}
```

#### 停止监控
```
POST /api/monitor/stop/<session_id>
```

#### 获取监控状态
```
GET /api/monitor/status/<session_id>
```

### 交易相关

#### 执行买入
```
POST /api/trade/buy
Content-Type: application/json

{
  "token_address": "9raUVuzeWUk53co63M4WXLWPWE4Xc6Lpn7RS9dnkpump",
  "amount": 0.01,
  "slippage_bps": 50
}
```

#### 执行卖出
```
POST /api/trade/sell
Content-Type: application/json

{
  "token_address": "9raUVuzeWUk53co63M4WXLWPWE4Xc6Lpn7RS9dnkpump",
  "amount": 100,
  "slippage_bps": 50
}
```

#### 发送打赏
```
POST /api/trade/tip
Content-Type: application/json

{
  "recipient_address": "v2ex_joejoejoe.sol",
  "token": "SOL",
  "amount": 0.002
}
```

### 钱包相关

#### 导入钱包
```
POST /api/wallet/import
Content-Type: application/json

{
  "private_key": "your_base58_private_key"
}
```

#### 获取钱包余额
```
GET /api/wallet/balance/<public_key>
```

## 配置说明

配置文件位于 `config/default.toml`，支持以下配置项：

- **server**: 服务器配置（端口、主机）
- **solana**: Solana网络配置（RPC地址、确认级别）
- **phantom**: Phantom API配置
- **jupiter**: Jupiter API配置

## 开发说明

### 项目结构

```
src/
├── main.rs          # 主程序入口
├── config.rs        # 配置管理
├── error.rs         # 错误处理
├── models.rs        # 数据模型
├── utils.rs         # 工具函数
├── services/        # 业务服务层
│   ├── phantom.rs   # Phantom API服务
│   ├── jupiter.rs   # Jupiter API服务
│   ├── solana.rs    # Solana区块链服务
│   ├── monitor.rs   # 价格监控服务
│   └── wallet.rs    # 钱包管理服务
└── handlers/        # HTTP处理器
    ├── token.rs     # 代币相关接口
    ├── monitor.rs   # 监控相关接口
    ├── trade.rs     # 交易相关接口
    └── wallet.rs    # 钱包相关接口
```

### 添加新功能

1. 在 `models.rs` 中定义数据模型
2. 在 `services/` 中实现业务逻辑
3. 在 `handlers/` 中创建HTTP接口
4. 在 `main.rs` 中注册路由

### 错误处理

使用 `AppError` 枚举统一处理错误，支持自动转换为HTTP响应。

## 安全注意事项

- 私钥仅在内存中保存，不持久化存储
- 支持CORS跨域请求
- 所有输入都经过验证
- 使用HTTPS进行API通信

## 许可证

MIT License

## 贡献

欢迎提交Issue和Pull Request！
