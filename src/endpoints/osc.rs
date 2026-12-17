use rosc::{OscMessage, OscPacket, OscType};
use std::{
    io,
    net::{Ipv4Addr, SocketAddrV4},
    sync::Arc,
};
use tokio::net::UdpSocket;

use crate::{config::Config, endpoints::Endpoint, player::Player, utils::format_str};

pub struct OscEndpoint {
    socket: UdpSocket,
    config: Arc<Config>,
}

impl Endpoint for OscEndpoint {
    async fn new(config: Arc<Config>) -> io::Result<Self> {
        let socket = UdpSocket::bind("127.0.0.1:0").await?;
        let addr = SocketAddrV4::new(Ipv4Addr::LOCALHOST, config.osc.port);
        socket.connect(addr).await?;
        Ok(OscEndpoint { socket, config })
    }

    async fn push(&self, player: &Player<'_>) -> Result<(), Box<dyn std::error::Error>> {
        let vrc_string = format_str(
            self.config.osc.template.clone(),
            &player.get_metadata().await?,
        );

        let packet = OscPacket::Message(OscMessage {
            addr: "/chatbox/input".into(),
            args: vec![
                OscType::String(vrc_string),
                OscType::Bool(true),
                OscType::Bool(false),
            ],
        });

        let encoded = rosc::encoder::encode(&packet)?;

        let _ = self.socket.send(&encoded).await;

        Ok(())
    }
}
