//      for endpoint in &endpoints {
//        match endpoint {
//          Endpoint::Discord(_) => (),
//        Endpoint::Vrchat(socket) => {
//    }
//  }

//tokio::time::sleep(Duration::from_millis(250)).await;

use std::{io, sync::Arc};

use crate::{config::Config, player::Player};

pub mod discord;
pub mod osc;
/*
async fn get_endpoints() -> io::Result<Vec<Endpoint>> {
    let mut endpoints = Vec::new();

    let generic_discord_path =
        PathBuf::from(std::env::var("XDG_RUNTIME_DIR").unwrap()).join("discord-ipc-0");
    let flatpak_discord_path = PathBuf::from(std::env::var("XDG_RUNTIME_DIR").unwrap())
        .join("app/com.discordapp.Discord/discord-ipc-0");

    if generic_discord_path.exists() {
        println!("Found endpoint with name: discord");
        endpoints.push(Endpoint::Discord(
            SocketAddr::from_pathname(generic_discord_path).unwrap(),
        ));
    }
    if flatpak_discord_path.exists() {
        println!("Found endpoint with name: flatpak-discord");
        endpoints.push(Endpoint::Discord(
            SocketAddr::from_pathname(flatpak_discord_path).unwrap(),
        ));
    }

    let udp_socket = UdpSocket::bind("127.0.0.1:0").await?;
    udp_socket.connect("127.0.0.1:9000").await?;
    endpoints.push(Endpoint::Vrchat(udp_socket));

    Ok(endpoints)
}
*/
pub trait Endpoint: std::marker::Sized {
    async fn new(config: Arc<Config>) -> io::Result<Self>;
    async fn push(&self, player: &Player) -> Result<(), Box<dyn std::error::Error>>;
}
