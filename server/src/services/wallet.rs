use crate::{
    error::AppError,
    models::{WalletImportRequest, WalletInfo},
    services::solana::SolanaService,
};
use solana_sdk::{
    pubkey::Pubkey,
    signature::{Keypair, Signer},
};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[allow(dead_code)]
pub struct WalletService {
    solana_service: Arc<SolanaService>,
    wallets: Arc<RwLock<HashMap<String, Keypair>>>,
}

impl WalletService {
    #[allow(dead_code)]
    pub fn new(solana_service: Arc<SolanaService>) -> Self {
        Self {
            solana_service,
            wallets: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    // 导入钱包
    #[allow(dead_code)]
    pub async fn import_wallet(
        &self,
        request: WalletImportRequest,
    ) -> Result<WalletInfo, AppError> {
        // 从私钥创建钱包
        let keypair = self
            .solana_service
            .create_wallet_from_private_key(&request.private_key)?;
        let public_key = keypair.pubkey();

        // 保存钱包到内存
        {
            let mut wallets = self.wallets.write().await;
            wallets.insert(public_key.to_string(), keypair);
        }

        // 获取钱包信息
        let wallet_info = self.solana_service.get_wallet_info(&public_key).await?;

        Ok(wallet_info)
    }

    // 获取钱包信息
    #[allow(dead_code)]
    pub async fn get_wallet_info(&self, public_key: &str) -> Result<WalletInfo, AppError> {
        let pubkey = public_key
            .parse::<Pubkey>()
            .map_err(|_| AppError::BadRequest("无效的公钥格式".to_string()))?;

        // 检查钱包是否存在
        {
            let wallets = self.wallets.read().await;
            if !wallets.contains_key(public_key) {
                return Err(AppError::WalletError("钱包未导入".to_string()));
            }
        }

        // 获取钱包信息
        let wallet_info = self.solana_service.get_wallet_info(&pubkey).await?;

        Ok(wallet_info)
    }

    // 检查钱包是否已导入
    #[allow(dead_code)]
    pub async fn is_wallet_imported(&self, public_key: &str) -> bool {
        let wallets = self.wallets.read().await;
        wallets.contains_key(public_key)
    }

    // 移除钱包
    #[allow(dead_code)]
    pub async fn remove_wallet(&self, public_key: &str) -> Result<(), AppError> {
        let mut wallets = self.wallets.write().await;

        if wallets.remove(public_key).is_some() {
            Ok(())
        } else {
            Err(AppError::WalletError("钱包不存在".to_string()))
        }
    }

    // 获取所有导入的钱包
    #[allow(dead_code)]
    pub async fn get_all_wallets(&self) -> Vec<String> {
        let wallets = self.wallets.read().await;
        wallets.keys().cloned().collect()
    }
}
