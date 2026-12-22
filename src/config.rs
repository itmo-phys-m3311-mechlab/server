use std::{collections::HashMap, net::{Ipv4Addr, SocketAddr}, path::Path, time::Duration};

use serde::Deserialize;

/// Static configuarion of the server.
#[derive(Deserialize, Debug)]
pub struct Config {
    /// Device network configuration.
    pub device: DeviceConfig,
    /// Logging configuration.
    pub log: LogConfig,
    /// Web configuraion.
    pub web: WebConfig,
}

#[derive(Deserialize, Debug)]
pub struct DeviceConfig {
    /// Packet encryption key.
    #[serde(with = "hex::serde")]
    pub key: [u8; 32],
    /// Port to communicate with.
    pub port: u16,
    /// Interval between disvover packets.
    #[serde(with = "humantime_serde")]
    pub interval: Duration,
}

#[derive(Deserialize, Debug)]
pub struct LogConfig {
    /// Default logging level.
    pub level: log::LevelFilter,
    /// Logging levels for specific modules.
    pub levels: Option<HashMap<Box<str>, log::LevelFilter>>,
}

#[derive(Deserialize, Debug)]
pub struct WebConfig {
    /// Prefix to API requests.
    pub api_prefix: Box<str>,
    /// Path to web catalogue.
    pub web_root: Box<Path>,
    /// Endpoint to listen web requests on.
    pub endpoint: SocketAddr,
}
