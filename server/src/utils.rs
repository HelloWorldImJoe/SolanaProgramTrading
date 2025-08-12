use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;

// Solana地址验证
#[allow(dead_code)]
pub fn is_valid_solana_address(address: &str) -> bool {
    Pubkey::from_str(address).is_ok()
}

// Base58解码
#[allow(dead_code)]
pub fn base58_decode(input: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    use bs58;
    Ok(bs58::decode(input).into_vec()?)
}

// 格式化地址显示
#[allow(dead_code)]
pub fn format_address(address: &str) -> String {
    if address.len() > 10 {
        format!("{}...{}", &address[..6], &address[address.len()-4..])
    } else {
        address.to_string()
    }
}

// 解析.sol域名
#[allow(dead_code)]
pub async fn resolve_sol_domain(domain: &str) -> Result<String, Box<dyn std::error::Error>> {
    if domain.ends_with(".sol") {
        // 这里应该调用Solana域名解析服务
        // 暂时返回原域名
        Ok(domain.to_string())
    } else {
        Ok(domain.to_string())
    }
}

// 计算滑点
#[allow(dead_code)]
pub fn calculate_slippage(price: f64, slippage_bps: u32) -> (f64, f64) {
    let slippage_pct = slippage_bps as f64 / 10000.0;
    let min_price = price * (1.0 - slippage_pct);
    let max_price = price * (1.0 + slippage_pct);
    (min_price, max_price)
}

// 格式化货币显示
#[allow(dead_code)]
pub fn format_currency(amount: f64) -> String {
    if amount >= 1_000_000_000.0 {
        format!("${:.2}B", amount / 1_000_000_000.0)
    } else if amount >= 1_000_000.0 {
        format!("${:.2}M", amount / 1_000_000.0)
    } else if amount >= 1_000.0 {
        format!("${:.2}K", amount / 1_000.0)
    } else {
        format!("${:.2}", amount)
    }
}

// 生成唯一ID
#[allow(dead_code)]
pub fn generate_id() -> String {
    use uuid::Uuid;
    Uuid::new_v4().to_string()
}

// 时间戳转换
#[allow(dead_code)]
pub fn timestamp_to_datetime(timestamp: i64) -> chrono::DateTime<chrono::Utc> {
    chrono::DateTime::from_timestamp(timestamp, 0).unwrap_or_else(|| chrono::Utc::now())
}

// 验证价格输入
#[allow(dead_code)]
pub fn validate_price(price: f64) -> bool {
    price > 0.0 && price.is_finite()
}

// 验证数量输入
#[allow(dead_code)]
pub fn validate_amount(amount: f64) -> bool {
    amount > 0.0 && amount.is_finite()
}

// 验证间隔时间
#[allow(dead_code)]
pub fn validate_interval(interval: u32) -> bool {
    interval >= 1 && interval <= 3600 // 1秒到1小时
}

// 验证冷却时间
#[allow(dead_code)]
pub fn validate_cooldown(cooldown: u32) -> bool {
    cooldown <= 3600 // 0秒到1小时
}
