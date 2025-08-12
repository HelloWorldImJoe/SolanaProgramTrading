#!/bin/bash
# -*- coding: utf-8 -*-
"""
Apifox自动生成示例脚本
展示如何使用自动生成功能
"""

echo "🚀 Solana Trading API - Apifox自动生成示例"
echo "================================================"
echo ""

# 检查Python环境
echo "📋 检查环境..."
if command -v python3 &> /dev/null; then
    echo "✅ Python3 已安装"
else
    echo "❌ Python3 未安装，请先安装Python3"
    exit 1
fi

# 检查脚本文件
echo ""
echo "📁 检查脚本文件..."
if [ -f "scripts/generate_apifox.py" ]; then
    echo "✅ 生成脚本已找到"
else
    echo "❌ 生成脚本未找到"
    exit 1
fi

# 生成文档
echo ""
echo "🔍 生成Apifox JSON文档..."
python3 scripts/generate_apifox.py --src src --output apifox/solana.json

if [ $? -eq 0 ]; then
    echo "✅ 文档生成成功！"
    echo ""
    echo "📊 生成的文档信息："
    echo "  文件位置: apifox/solana.json"
    echo "  文件大小: $(du -h apifox/solana.json | cut -f1)"
    echo "  生成时间: $(date)"
else
    echo "❌ 文档生成失败！"
    exit 1
fi

echo ""
echo "🎯 下一步操作："
echo "  1. 将 apifox/solana.json 导入到Apifox中"
echo "  2. 使用 make apifox-watch 监听文件变化"
echo "  3. 修改代码后文档会自动更新"
echo ""
echo "📚 更多信息请查看 scripts/README.md"
