#!/bin/bash

# Solana Trading Server API 测试脚本
BASE_URL="http://127.0.0.1:3000"

echo "🚀 开始测试 Solana Trading Server API..."
echo "=========================================="

# 测试健康检查
echo "1. 测试健康检查接口..."
curl -s "$BASE_URL/health"
echo -e "\n"

# 测试代币搜索
echo "2. 测试代币搜索接口..."
curl -s -X POST "$BASE_URL/api/token/search" \
  -H "Content-Type: application/json" \
  -d '{"query": "V2EX"}'
echo -e "\n"

# 测试获取代币信息
echo "3. 测试获取代币信息接口..."
curl -s "$BASE_URL/api/token/info?address=9raUVuzeWUk53co63M4WXLWPWE4Xc6Lpn7RS9dnkpump"
echo -e "\n"

# 测试获取代币价格
echo "4. 测试获取代币价格接口..."
curl -s "$BASE_URL/api/token/price?address=9raUVuzeWUk53co63M4WXLWPWE4Xc6Lpn7RS9dnkpump"
echo -e "\n"

# 测试获取代币历史
echo "5. 测试获取代币历史接口..."
curl -s "$BASE_URL/api/token/history?address=9raUVuzeWUk53co63M4WXLWPWE4Xc6Lpn7RS9dnkpump&time_type=1H"
echo -e "\n"

# 测试启动监控
echo "6. 测试启动监控接口..."
MONITOR_RESPONSE=$(curl -s -X POST "$BASE_URL/api/monitor/start" \
  -H "Content-Type: application/json" \
  -d '{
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
  }')
echo "$MONITOR_RESPONSE"

# 提取会话ID
SESSION_ID=$(echo "$MONITOR_RESPONSE" | grep -o '"[a-f0-9-]*"' | head -1 | tr -d '"')
echo -e "\n会话ID: $SESSION_ID\n"

# 测试获取监控状态
if [ ! -z "$SESSION_ID" ]; then
    echo "7. 测试获取监控状态接口..."
    curl -s "$BASE_URL/api/monitor/status/$SESSION_ID"
    echo -e "\n"
    
    # 测试停止监控
    echo "8. 测试停止监控接口..."
    curl -s -X POST "$BASE_URL/api/monitor/stop/$SESSION_ID"
    echo -e "\n"
fi

# 测试买入交易
echo "9. 测试买入交易接口..."
curl -s -X POST "$BASE_URL/api/trade/buy" \
  -H "Content-Type: application/json" \
  -d '{
    "token_address": "9raUVuzeWUk53co63M4WXLWPWE4Xc6Lpn7RS9dnkpump",
    "amount": 0.01,
    "slippage_bps": 50
  }'
echo -e "\n"

# 测试卖出交易
echo "10. 测试卖出交易接口..."
curl -s -X POST "$BASE_URL/api/trade/sell" \
  -H "Content-Type: application/json" \
  -d '{
    "token_address": "9raUVuzeWUk53co63M4WXLWPWE4Xc6Lpn7RS9dnkpump",
    "amount": 100,
    "slippage_bps": 50
  }'
echo -e "\n"

# 测试打赏接口
echo "11. 测试打赏接口..."
curl -s -X POST "$BASE_URL/api/trade/tip" \
  -H "Content-Type: application/json" \
  -d '{
    "recipient_address": "v2ex_joejoejoe.sol",
    "token": "SOL",
    "amount": 0.002
  }'
echo -e "\n"

# 测试钱包导入
echo "12. 测试钱包导入接口..."
curl -s -X POST "$BASE_URL/api/wallet/import" \
  -H "Content-Type: application/json" \
  -d '{
    "private_key": "test_private_key_for_testing"
  }'
echo -e "\n"

# 测试获取钱包余额
echo "13. 测试获取钱包余额接口..."
curl -s "$BASE_URL/api/wallet/balance/test_public_key"
echo -e "\n"

echo "=========================================="
echo "✅ API 测试完成！"
