use std::{process::exit, sync::OnceLock};

use log::error;
use ratatui;
use tokio::{runtime::Runtime, sync::mpsc::unbounded_channel};

use crate::{
    app::{
        app::App,
    }, 
    config::config::SentinelConfig,
    coordinator::{
        coord::SentinelCoordinator,
        data::Message
    },
    natpmpc::worker
};

mod app;
mod config;
mod coordinator;
mod natpmpc;
mod socket;

fn runtime() -> &'static Runtime {
    static RUNTIME: OnceLock<Runtime> = OnceLock::new();
    RUNTIME.get_or_init(|| Runtime::new().expect("Setting up tokio runtime must succeed."))
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let file = std::fs::File::create("sentinel.log").unwrap();
    env_logger::Builder::from_env(env_logger::Env::default()
        .default_filter_or("sentinel=debug"))
        .target(env_logger::Target::Pipe(Box::new(file)))
        .init();

    let Ok(config) = SentinelConfig::load_or_default() else {
        error!("Exiting.");
        exit(1)
    };

    // set up channels
    let (tx_app, rx_app) = unbounded_channel::<Message>();
    let (tx_nat, rx_nat) = unbounded_channel::<Message>();
    let (tx_coord, rx_coord) = unbounded_channel::<Message>();

    // coordinator
    let coord_config = config.clone();
    let coord_tx_nat = tx_nat.clone();
    runtime().spawn(async move {
        let mut coord = SentinelCoordinator::default(coord_config);
        coord.listen(
            rx_coord,
            coord_tx_nat,
            tx_app,
        ).await;
    });

    // natpmpc caller
    runtime().spawn(async move {
        worker::thread_np(rx_nat, tx_coord, config).await;
    });

    // ratatui
    let mut terminal = ratatui::init();

    let mut app = App::default();
    let app_result = app.run(&mut terminal, tx_nat, rx_app).await;

    ratatui::restore();

    app_result
}
