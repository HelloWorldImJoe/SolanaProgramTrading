# 🚀 Solana Trading API - 快速开始指南

## 📋 前置要求

- Python 3.7+
- Rust 1.70+
- 基本的命令行操作知识

## ⚡ 5 分钟快速开始

### 1. 生成接口文档

```bash
# 进入server目录
cd server

# 生成Apifox JSON文档
make apifox
```

### 2. 导入到 Apifox

1. 打开 [Apifox](https://apifox.com/)
2. 创建新项目或选择现有项目
3. 导入 `apifox/solana.json` 文件
4. 开始测试接口！

### 3. 自动更新文档

```bash
# 监听文件变化，自动更新文档
make apifox-watch
```

## 🎯 主要功能

### 代币管理

- 🔍 搜索代币
- 📊 获取代币信息
- 💰 获取代币价格
- 📈 获取代币历史

### 交易管理

- 🟢 买入代币
- 🔴 卖出代币
- 💝 发送打赏

### 钱包管理

- 📥 导入钱包
- 💳 查询余额

### 监控管理

- 🚀 启动监控
- 🛑 停止监控
- 📊 查看状态

## 🔄 工作流程

```mermaid
graph LR
    A[修改Rust代码] --> B[自动检测变化]
    B --> C[生成Apifox JSON]
    C --> D[导入Apifox]
    D --> E[测试接口]
    E --> A
```

## 📁 项目结构

```
server/
├── scripts/                    # 自动生成脚本
│   ├── generate_apifox.py     # 主生成脚本
│   ├── watch_files.py         # 文件监听脚本
│   └── example.sh             # 示例脚本
├── src/                       # Rust源代码
│   ├── main.rs                # 路由定义
│   ├── handlers/              # 处理器
│   └── models.rs              # 数据模型
├── apifox/                    # 生成的文档
│   └── solana.json            # Apifox项目文件
├── Makefile                   # 构建脚本
└── QUICKSTART.md              # 本文件
```

## 🛠️ 常用命令

```bash
# 查看所有可用命令
make help

# 生成接口文档
make apifox

# 监听文件变化
make apifox-watch

# 运行服务器
make run

# 构建项目
make build

# 运行测试
make test
```

## 🔧 自定义配置

### 修改接口描述

编辑 `scripts/generate_apifox.py` 中的相关方法：

```python
def _generate_description(self, path: str, method: str) -> str:
    # 在这里添加自定义逻辑
    pass
```

### 修改请求体格式

```python
def _generate_request_body(self, module: str, function: str) -> Dict[str, Any]:
    # 在这里添加自定义逻辑
    pass
```

### 修改响应格式

```python
def _generate_responses(self, endpoint: ApiEndpoint):
    # 在这里添加自定义逻辑
    pass
```

## 🐛 故障排除

### 常见问题

1. **Python 未安装**

   ```bash
   # macOS
   brew install python3

   # Ubuntu/Debian
   sudo apt install python3
   ```

2. **依赖缺失**

   ```bash
   make install-deps
   ```

3. **权限问题**

   ```bash
   chmod +x scripts/*.sh
   ```

4. **路由未找到**
   - 检查 `src/main.rs` 中的路由格式
   - 确保使用 `.route()` 方法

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

## 📚 更多资源

- [详细文档](scripts/README.md)
- [Apifox 官方文档](https://apifox.com/help/)
- [Rust Axum 框架](https://github.com/tokio-rs/axum)

## 🤝 获取帮助

如果遇到问题：

1. 查看 [scripts/README.md](scripts/README.md)
2. 检查错误日志
3. 运行 `make help` 查看可用命令
4. 使用调试模式检查路由扫描结果

## 🎉 恭喜！

您已经成功设置了 Apifox 自动生成系统！现在您可以：

- ✅ 自动生成接口文档
- ✅ 实时同步代码变化
- ✅ 专注于业务逻辑开发
- ✅ 保持文档始终最新

开始您的 Solana 交易 API 开发之旅吧！🚀
