use std::ops::{Deref, DerefMut};

use common_server::{ConnectionStatus, ServerHandle};

pub struct NewManager;

impl common_server::ConnectionManagerNew for NewManager {
    type Output<H: ServerHandle> = ConnectionManager<H>;

    fn new<H: ServerHandle>(self) -> Self::Output<H> {
        ConnectionManager::new()
    }
}

pub struct ConnectionManager<H: ServerHandle> {
    pub mechanic_rail: mechanic_rail_server::ConnectionManager<H>,
}

impl<H: ServerHandle> ConnectionManager<H> {
    pub fn new() -> Self {
        Self {
            mechanic_rail: mechanic_rail_server::ConnectionManager::new(),
        }
    }
}

#[derive(Debug, defmt::Format)]
#[allow(unused)]
pub enum NewError {
    UnknownKind(u32),
    MechanicRail(mechanic_rail_server::NewError),
}

impl<H: ServerHandle> common_server::ConnectionManager<H> for ConnectionManager<H> {
    type Error = NewError;
    type Output = Connection<H>;

    async fn acquire(
        &self,
        id: u32,
        kind: u32,
        status: ConnectionStatus<H>,
    ) -> Result<Self::Output, Self::Error> {
        match kind {
            mechanic_rail_server::KIND => self
                .mechanic_rail
                .acquire(id, status)
                .await
                .map(Connection::MechanicRail)
                .map_err(NewError::MechanicRail),
            _ => Err(NewError::UnknownKind(kind)),
        }
    }

    async fn release(&self, id: u32, stale: Self::Output) {
        match stale {
            Connection::MechanicRail(stale) => self.mechanic_rail.release(id, stale).await,
        }
    }
}

pub enum Connection<H: ServerHandle> {
    MechanicRail(mechanic_rail_server::Connection<H>),
}

#[derive(Debug, defmt::Format)]
pub enum TakeError {
    MechanicRail(mechanic_rail_server::TakeError),
}

impl<H: ServerHandle> common_server::Connection<H> for Connection<H> {
    type TakeError = TakeError;

    async fn status(&self) -> impl Deref<Target = ConnectionStatus<H>> {
        match self {
            Connection::MechanicRail(this) => this.status().await,
        }
    }

    async fn status_mut(&mut self) -> impl DerefMut<Target = ConnectionStatus<H>> {
        match self {
            Connection::MechanicRail(this) => this.status_mut().await,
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
