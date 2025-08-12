# Apifox JSON 自动生成脚本

这个脚本可以自动扫描您的 Rust 代码并生成 Apifox 格式的接口文档，无需手动维护。

## 🚀 快速开始

### 1. 生成一次文档

```bash
# 在server目录下运行
make apifox
```

### 2. 自动监听文件变化

```bash
# 监听src目录下的所有.rs文件变化，自动更新文档
make apifox-watch
```

## 📋 使用方法

### 命令行方式

```bash
# 基本用法
python3 scripts/generate_apifox.py

# 指定源代码目录和输出文件
python3 scripts/generate_apifox.py --src src --output apifox/solana.json

# 查看帮助
python3 scripts/generate_apifox.py --help
```

### Makefile 方式

```bash
# 查看所有可用命令
make help

# 生成文档
make apifox

# 监听文件变化
make apifox-watch

# 安装依赖
make install-deps
```

## 🔧 工作原理

脚本会：

1. **扫描路由定义**：解析`main.rs`中的`.route()`调用
2. **推断接口信息**：根据路径和方法自动推断参数和请求体
3. **生成响应格式**：基于接口名称自动生成响应 JSON Schema
4. **组织接口集合**：按功能模块自动分组
5. **输出 Apifox 格式**：生成完整的 Apifox 项目文件

## 📁 文件结构

```
server/
├── scripts/
│   ├── generate_apifox.py    # 主脚本
│   └── README.md             # 说明文档
├── src/
│   ├── main.rs               # 路由定义
│   ├── handlers/             # 处理器模块
│   └── models.rs             # 数据模型
├── apifox/
│   └── solana.json           # 生成的接口文档
└── Makefile                  # 构建脚本
```

## 🎯 支持的接口类型

### 代币管理

- `POST /api/token/search` - 搜索代币
- `GET /api/token/info` - 获取代币信息
- `GET /api/token/price` - 获取代币价格
- `GET /api/token/history` - 获取代币历史

### 交易管理

- `POST /api/trade/buy` - 买入代币
- `POST /api/trade/sell` - 卖出代币
- `POST /api/trade/tip` - 发送打赏

### 钱包管理

- `POST /api/wallet/import` - 导入钱包
- `GET /api/wallet/balance/{public_key}` - 获取钱包余额

### 监控管理

- `POST /api/monitor/start` - 启动监控
- `POST /api/monitor/stop/{session_id}` - 停止监控
- `GET /api/monitor/status/{session_id}` - 获取监控状态

### 系统管理

- `GET /health` - 健康检查

## 🔄 自动更新

当您修改代码后：

1. **手动更新**：运行 `make apifox`
2. **自动更新**：运行 `make apifox-watch` 并保持运行

## 📝 自定义配置

### 修改接口描述

编辑 `generate_apifox.py` 中的 `_generate_description()` 方法

### 修改请求体格式

编辑 `_generate_request_body()` 方法

### 修改响应格式

编辑 `_generate_responses()` 方法

### 修改集合名称

编辑 `_get_collection_name()` 和 `_get_collection_description()` 方法

## 🐛 故障排除

### 常见问题

1. **找不到路由**：确保`main.rs`中的路由格式正确
2. **参数推断错误**：检查路径参数格式 `{param_name}`
3. **响应格式不匹配**：验证接口名称的中文映射

### 调试模式

```bash
# 查看扫描到的路由
python3 -c "
from scripts.generate_apifox import ApifoxGenerator
g = ApifoxGenerator('src', 'apifox/solana.json')
g.scan_routes()
for e in g.endpoints:
    print(f'{e.method} {e.path} -> {e.name}')
"
```

## 📚 依赖要求

- Python 3.7+
- 可选：`watchdog` (用于文件监听)

```bash
# 安装依赖
pip install watchdog

# 或使用make
make install-deps
```

## 🤝 贡献

如果您想改进这个脚本：

1. Fork 项目
2. 创建功能分支
3. 提交更改
4. 创建 Pull Request

## 📄 许可证

与主项目保持一致的许可证。
