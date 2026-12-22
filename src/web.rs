use std::sync::Arc;

use axum::{
    Json, Router,
    http::StatusCode,
    routing::{get, post},
};
use serde::Serialize;
use tower_http::services::ServeDir;

use crate::{config::WebConfig, server::Server};

pub async fn server(config: WebConfig, server: Arc<Server>) {
    let app = Router::new()
        .nest(&config.api_prefix, api_router(server))
        .nest_service("/", ServeDir::new(config.web_root));

    let listener = tokio::net::TcpListener::bind(config.endpoint)
        .await
        .unwrap();
    axum::serve(listener, app).await.unwrap();
}

fn api_router(server: Arc<Server>) -> Router {
    let start = server.clone();
    let stop = server.clone();
    let data = server.clone();
    Router::new()
        .route(
            "/start",
            post(async move || {
                let connections = start.manager.mechanic_rail.connections().await;
                let Some(x) = connections.first_key_value() else {
                    return StatusCode::INTERNAL_SERVER_ERROR;
                };
                x.1.set_collect(true).await.unwrap();
                StatusCode::OK
            }),
        )
        .route(
            "/stop",
            post(async move || {
                let connections = stop.manager.mechanic_rail.connections().await;
                let Some(x) = connections.first_key_value() else {
                    return StatusCode::INTERNAL_SERVER_ERROR;
                };
                x.1.set_collect(false).await.unwrap();
                StatusCode::OK
            }),
        )
        .route(
            "/data",
            get(async move || {
                let connections = data.manager.mechanic_rail.connections().await;
                let Some(x) = connections.first_key_value() else {
                    return (StatusCode::INTERNAL_SERVER_ERROR, Json(Vec::new()));
                };
                let mut data = x.1.data();
                let updates = std::mem::replace(&mut data.updates, Vec::new());
                let Some(settings) = data.settings.as_ref() else {
                    return (StatusCode::INTERNAL_SERVER_ERROR, Json(Vec::new()));
                };

                let mut reply = Vec::<DataEntry>::new();
                for update in updates {
                    let Some(info) = settings
                        .sensors
                        .iter()
                        .find(|s| s.object == update.sensor.get() as u8)
                    else {
                        continue;
                    };
                    reply.push(DataEntry {
                        delta: update.time_delta.get() as f64 / settings.frequency.get() as f64,
                        object: info.object,
                        position: info.position.get() as f64 / 1_000_000.0,
                    });
                }

                (StatusCode::OK, Json(reply))
            }),
        )
}

#[derive(Serialize)]
pub struct DataEntry {
    pub delta: f64,
    pub object: u8,
    pub position: f64,
}
