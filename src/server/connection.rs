use std::ops::{Deref, DerefMut};

use common_server::{ConnectionStatus, ServerHandle};

pub enum Connection<H: ServerHandle> {
    MechanicRail(mechanic_rail_server::Connection<H>),
}

#[derive(Debug, defmt::Format)]
pub enum TakeError {
    MechanicRail(mechanic_rail_server::TakeError),
}

impl<H: ServerHandle> common_server::Connection<H> for Connection<H> {
    type TakeError = TakeError;

    fn status(&self) -> impl Deref<Target = ConnectionStatus<H>> {
        match self {
            Connection::MechanicRail(this) => this.status(),
        }
    }

    fn status_mut(&mut self) -> impl DerefMut<Target = ConnectionStatus<H>> {
        match self {
            Connection::MechanicRail(this) => this.status_mut(),
        }
    }

    async fn take(&self, kind: u32, data: &mut [u8]) -> Result<(), Self::TakeError> {
        match self {
            Connection::MechanicRail(this) => {
                this.take(kind, data).await.map_err(TakeError::MechanicRail)
            }
        }
    }
}

#[derive(Debug, defmt::Format)]
#[allow(unused)]
pub enum NewError {
    UnknownKind(u32),
    MechanicRail(mechanic_rail_server::NewError),
}

pub struct NewConnection;

impl common_server::NewConnection for NewConnection {
    type Error<H: ServerHandle> = NewError;

    type Output<H: ServerHandle> = Connection<H>;

    async fn new<H: ServerHandle>(
        &self,
        kind: u32,
        status: ConnectionStatus<H>,
    ) -> Result<Self::Output<H>, Self::Error<H>> {
        match kind {
            mechanic_rail_server::KIND => mechanic_rail_server::Connection::new(status)
                .await
                .map(Connection::MechanicRail)
                .map_err(NewError::MechanicRail),
            _ => Err(NewError::UnknownKind(kind)),
        }
    }
}
