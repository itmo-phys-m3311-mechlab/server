use std::ops::{Deref, DerefMut};

use common_server::{ConnectionStatus, ServerHandle};

pub struct Connection<H> {
    status: ConnectionStatus<H>,
}

impl<H: ServerHandle> common_server::Connection<H> for Connection<H> {
    type TakeError = ();

    fn status(&self) -> impl Deref<Target = ConnectionStatus<H>> {
        &self.status
    }

    fn status_mut(&mut self) -> impl DerefMut<Target = ConnectionStatus<H>> {
        &mut self.status
    }

    async fn take(&self, kind: u32, data: &mut [u8]) -> Result<(), Self::TakeError> {
        println!("Packet of type {kind}: {data:?}");
        Ok(())
    }
}

pub struct NewConnection;

impl common_server::NewConnection for NewConnection {
    type Error<H: ServerHandle> = ();

    type Output<H: ServerHandle> = Connection<H>;

    async fn new<H: ServerHandle>(
        &self,
        kind: u32,
        status: ConnectionStatus<H>,
    ) -> Result<Self::Output<H>, Self::Error<H>> {
        println!("New connection of type {kind}");
        Ok(Connection { status })
    }
}
