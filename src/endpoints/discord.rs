use rand::{RngExt, distr::Alphanumeric};
use std::{
    env::{temp_dir, var_os},
    io,
    path::PathBuf,
    process::id,
    sync::Arc,
    time::{Duration, SystemTime},
};
use tokio::{fs, net::UnixStream, sync::Mutex};

use crate::{config::Config, endpoints::Endpoint, player::Player, utils::format_str};

pub struct DiscordEndpoint {
    socket: Mutex<Option<UnixStream>>,
    config: Arc<Config>,
}
impl Endpoint for DiscordEndpoint {
    async fn new(config: Arc<Config>) -> io::Result<Self> {
        Ok(Self {
            socket: Mutex::new(None),
            config: config.clone(),
        })
    }

    async fn push(&self, player: &Player<'_>) -> Result<(), Box<dyn std::error::Error>> {
        let metadata = player.get_metadata().await?;
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .expect("Before 1970? check your system time")
            .as_millis() as u64;
        let position = player.get_position().await? as u64;

        let nonce = (0..16)
            .map(|_| rand::rng().sample(Alphanumeric) as char)
            .collect::<String>();
        let payload = DiscordRpcSetActivity {
            cmd: "SET_ACTIVITY".to_string(),
            nonce,
            args: DiscordRpcSetActivityArgs {
                pid: id(),
                activity: Activity {
                    r#type: 2,
                    state: format_str(self.config.discord.state.clone(), &metadata),
                    state_url: metadata.url.clone(),
                    details: format_str(self.config.discord.details.clone(), &metadata),
                    timestamps: Timestamps {
                        start: now - position,
                        end: metadata.length.map(|l| l + now - position),
                    },
                    assets: Assets {
                        large_image: metadata.art_url,
                        large_text: metadata.album,
                    },
                },
            },
        };
        let request = construct_ipc_request(1, &serde_json::to_string(&payload)?);

        // If a thread panics, we'd want to propogate that error and panic ourselves.
        let mut maybe_socket = self.socket.lock().await;
        if let Some(socket) = maybe_socket.as_ref()
            && socket.try_write(&request).is_ok()
        {
            Ok(())
        } else {
            *maybe_socket = connect(&self.config).await?;
            Ok(())
        }
    }
}

/// Returns `None` if no discord client is running
async fn connect(config: &Config) -> io::Result<Option<UnixStream>> {
    // Get paths to check
    let mut paths: Vec<PathBuf> = Vec::new();

    if let Some(xdg_runtime_dir) = var_os("XDG_RUNTIME_DIR") {
        paths.push(xdg_runtime_dir.clone().into());
        paths.push(PathBuf::from(&xdg_runtime_dir).join(".flatpak/com.discordapp.Discord/xdg-run"));
        paths.push(PathBuf::from(xdg_runtime_dir).join(".flatpak/dev.vencord.Vesktop/xdg-run"));
    }
    paths.push(temp_dir());

    // Check paths for discord-ipc
    let mut path = None;

    for parent_dir in paths {
        if let Ok(mut read_dir) = fs::read_dir(parent_dir).await {
            while let Some(this_path) = read_dir.next_entry().await? {
                if this_path
                    .file_name()
                    .as_encoded_bytes()
                    .starts_with(b"discord-ipc")
                {
                    path = Some(this_path.path())
                }
            }
        };
    }

    // Connect
    if let Some(path) = path {
        let socket = UnixStream::connect(path).await?;
        socket.writable().await?;

        let payload = DiscordRpcHandshake {
            v: 1,
            client_id: config.discord.client_id.clone(),
        };
        let payload_raw = serde_json::to_string(&payload)?;
        let request = construct_ipc_request(0, &payload_raw);
        socket.try_write(&request)?;

        Ok(Some(socket))
    } else {
        Ok(None)
    }
}

fn construct_ipc_request(opcode: u32, payload: &str) -> Vec<u8> {
    let mut request = Vec::new();
    // opcode
    request.extend_from_slice(&u32::to_le_bytes(opcode));
    // len
    request.extend_from_slice(&u32::to_le_bytes(payload.len() as u32));
    // add payload
    request.extend_from_slice(payload.as_bytes());

    request
}

#[derive(serde::Serialize)]
struct DiscordRpcHandshake {
    v: u16,
    client_id: String,
}

#[derive(serde::Serialize)]
struct DiscordRpcSetActivity {
    // Should be "SET_ACTIVITY"
    cmd: String,
    args: DiscordRpcSetActivityArgs,
    nonce: String,
}

#[derive(serde::Serialize)]
struct DiscordRpcSetActivityArgs {
    pid: u32,
    activity: Activity,
}

#[derive(serde::Serialize)]
struct Activity {
    // Should be set to 2 (Listening)
    r#type: u8,
    state: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    state_url: Option<String>,
    details: String,
    timestamps: Timestamps,
    assets: Assets,
}

#[derive(serde::Serialize)]
struct Timestamps {
    start: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    end: Option<u64>,
}

#[derive(serde::Serialize)]
struct Assets {
    #[serde(skip_serializing_if = "Option::is_none")]
    large_image: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    large_text: Option<String>,
}
