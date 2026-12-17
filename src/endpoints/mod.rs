use std::{io, sync::Arc};

use crate::{
    config::Config,
    endpoints::{discord::DiscordEndpoint, osc::OscEndpoint},
    player::Player,
};

pub mod discord;
pub mod osc;

pub trait Endpoint: std::marker::Sized {
    async fn new(config: Arc<Config>) -> io::Result<Self>;
    async fn push(&self, player: &Player) -> Result<(), Box<dyn std::error::Error>>;
}

/// Basic endpoint multiplexer
pub struct AllEndpoints {
    discord: Option<DiscordEndpoint>,
    osc: Option<OscEndpoint>,
}

impl Endpoint for AllEndpoints {
    async fn new(config: Arc<Config>) -> io::Result<Self> {
        let discord = if config.discord.enabled {
            Some(DiscordEndpoint::new(config.clone()).await?)
        } else {
            None
        };
        let osc = if config.osc.enabled {
            Some(OscEndpoint::new(config).await?)
        } else {
            None
        };

        Ok(Self { discord, osc })
    }

    async fn push(&self, player: &Player<'_>) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(discord) = &self.discord {
            discord.push(player).await?;
        }

        if let Some(osc) = &self.osc {
            osc.push(player).await?;
        }

        Ok(())
    }
}
