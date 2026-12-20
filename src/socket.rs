pub struct UdpSocket(pub tokio::net::UdpSocket);

impl common::io::TakePacket for &UdpSocket {
    type Error = std::io::Error;

    async fn take(&self, to: std::net::Ipv4Addr, data: &[u8]) -> Result<(), Self::Error> {
        let port = self.0.local_addr()?.port();
        self.0.send_to(data, (to, port)).await.map(drop)
    }
}
