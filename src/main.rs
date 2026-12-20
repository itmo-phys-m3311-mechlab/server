use log::{debug, info};

use crate::ctrlc::CtrlC;

mod server;
mod config;
mod ctrlc;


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
    debug!(target: "main", "Logger set up");
    debug!(target: "main", "Config is {:?}", config);

    let ctrl_c = CtrlC::new();

    // server
    let Some(server) = server::init(&config, ctrl_c.clone()).await else {
        return;
    };
    info!(target: "main", "Server ready");

    // done
    ctrl_c.wait().await;
    info!(target: "main", "Shutting down...");
}
