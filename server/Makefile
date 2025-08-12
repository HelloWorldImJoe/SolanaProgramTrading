# Solana Trading Server Makefile

.PHONY: help build run test clean apifox install-deps

# 默认目标
help:
	@echo "Solana Trading Server 可用命令:"
	@echo ""
	@echo "构建和运行:"
	@echo "  build        - 构建项目"
	@echo "  run          - 运行服务器"
	@echo "  test         - 运行测试"
	@echo "  clean        - 清理构建文件"
	@echo ""
	@echo "文档生成:"
	@echo "  apifox       - 生成Apifox JSON接口文档"
	@echo ""

# 构建项目
build:
	cargo build

# 运行服务器
run:
	cargo run

# 运行测试
test:
	cargo test

# 清理构建文件
clean:
	cargo clean

# 生成Apifox JSON文档
apifox:
	@echo "🔍 生成Apifox JSON接口文档..."
	python3 scripts/generate_apifox.py --src src --output apifox/solana.json
	@echo "✅ 文档生成完成!"

# 开发模式：构建并运行
dev: build run

# 完整构建：清理、构建、测试
full-build: clean build test

# 显示项目信息
info:
	@echo "📁 项目信息:"
	@echo "  名称: Solana Trading Server"
	@echo "  语言: Rust"
	@echo "  框架: Axum"
	@echo "  端口: 3000 (默认)"
	@echo ""
	@echo "📋 主要功能:"
	@echo "  - 代币管理和查询"
	@echo "  - 交易执行 (买入/卖出/打赏)"
	@echo "  - 钱包管理"
	@echo "  - 价格监控和自动交易"
	@echo ""
	@echo "🚀 快速开始:"
	@echo "  make run      # 运行服务器"
	@echo "  make apifox   # 生成接口文档"
	@echo "  make help     # 查看所有命令"
