use std::{
    net::{SocketAddr, SocketAddrV4},
    sync::Arc,
    time::Duration,
};

use log::{debug, error, warn};
use tokio::net::UdpSocket;

use crate::{config, ctrlc::CtrlC};

// implementation of traits from `common` crate
mod cipher;
mod connection;
mod socket;
// alias to these implementations
pub type Server = common_server::Server<
    connection::NewConnection,
    socket::UdpSocket,
    cipher::Aes256,
    cipher::Crc,
    fn() -> cipher::Crc,
>;

pub async fn init(config: &config::Config, cancel: CtrlC) -> Option<Arc<Server>> {
    let config::DeviceConfig {
        key,
        socket,
        interval,
    } = config.device;

    let recv = match UdpSocket::bind(socket).await {
        Ok(ok) => ok,
        Err(e) => {
            error!(target: "server", "Could not bind to device network: {}", e);
            return None;
        }
    };
    if let Err(e) = recv.set_broadcast(true) {
        error!(target: "server", "Network does not support broadcast: {}", e);
        return None;
    }

    let server = Arc::new(Server::new(
        socket::UdpSocket(recv),
        connection::NewConnection,
        cipher::Aes256::new(key),
        || cipher::Crc::CRC,
    ));

    discover(server.clone(), cancel.clone(), interval);
    listen(server.clone(), cancel.clone(), socket);

    Some(server)
}

fn discover(server: Arc<Server>, cancel: CtrlC, interval: Duration) {
    tokio::spawn(async move {
        loop {
            let discover = async {
                debug!(target: "server::discover", "Sending a discovery");
                if let Err(e) = server.discover().await {
                    warn!(target: "server::discover", "Couldn't send a discovery: {e}");
                }
            };
            tokio::select! {
                _ = cancel.wait() => break,
                _ = async { tokio::join!(discover, tokio::time::sleep(interval)); } => (),
            }
        }
    });
}

fn listen(server: Arc<Server>, cancel: CtrlC, socket: SocketAddrV4) {
    tokio::spawn(async move {
        // MTU is usually around 1500, so 4096 is more than enough
        let mut buf = Box::new([0; 4096]);
        loop {
            let recv = tokio::select! {
                recv = server.send.0.recv_from(buf.as_mut_slice()) => recv,
                _ = cancel.wait() => break,
            };
            let (len, from) = match recv {
                Ok((len, SocketAddr::V4(from))) => (len, from),
                Ok((_, _)) => panic!("Non-V4 source on V4 socket"),
                Err(e) => {
                    warn!(target: "server::listen", "Couldn't read packet: {e}");
                    continue;
                }
            };
            if from.ip() == socket.ip() {
                // don't handle our own packets
                continue;
            }
            if let Err(e) = server.take(*from.ip(), &mut buf[..len]).await {
                warn!(target: "server::listen", "Couldn't take packet: {e:?}")
            };
        }
    });
}
