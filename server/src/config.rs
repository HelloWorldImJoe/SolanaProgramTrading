use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
#[allow(dead_code)]
pub struct Config {
    pub server: ServerConfig,
    pub solana: SolanaConfig,
    pub phantom: PhantomConfig,
    pub jupiter: JupiterConfig,
}

#[derive(Debug, Deserialize, Clone)]
#[allow(dead_code)]
pub struct ServerConfig {
    pub port: u16,
    pub host: String,
}

#[derive(Debug, Deserialize, Clone)]
#[allow(dead_code)]
pub struct SolanaConfig {
    pub rpc_url: String,
    pub commitment: String,
}

#[derive(Debug, Deserialize, Clone)]
#[allow(dead_code)]
pub struct PhantomConfig {
    pub api_url: String,
}

#[derive(Debug, Deserialize, Clone)]
#[allow(dead_code)]
pub struct JupiterConfig {
    pub quote_api: String,
    pub swap_api: String,
}

impl Config {
    pub fn load() -> Result<Self, config::ConfigError> {
        let config_dir = std::env::current_dir().unwrap().join("config");
        
        let config = config::Config::builder()
            .add_source(config::File::from(config_dir.join("default.toml")).required(false))
            .add_source(config::File::from(config_dir.join("local.toml")).required(false))
            .add_source(config::Environment::with_prefix("APP"))
            .build()?;

        config.try_deserialize()
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            server: ServerConfig {
                port: 3000,
                host: "127.0.0.1".to_string(),
            },
            solana: SolanaConfig {
                rpc_url: "https://solana-rpc.publicnode.com".to_string(),
                commitment: "confirmed".to_string(),
            },
            phantom: PhantomConfig {
                api_url: "https://api.phantom.app".to_string(),
            },
            jupiter: JupiterConfig {
                quote_api: "https://quote-api.jup.ag/v6/quote".to_string(),
                swap_api: "https://quote-api.jup.ag/v6/swap".to_string(),
            },
        }
    }
}
