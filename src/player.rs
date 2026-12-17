use std::collections::HashMap;
use zbus::{Connection, OwnedVariant, Proxy, fdo::DBusProxy, names::OwnedBusName};

#[derive(Debug)]
pub struct Player<'a> {
    name: OwnedBusName,
    base_proxy: Proxy<'a>,
    player_proxy: Proxy<'a>,
}

impl Player<'_> {
    pub async fn get_name(&self) -> zbus::Result<String> {
        self.base_proxy.get_property("Identity").await
    }

    pub async fn get_id(&self) -> zbus::Result<String> {
        self.base_proxy.get_property("DesktopEntry").await
    }

    pub async fn get_position(&self) -> zbus::Result<i64> {
        Ok(self.player_proxy.get_property::<i64>("Position").await? / 1000)
    }

    pub async fn is_playing(&self) -> zbus::Result<bool> {
        Ok(self
            .player_proxy
            .get_property::<String>("PlaybackStatus")
            .await?
            == "Playing")
    }

    pub async fn get_all<'a>() -> zbus::Result<Vec<Player<'a>>> {
        let conn = zbus::Connection::session().await?;

        let mut players = Vec::new();

        for name in get_player_names(&conn).await? {
            let base_proxy = Proxy::new(
                &conn,
                name.clone(),
                "/org/mpris/MediaPlayer2",
                "org.mpris.MediaPlayer2",
            )
            .await?;
            let player_proxy = Proxy::new(
                &conn,
                name.clone(),
                "/org/mpris/MediaPlayer2",
                "org.mpris.MediaPlayer2.Player",
            )
            .await?;

            players.push(Player {
                name,
                base_proxy,
                player_proxy,
            });
        }

        Ok(players)
    }

    pub async fn get_metadata(&self) -> zbus::Result<Metadata> {
        let raw = self
            .player_proxy
            .get_property::<HashMap<String, OwnedVariant>>("Metadata")
            .await?;

        Ok(Metadata::from(raw))
    }
}

pub struct Metadata {
    pub title: Option<String>,
    pub album: Option<String>,
    pub art_url: Option<String>,
    // TODO: This should also be borrowed
    pub artist: Option<Vec<String>>,
    pub length: Option<u64>,
    pub url: Option<String>,
}

impl From<HashMap<String, OwnedVariant>> for Metadata {
    fn from(mut value: HashMap<String, OwnedVariant>) -> Self {
        Metadata {
            title: value.remove("xesam:title").and_then(|r| r.try_into().ok()),
            album: value.remove("xesam:album").and_then(|r| r.try_into().ok()),
            art_url: value.remove("mpris:artUrl").and_then(|r| r.try_into().ok()),
            artist: value
                .get("xesam:artist")
                .and_then(|r| Vec::<String>::try_from(r.clone()).ok()),
            length: value
                .get("xesam:length")
                .and_then(|r| r.try_into().ok())
                .map(|r: u64| r / 1000),
            url: value.remove("xesam:url").and_then(|r| r.try_into().ok()),
        }
    }
}

async fn get_player_names(conn: &Connection) -> zbus::Result<Vec<OwnedBusName>> {
    let dbus = DBusProxy::new(conn).await?;
    let mut players = Vec::new();

    for name in dbus.list_names().await? {
        if name.starts_with("org.mpris.MediaPlayer2.") {
            players.push(name);
        }
    }

    Ok(players)
}
