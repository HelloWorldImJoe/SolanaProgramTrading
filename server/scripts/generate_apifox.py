#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
自动生成Apifox JSON文件的脚本
扫描Rust代码中的路由定义和模型，自动生成接口文档
"""

import os
import re
import json
import argparse
from pathlib import Path
from typing import Dict, List, Any, Optional
from dataclasses import dataclass, asdict


@dataclass
class ApiParameter:
    name: str
    type: str
    required: bool = False
    description: str = ""
    example: str = ""


@dataclass
class ApiResponse:
    code: int
    name: str
    json_schema: Dict[str, Any]
    description: str = ""


@dataclass
class ApiEndpoint:
    name: str
    method: str
    path: str
    description: str = ""
    parameters: List[ApiParameter] = None
    request_body: Optional[Dict[str, Any]] = None
    responses: List[ApiResponse] = None
    examples: List[Dict[str, Any]] = None

    def __post_init__(self):
        if self.parameters is None:
            self.parameters = []
        if self.responses is None:
            self.responses = []
        if self.examples is None:
            self.examples = []


@dataclass
class ApiCollection:
    name: str
    description: str = ""
    items: List[ApiEndpoint] = None

    def __post_init__(self):
        if self.items is None:
            self.items = []


class ApifoxGenerator:
    def __init__(self, src_dir: str, output_file: str):
        self.src_dir = Path(src_dir)
        self.output_file = Path(output_file)
        self.endpoints: List[ApiEndpoint] = []
        self.models: Dict[str, Dict[str, Any]] = {}
        
    def scan_routes(self):
        """扫描main.rs中的路由定义"""
        main_file = self.src_dir / "main.rs"
        if not main_file.exists():
            print(f"警告: 找不到 {main_file}")
            return
            
        content = main_file.read_text(encoding='utf-8')
        
        # 查找路由定义
        route_pattern = r'\.route\("([^"]+)",\s*([a-z]+)\(([^)]+)\)\)'
        matches = re.findall(route_pattern, content)
        
        for path, method, handler in matches:
            endpoint = self._create_endpoint_from_route(path, method, handler)
            if endpoint:
                self.endpoints.append(endpoint)
    
    def _create_endpoint_from_route(self, path: str, method: str, handler: str) -> Optional[ApiEndpoint]:
        """根据路由信息创建端点"""
        # 解析处理器名称
        handler_parts = handler.split("::")
        if len(handler_parts) < 2:
            return None
            
        module, function = handler_parts[-2], handler_parts[-1]
        
        # 根据路径和方法推断接口信息
        endpoint = ApiEndpoint(
            name=self._generate_endpoint_name(path, method),
            method=method.upper(),
            path=path,
            description=self._generate_description(path, method)
        )
        
        # 根据路径推断参数和请求体
        self._infer_parameters(endpoint, path, method, module, function)
        
        return endpoint
    
    def _generate_endpoint_name(self, path: str, method: str) -> str:
        """生成端点名称"""
        path_parts = path.split('/')
        if len(path_parts) >= 3:
            module = path_parts[2]  # /api/module/...
            action = path_parts[-1] if len(path_parts) > 3 else "info"
            
            # 中文映射
            module_names = {
                "token": "代币管理",
                "trade": "交易管理", 
                "wallet": "钱包管理",
                "monitor": "监控管理"
            }
            
            action_names = {
                "search": "搜索",
                "info": "信息",
                "price": "价格",
                "history": "历史",
                "buy": "买入",
                "sell": "卖出",
                "tip": "打赏",
                "import": "导入",
                "balance": "余额",
                "start": "启动",
                "stop": "停止",
                "status": "状态"
            }
            
            module_name = module_names.get(module, module.title())
            action_name = action_names.get(action, action.title())
            
            return f"{action_name}{module_name}"
        
        return f"{method.upper()} {path}"
    
    def _generate_description(self, path: str, method: str) -> str:
        """生成接口描述"""
        if "token" in path:
            if "search" in path:
                return "搜索代币"
            elif "info" in path:
                return "获取代币信息"
            elif "price" in path:
                return "获取代币价格"
            elif "history" in path:
                return "获取代币历史价格"
        elif "trade" in path:
            if "buy" in path:
                return "买入代币"
            elif "sell" in path:
                return "卖出代币"
            elif "tip" in path:
                return "发送打赏"
        elif "wallet" in path:
            if "import" in path:
                return "导入钱包"
            elif "balance" in path:
                return "获取钱包余额"
        elif "monitor" in path:
            if "start" in path:
                return "启动价格监控"
            elif "stop" in path:
                return "停止监控"
            elif "status" in path:
                return "获取监控状态"
        
        return f"{method.upper()} {path}"
    
    def _infer_parameters(self, endpoint: ApiEndpoint, path: str, method: str, module: str, function: str):
        """推断接口参数"""
        # 路径参数
        path_params = re.findall(r'\{([^}]+)\}', path)
        for param in path_params:
            endpoint.parameters.append(ApiParameter(
                name=param,
                type="string",
                required=True,
                description=f"{param}参数",
                example=self._get_param_example(param)
            ))
        
        # 查询参数
        if method == "get" and ("info" in function or "price" in function or "history" in function):
            endpoint.parameters.append(ApiParameter(
                name="address",
                type="string",
                required=True,
                description="代币地址",
                example="9raUVuzeWUk53co63M4WXLWPWE4Xc6Lpn7RS9dnkpump"
            ))
        
        # 请求体
        if method == "post":
            endpoint.request_body = self._generate_request_body(module, function)
    
    def _get_param_example(self, param: str) -> str:
        """获取参数示例值"""
        examples = {
            "public_key": "9raUVuzeWUk53co63M4WXLWPWE4Xc6Lpn7RS9dnkpump",
            "session_id": "uuid-session-id",
            "address": "9raUVuzeWUk53co63M4WXLWPWE4Xc6Lpn7RS9dnkpump"
        }
        return examples.get(param, "example_value")
    
    def _generate_request_body(self, module: str, function: str) -> Dict[str, Any]:
        """生成请求体定义"""
        if "search" in function:
            return {
                "type": "application/json",
                "jsonSchema": {
                    "type": "object",
                    "properties": {
                        "query": {
                            "type": "string",
                            "description": "搜索关键词或代币地址"
                        }
                    },
                    "required": ["query"]
                },
                "examples": [
                    {
                        "mediaType": "application/json",
                        "value": '{\n  "query": "BONK"\n}',
                        "name": "搜索示例"
                    }
                ]
            }
        elif "buy" in function:
            return {
                "type": "application/json",
                "jsonSchema": {
                    "type": "object",
                    "properties": {
                        "token_address": {
                            "type": "string",
                            "description": "代币地址"
                        },
                        "amount": {
                            "type": "number",
                            "description": "SOL数量"
                        },
                        "slippage_bps": {
                            "type": "integer",
                            "description": "滑点设置（基点）"
                        }
                    },
                    "required": ["token_address", "amount"]
                },
                "examples": [
                    {
                        "mediaType": "application/json",
                        "value": '{\n  "token_address": "9raUVuzeWUk53co63M4WXLWPWE4Xc6Lpn7RS9dnkpump",\n  "amount": 0.01,\n  "slippage_bps": 50\n}',
                        "name": "买入示例"
                    }
                ]
            }
        elif "sell" in function:
            return {
                "type": "application/json",
                "jsonSchema": {
                    "type": "object",
                    "properties": {
                        "token_address": {
                            "type": "string",
                            "description": "代币地址"
                        },
                        "amount": {
                            "type": "number",
                            "description": "代币数量"
                        },
                        "slippage_bps": {
                            "type": "integer",
                            "description": "滑点设置（基点）"
                        }
                    },
                    "required": ["token_address", "amount"]
                },
                "examples": [
                    {
                        "mediaType": "application/json",
                        "value": '{\n  "token_address": "9raUVuzeWUk53co63M4WXLWPWE4Xc6Lpn7RS9dnkpump",\n  "amount": 1000,\n  "slippage_bps": 50\n}',
                        "name": "卖出示例"
                    }
                ]
            }
        elif "tip" in function:
            return {
                "type": "application/json",
                "jsonSchema": {
                    "type": "object",
                    "properties": {
                        "recipient": {
                            "type": "string",
                            "description": "接收方钱包地址"
                        },
                        "amount": {
                            "type": "number",
                            "description": "SOL数量"
                        }
                    },
                    "required": ["recipient", "amount"]
                },
                "examples": [
                    {
                        "mediaType": "application/json",
                        "value": '{\n  "recipient": "9raUVuzeWUk53co63M4WXLWPWE4Xc6Lpn7RS9dnkpump",\n  "amount": 0.001\n}',
                        "name": "打赏示例"
                    }
                ]
            }
        elif "import" in function:
            return {
                "type": "application/json",
                "jsonSchema": {
                    "type": "object",
                    "properties": {
                        "private_key": {
                            "type": "string",
                            "description": "钱包私钥"
                        }
                    },
                    "required": ["private_key"]
                },
                "examples": [
                    {
                        "mediaType": "application/json",
                        "value": '{\n  "private_key": "your_private_key_here"\n}',
                        "name": "导入示例"
                    }
                ]
            }
        elif "start" in function:
            return {
                "type": "application/json",
                "jsonSchema": {
                    "type": "object",
                    "properties": {
                        "token_address": {
                            "type": "string",
                            "description": "代币地址"
                        },
                        "buy_price": {
                            "type": "number",
                            "description": "买入价格"
                        },
                        "sell_price": {
                            "type": "number",
                            "description": "卖出价格"
                        },
                        "buy_amount": {
                            "type": "number",
                            "description": "买入数量"
                        },
                        "sell_amount": {
                            "type": "number",
                            "description": "卖出数量"
                        },
                        "monitor_buy": {
                            "type": "boolean",
                            "description": "是否监控买入"
                        },
                        "monitor_sell": {
                            "type": "boolean",
                            "description": "是否监控卖出"
                        },
                        "auto_trade": {
                            "type": "boolean",
                            "description": "是否自动交易"
                        },
                        "check_interval": {
                            "type": "integer",
                            "description": "检查间隔（秒）"
                        },
                        "signal_cooldown": {
                            "type": "integer",
                            "description": "信号冷却时间（秒）"
                        }
                    },
                    "required": ["token_address", "check_interval"]
                },
                "examples": [
                    {
                        "mediaType": "application/json",
                        "value": '{\n  "token_address": "9raUVuzeWUk53co63M4WXLWPWE4Xc6Lpn7RS9dnkpump",\n  "buy_price": 0.000001,\n  "sell_price": 0.000002,\n  "buy_amount": 0.01,\n  "sell_amount": 1000,\n  "monitor_buy": true,\n  "monitor_sell": true,\n  "auto_trade": false,\n  "check_interval": 30,\n  "signal_cooldown": 300\n}',
                        "name": "监控配置示例"
                    }
                ]
            }
        
        return None
    
    def _generate_responses(self, endpoint: ApiEndpoint):
        """生成响应定义"""
        # 通用成功响应
        if "搜索" in endpoint.name:
            response_schema = {
                "type": "object",
                "properties": {
                    "success": {"type": "boolean"},
                    "data": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "address": {"type": "string"},
                                "name": {"type": "string"},
                                "symbol": {"type": "string"},
                                "logo_uri": {"type": "string"},
                                "market_cap": {"type": "number"},
                                "volume_24h": {"type": "number"}
                            }
                        }
                    },
                    "message": {"type": "string"}
                }
            }
        elif "信息" in endpoint.name or "价格" in endpoint.name:
            response_schema = {
                "type": "object",
                "properties": {
                    "success": {"type": "boolean"},
                    "data": {
                        "type": "object",
                        "properties": {
                            "address": {"type": "string"},
                            "name": {"type": "string"},
                            "symbol": {"type": "string"},
                            "logo_uri": {"type": "string"},
                            "price": {"type": "number"},
                            "price_change_24h": {"type": "number"},
                            "market_cap": {"type": "number"},
                            "volume_24h": {"type": "number"},
                            "last_updated": {"type": "string"}
                        }
                    }
                }
            }
        elif "历史" in endpoint.name:
            response_schema = {
                "type": "object",
                "properties": {
                    "success": {"type": "boolean"},
                    "data": {
                        "type": "object",
                        "properties": {
                            "address": {"type": "string"},
                            "history": {
                                "type": "array",
                                "items": {
                                    "type": "object",
                                    "properties": {
                                        "timestamp": {"type": "integer"},
                                        "price": {"type": "number"}
                                    }
                                }
                            }
                        }
                    }
                }
            }
        elif "买入" in endpoint.name or "卖出" in endpoint.name or "打赏" in endpoint.name:
            response_schema = {
                "type": "object",
                "properties": {
                    "success": {"type": "boolean"},
                    "data": {
                        "type": "object",
                        "properties": {
                            "signature": {"type": "string"},
                            "success": {"type": "boolean"},
                            "message": {"type": "string"}
                        }
                    }
                }
            }
        elif "导入" in endpoint.name or "余额" in endpoint.name:
            response_schema = {
                "type": "object",
                "properties": {
                    "success": {"type": "boolean"},
                    "data": {
                        "type": "object",
                        "properties": {
                            "public_key": {"type": "string"},
                            "balance": {"type": "number"},
                            "token_balances": {"type": "object"}
                        }
                    }
                }
            }
        elif "启动" in endpoint.name:
            response_schema = {
                "type": "object",
                "properties": {
                    "success": {"type": "boolean"},
                    "data": {"type": "string"},
                    "message": {"type": "string"}
                }
            }
        elif "停止" in endpoint.name:
            response_schema = {
                "type": "object",
                "properties": {
                    "success": {"type": "boolean"},
                    "data": {"type": "null"},
                    "message": {"type": "string"}
                }
            }
        elif "状态" in endpoint.name:
            response_schema = {
                "type": "object",
                "properties": {
                    "success": {"type": "boolean"},
                    "data": {
                        "type": "object",
                        "properties": {
                            "is_active": {"type": "boolean"},
                            "token_address": {"type": "string"},
                            "buy_count": {"type": "integer"},
                            "sell_count": {"type": "integer"},
                            "last_check_time": {"type": "string"},
                            "last_check_price": {"type": "number"},
                            "monitor_buy": {"type": "boolean"},
                            "monitor_sell": {"type": "boolean"},
                            "auto_trade": {"type": "boolean"}
                        }
                    }
                }
            }
        else:
            response_schema = {"type": "string"}
        
        endpoint.responses.append(ApiResponse(
            code=200,
            name="成功",
            json_schema=response_schema
        ))
    
    def organize_collections(self) -> List[ApiCollection]:
        """组织接口集合"""
        collections = {}
        
        for endpoint in self.endpoints:
            # 根据路径确定集合
            path_parts = endpoint.path.split('/')
            if len(path_parts) >= 3:
                module = path_parts[2]
                
                if module not in collections:
                    collections[module] = ApiCollection(
                        name=self._get_collection_name(module),
                        description=self._get_collection_description(module)
                    )
                
                # 生成响应
                self._generate_responses(endpoint)
                
                collections[module].items.append(endpoint)
        
        # 添加健康检查接口
        health_collection = ApiCollection(
            name="系统管理",
            description="系统健康检查等接口"
        )
        health_collection.items.append(ApiEndpoint(
            name="健康检查",
            method="GET",
            path="/health",
            description="系统健康检查",
            responses=[ApiResponse(
                code=200,
                name="成功",
                json_schema={"type": "string"}
            )]
        ))
        collections["system"] = health_collection
        
        return list(collections.values())
    
    def _get_collection_name(self, module: str) -> str:
        """获取集合名称"""
        names = {
            "token": "代币管理",
            "trade": "交易管理",
            "wallet": "钱包管理",
            "monitor": "监控管理"
        }
        return names.get(module, f"{module.title()}管理")
    
    def _get_collection_description(self, module: str) -> str:
        """获取集合描述"""
        descriptions = {
            "token": "代币搜索、信息查询、价格监控等接口",
            "trade": "买入、卖出、打赏等交易接口",
            "wallet": "钱包导入、余额查询等接口",
            "monitor": "价格监控、自动交易等接口"
        }
        return descriptions.get(module, f"{module.title()}相关接口")
    
    def generate_apifox_json(self) -> Dict[str, Any]:
        """生成Apifox格式的JSON"""
        collections = self.organize_collections()
        
        # 转换集合为Apifox格式
        apifox_collections = []
        for i, collection in enumerate(collections, 1):
            apifox_collection = {
                "name": collection.name,
                "id": 1000 + i,
                "auth": {},
                "securityScheme": {},
                "parentId": 0,
                "serverId": "",
                "description": collection.description,
                "items": []
            }
            
            for j, endpoint in enumerate(collection.items, 1):
                apifox_endpoint = {
                    "name": endpoint.name,
                    "api": {
                        "id": f"{1000 + i}{j:02d}",
                        "method": endpoint.method.lower(),
                        "path": endpoint.path,
                        "description": endpoint.description,
                        "parameters": {
                            "header": [
                                {
                                    "name": "Content-Type",
                                    "required": True,
                                    "example": "application/json",
                                    "description": "请求内容类型",
                                    "id": f"header{i}{j}",
                                    "type": "string",
                                    "enable": True
                                }
                            ],
                            "query": [],
                            "path": [],
                            "body": []
                        },
                        "responses": [],
                        "requestBody": endpoint.request_body
                    }
                }
                
                # 添加参数
                for param in endpoint.parameters:
                    if "{" in endpoint.path and param.name in endpoint.path:
                        apifox_endpoint["api"]["parameters"]["path"].append({
                            "name": param.name,
                            "required": param.required,
                            "example": param.example,
                            "description": param.description,
                            "id": f"path{i}{j}",
                            "type": param.type,
                            "enable": True
                        })
                    else:
                        apifox_endpoint["api"]["parameters"]["query"].append({
                            "name": param.name,
                            "required": param.required,
                            "example": param.example,
                            "description": param.description,
                            "id": f"query{i}{j}",
                            "type": param.type,
                            "enable": True
                        })
                
                # 添加响应
                for k, response in enumerate(endpoint.responses):
                    apifox_endpoint["api"]["responses"].append({
                        "id": f"resp{1000 + i}{j:02d}{k}",
                        "code": response.code,
                        "name": response.name,
                        "jsonSchema": response.json_schema,
                        "description": response.description
                    })
                
                apifox_collection["items"].append(apifox_endpoint)
            
            apifox_collections.append(apifox_collection)
        
        return {
            "apifoxProject": "1.0.0",
            "$schema": {
                "app": "apifox",
                "type": "project",
                "version": "1.2.0"
            },
            "info": {
                "name": "Solana Trading API",
                "description": "Solana程序化交易API接口文档",
                "mockRule": {
                    "rules": [],
                    "enableSystemRule": True
                }
            },
            "apiCollection": apifox_collections,
            "environments": [
                {
                    "name": "开发环境",
                    "baseUrl": "http://localhost:3000",
                    "baseUrls": {
                        "default": "http://localhost:3000"
                    }
                }
            ],
            "projectSetting": {
                "language": "zh-CN",
                "apiStatuses": ["developing", "testing", "released", "deprecated"]
            }
        }
    
    def generate(self):
        """生成Apifox JSON文件"""
        print("🔍 扫描Rust代码中的路由定义...")
        self.scan_routes()
        
        print(f"📝 找到 {len(self.endpoints)} 个接口端点")
        
        print("📋 生成Apifox JSON...")
        apifox_json = self.generate_apifox_json()
        
        # 确保输出目录存在
        self.output_file.parent.mkdir(parents=True, exist_ok=True)
        
        # 写入文件
        with open(self.output_file, 'w', encoding='utf-8') as f:
            json.dump(apifox_json, f, ensure_ascii=False, indent=2)
        
        print(f"✅ 成功生成 {self.output_file}")
        print(f"📊 包含 {len(apifox_json['apiCollection'])} 个接口集合")


def main():
    parser = argparse.ArgumentParser(description="自动生成Apifox JSON文件")
    parser.add_argument("--src", default="src", help="Rust源代码目录路径")
    parser.add_argument("--output", default="apifox/solana.json", help="输出文件路径")
    
    args = parser.parse_args()
    
    generator = ApifoxGenerator(args.src, args.output)
    generator.generate()


if __name__ == "__main__":
    main()
