mod cipher;
mod connection;
mod socket;

#[tokio::main]
async fn main() {
    let addr = (std::net::Ipv4Addr::UNSPECIFIED, 44444);
    let socket = tokio::net::UdpSocket::bind(addr)
        .await
        .map(socket::UdpSocket)
        .unwrap();
    let _server = common_server::Server::<connection::MyNewConnection, _, _, _, _>::new(
        &socket,
        cipher::Aes256::new([0; 32]),
        || &cipher::Crc::CRC,
    );
}
