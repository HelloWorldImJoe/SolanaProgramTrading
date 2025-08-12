use crate::{config::Config, error::AppError, models::WalletInfo};
use solana_client::rpc_client::RpcClient;
use solana_sdk::program_pack::Pack as _;
#[allow(deprecated)]
use solana_sdk::{
    commitment_config::CommitmentConfig,
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    system_instruction,
    transaction::Transaction,
};
use spl_associated_token_account::get_associated_token_address;
use spl_token::state::Account as TokenAccount;
use std::sync::Arc;

#[allow(dead_code)]
pub struct SolanaService {
    client: RpcClient,
    config: Arc<Config>,
}

impl SolanaService {
    #[allow(dead_code)]
    pub fn new(config: Arc<Config>) -> Self {
        let commitment = match config.solana.commitment.as_str() {
            "processed" => CommitmentConfig::processed(),
            "confirmed" => CommitmentConfig::confirmed(),
            "finalized" => CommitmentConfig::finalized(),
            _ => CommitmentConfig::confirmed(),
        };

        let client = RpcClient::new_with_commitment(config.solana.rpc_url.clone(), commitment);

        Self { client, config }
    }

    // 从私钥创建钱包
    #[allow(dead_code)]
    pub fn create_wallet_from_private_key(&self, private_key: &str) -> Result<Keypair, AppError> {
        let secret_key = crate::utils::base58_decode(private_key)?;
        if secret_key.len() != 64 {
            return Err(AppError::WalletError("私钥长度不正确".to_string()));
        }

        let keypair = Keypair::try_from(&secret_key[..])
            .map_err(|e| AppError::WalletError(format!("无效的私钥: {}", e)))?;

        Ok(keypair)
    }

    // 获取钱包余额
    #[allow(dead_code)]
    pub async fn get_wallet_balance(&self, public_key: &Pubkey) -> Result<f64, AppError> {
        let balance = self.client.get_balance(public_key)?;
        Ok(balance as f64 / 1_000_000_000.0) // lamports to SOL
    }

    // 获取代币余额
    #[allow(dead_code)]
    pub async fn get_token_balance(
        &self,
        wallet_pubkey: &Pubkey,
        token_mint: &Pubkey,
    ) -> Result<f64, AppError> {
        let token_account = get_associated_token_address(wallet_pubkey, token_mint);

        let account_data = self.client.get_account_data(&token_account)?;
        let token_account = TokenAccount::unpack(&account_data)
            .map_err(|e| AppError::SolanaError(format!("代币账户解析失败: {}", e)))?;

        Ok(token_account.amount as f64 / 1_000_000.0) // 假设6位小数
    }

    // 发送SOL
    #[allow(dead_code)]
    #[allow(deprecated)]
    pub async fn send_sol(
        &self,
        from_keypair: &Keypair,
        to_pubkey: &Pubkey,
        amount_lamports: u64,
    ) -> Result<String, AppError> {
        let recent_blockhash = self.client.get_latest_blockhash()?;

        let transaction = Transaction::new_signed_with_payer(
            &[system_instruction::transfer(
                &from_keypair.pubkey(),
                to_pubkey,
                amount_lamports,
            )],
            Some(&from_keypair.pubkey()),
            &[from_keypair],
            recent_blockhash,
        );

        let signature = self.client.send_and_confirm_transaction(&transaction)?;
        Ok(signature.to_string())
    }

    // 获取钱包信息
    #[allow(dead_code)]
    pub async fn get_wallet_info(&self, wallet_pubkey: &Pubkey) -> Result<WalletInfo, AppError> {
        let balance = self.get_wallet_balance(wallet_pubkey).await?;

        // 这里可以添加获取其他代币余额的逻辑
        let mut token_balances = std::collections::HashMap::new();

        // 示例：获取V2EX代币余额
        let v2ex_mint = Pubkey::from_str("9raUVuzeWUk53co63M4WXLWPWE4Xc6Lpn7RS9dnkpump")?;
        if let Ok(token_balance) = self.get_token_balance(wallet_pubkey, &v2ex_mint).await {
            token_balances.insert("V2EX".to_string(), token_balance);
        }

        Ok(WalletInfo {
            public_key: wallet_pubkey.to_string(),
            balance,
            token_balances,
        })
    }

    // 验证地址
    #[allow(dead_code)]
    pub fn validate_address(&self, address: &str) -> bool {
        address.parse::<Pubkey>().is_ok()
    }
}

use std::str::FromStr;
