use clap::Parser;
use std::{sync::Arc, time::Duration};
use tabled::{Table, Tabled, settings::Style};

use crate::{
    config::Config,
    endpoints::{Endpoint, discord::DiscordEndpoint, osc::OscEndpoint},
    player::Player,
};

mod config;
mod endpoints;
mod player;
mod utils;

#[derive(Parser)]
struct Args {
    #[command(subcommand)]
    subcommands: Commands,
}

#[derive(clap::Subcommand, Clone)]
enum Commands {
    List,
    Serve,
}

#[derive(Tabled)]
struct TableEntry {
    name: String,
    id: String,
    whitelisted: char,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let config = Arc::new(Config::get_config()?);

    match args.subcommands {
        Commands::List => {
            let players = Player::get_all().await?;
            let mut data = Vec::new();
            for player in players {
                let is_whitelisted = config.players.contains(&player.get_id().await?);

                data.push(TableEntry {
                    name: player.get_name().await?,
                    id: player.get_id().await?,
                    whitelisted: if is_whitelisted { '✅' } else { '❌' },
                });
            }

            let table = Table::new(data).with(Style::psql()).to_string();
            println!("{table}");

            Ok(())
        }
        Commands::Serve => {
            let discord_endpoint = DiscordEndpoint::new(config.clone()).await?;
            let osc_endpoint = OscEndpoint::new(config.clone()).await?;

            loop {
                let all_players = Player::get_all().await?;
                let mut players = Vec::new();
                for player in all_players {
                    if !config.players.contains(&player.get_id().await?) {
                        continue;
                    }
                    if !player.is_playing().await? {
                        continue;
                    }

                    players.push(player);
                }

                if let Some(player) = players.first() {
                    discord_endpoint.push(player).await?;
                    osc_endpoint.push(player).await?;
                }

                tokio::time::sleep(Duration::from_millis(250)).await;
            }
        }
    }
}
