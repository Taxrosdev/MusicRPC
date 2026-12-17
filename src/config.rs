// Created by Taxrosdev
pub const DEFAULT_CLIENT_ID: &str = "1582977818390831207";

use std::{env::var_os, fs, io, path::PathBuf};
#[derive(serde::Deserialize, serde::Serialize)]
pub struct Config {
    pub discord: DiscordConfig,
    pub osc: OscConfig,
    pub players: Vec<String>,
}

impl Config {
    fn path() -> PathBuf {
        let config_dir = if let Some(config_path) = var_os("XDG_CONFIG_HOME") {
            PathBuf::from(config_path)
        } else {
            std::env::home_dir()
                .expect("could not get home directory")
                .join(".config")
        };

        config_dir.join("musicrpc")
    }

    pub fn get_config() -> io::Result<Config> {
        let config_path = Config::path();
        if !fs::exists(&config_path)? {
            let config = Config {
                discord: DiscordConfig {
                    enabled: true,
                    client_id: DEFAULT_CLIENT_ID.to_string(),
                    state: "%T".to_string(),
                    details: "%A".to_string(),
                },
                osc: OscConfig {
                    enabled: false,
                    port: 9000,
                    template: "🎵%T by %A".to_string(),
                },
                players: vec!["spotify".to_string(), "dev.atunex.Deezer".to_string()],
            };
            fs::write(
                &config_path,
                toml::to_string_pretty(&config).expect("config error"),
            )?;
        }

        let raw = fs::read_to_string(config_path)?;
        Ok(toml::from_str(&raw).expect("config error"))
    }
}

#[derive(serde::Deserialize, serde::Serialize)]
pub struct DiscordConfig {
    pub enabled: bool,
    pub client_id: String,
    pub state: String,
    pub details: String,
}

#[derive(serde::Deserialize, serde::Serialize)]
pub struct OscConfig {
    pub enabled: bool,
    pub port: u16,
    pub template: String,
}
