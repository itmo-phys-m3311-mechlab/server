use log::{debug, info};

use crate::ctrlc::CtrlC;

mod config;
mod ctrlc;
mod server;
mod web;

#[tokio::main]
async fn main() {
    // config
    let config = "./config.yml";
    let config = tokio::fs::read(config).await.expect("Couldn't read config");
    let config: config::Config = serde_saphyr::from_slice(&config).expect("Couldn't parse config");

    // logger
    let mut builder = env_logger::builder();
    builder.filter_level(config.log.level);
    for (module, level) in config.log.levels.iter().flatten() {
        builder.filter_module(module, *level);
    }
    builder.init();
    defmt2log::init_from_current_exe();
    debug!("Logger set up");
    debug!("Config is {:?}", config);

    let ctrl_c = CtrlC::new();

    // server
    let Some(server) = server::init(&config, ctrl_c.clone()).await else {
        return;
    };
    info!("Server ready");

    tokio::spawn(web::server(config.web, server));

    // done
    ctrl_c.wait().await;
    info!("Shutting down...");
}
