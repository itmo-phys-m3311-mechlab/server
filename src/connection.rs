use std::ops::{Deref, DerefMut};

use common_server::{Connection, ConnectionStatus, NewConnection, ServerHandle};

pub struct MyConnection<H> {
    status: ConnectionStatus<H>,
}

impl<H: ServerHandle> Connection<H> for MyConnection<H> {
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

pub struct MyNewConnection {}

impl NewConnection for MyNewConnection {
    type Error = ();

    type Output<H: ServerHandle> = MyConnection<H>;

    fn new<H: ServerHandle>(
        kind: u32,
        status: ConnectionStatus<H>,
    ) -> Result<Self::Output<H>, Self::Error> {
        println!("New connection of type {kind}");
        Ok(MyConnection { status })
    }
}
