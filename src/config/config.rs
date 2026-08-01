use log::{error, warn};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::fs;

use crate::config::error::ConfigError;

#[derive(Clone, Serialize, Deserialize)]
pub struct SentinelConfig {
    pub natpmpc_call_tcp: String,
    pub natpmpc_call_udp: String,
    pub natpmpc_path: String,
    pub version: String,
}

impl SentinelConfig {
    pub fn load_or_default() -> Result<Self, ConfigError>  {
        Self::load().or_else(|e| {
            error!("Failed to load config: {}", e);
            match e {
                // don't overwrite config on deserialization errors.
                ConfigError::Deserialization(_) => {
                    Err(e)
                },
                _ => {
                    warn!("Auto-generating new config.");
                    Self::auto_default()
                },
            }
        })
    }
    fn load() -> Result<Self, ConfigError> {
        let config = Self::load_config()?;
        Self::check_version(&config.version)?;
        Ok(config)
    }
    fn auto_default() -> Result<Self, ConfigError> {
        let natpmpc_call_tcp = "-a 1 0 tcp 60 -g 10.0.0.1".to_string();
        let natpmpc_call_udp = "-a 1 0 udp 60 -g 10.0.0.1".to_string();
        let natpmpc_path = "/usr/bin/natpmpc".to_string();
        let version = env!("CARGO_PKG_VERSION").to_string();

        let config = SentinelConfig {
            natpmpc_call_tcp,
            natpmpc_call_udp,
            natpmpc_path,
            version,
        };

        config.save_config()?;

        Ok(config)
    }
}
//
// io
//
impl SentinelConfig {
    fn config_path() -> Result<PathBuf, ConfigError> {
        let home = std::env::var("HOME")
            .map_err(|e| ConfigError::OpenUserDir(e))?;

        Ok(PathBuf::from(home)
            .join(".config")
            .join("sentinel")
            .join("config.toml"))
    }

    fn load_config() -> Result<SentinelConfig, ConfigError> {
        Self::config_path()
            .and_then(|path| {
                fs::read_to_string(&path)
                    .map_err(|e| ConfigError::FileRead(e))
            })
        .and_then(|contents| {
            toml::from_str::<SentinelConfig>(&contents)
                .map_err(|e| ConfigError::Deserialization(e))
        })
    }

    fn save_config(&self) -> Result<(), ConfigError> {
        let path = Self::config_path()?;

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| ConfigError::CreateConfigDir(e))?;
        }

        let contents = toml::to_string_pretty(self)
            .map_err(|e| ConfigError::Serialization(e))?;

        fs::write(&path, contents)
            .map_err(|e| ConfigError::FileWrite(e))
    }
}
//
// validation
//
impl SentinelConfig {
    fn check_version(version: &str) -> Result<(), ConfigError> {
        if version != env!("CARGO_PKG_VERSION") {
            return Err(
                ConfigError::OutdatedConfig(
                    format!("Expected: {}, found: {}", env!("CARGO_PKG_VERSION"), version)
                )
            )
        }
        Ok(())
    }
}
