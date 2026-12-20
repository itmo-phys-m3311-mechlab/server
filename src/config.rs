use std::{collections::HashMap, net::SocketAddrV4, time::Duration};

use serde::Deserialize;

/// Static configuarion of the server.
#[derive(Deserialize, Debug)]
pub struct Config {
    /// Device network configuration.
    pub device: DeviceConfig,
    /// Logging configuration.
    pub log: LogConfig,
}

#[derive(Deserialize, Debug)]
pub struct DeviceConfig {
    /// Packet encryption key.
    #[serde(with = "hex::serde")]
    pub key: [u8; 32],
    /// Endpoint to listen for devices. Port is also used to send data back.
    pub socket: SocketAddrV4,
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
