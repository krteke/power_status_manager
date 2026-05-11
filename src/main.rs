use std::{
    sync::mpsc::{self, RecvTimeoutError},
    thread,
};

use crate::{configs::watch_config_file, logging::init_tracing, service::Service};

mod battery;
mod configs;
mod kdl;
mod logging;
mod service;
mod utils;

pub enum Event {
    ConfigChanged,
}

fn main() {
    init_tracing().expect("Failed to initialize tracing");

    let config = configs::load_config().expect("Failed to load config");
    tracing::debug!("{:#?}", config);
    let mut service = Service::new(config);

    let (tx, rx) = mpsc::channel::<Event>();
    let tx_clone = tx.clone();

    thread::spawn(move || {
        if let Err(e) = watch_config_file(tx_clone) {
            tracing::error!("{}", e);
        };
    });

    loop {
        let timeout = service.next_wait_duration();

        match rx.recv_timeout(timeout) {
            Ok(Event::ConfigChanged) => {
                if let Err(e) = service.reload_config() {
                    tracing::error!("{}", e);
                } else {
                    service.clear_pending_status();
                }

                if let Err(e) = service.scan_and_try_apply() {
                    tracing::error!("{}", e);
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                tracing::debug!("timeout, scanning and trying to apply");

                if let Err(e) = service.scan_and_try_apply() {
                    tracing::error!("{}", e);
                }
            }
            Err(e) => {
                tracing::error!("{}", e);
            }
        }
    }
}
