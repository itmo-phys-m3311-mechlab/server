use log::{debug, info};

use crate::ctrlc::CtrlC;

mod config;
mod ctrlc;
mod server;
mod web;

#[cfg(not(target_os = "linux"))]
mod discard_defmt {
    #[defmt::global_logger]
    struct Logger;
    defmt::timestamp!("");

    // SAFETY: The logger discards all frames and has no shared state.
    unsafe impl defmt::Logger for Logger {
        fn acquire() {}
        unsafe fn flush() {}
        unsafe fn release() {}
        unsafe fn write(_: &[u8]) {}
    }
}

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
    #[cfg(target_os = "linux")]
    defmt2log::init_from_current_exe();
    debug!("Logger set up");
    debug!("Config is {:?}", config);

    let ctrl_c = CtrlC::new();

    // server
    let Some(server) = server::init(&config, ctrl_c.clone()).await else {
        return;
    };
    tokio::select! {
        _ = web::server(config.web, server) => (),
        _ = ctrl_c.wait() => (),
    }
    info!("Shutting down...");
}
