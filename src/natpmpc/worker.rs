use std::{
    thread::{self},
    time
};

use log::{debug, error};
use tokio::sync::mpsc::{
    UnboundedReceiver, UnboundedSender
};

use crate::{app::ds::ThreadMessage, config::config::SentinelConfig, natpmpc::{self, ds::NATPMPMessage, errors::NATPMPError}};

pub fn thread_np(
    mut nat_rx: UnboundedReceiver<ThreadMessage>,
    app_tx: UnboundedSender<ThreadMessage>,
    config: SentinelConfig,
) {
    // TODO: reservation interval from config
    let update_reservation_interval = 60; // seconds 
    // TODO: update interval from config
    let update_app_interval = 12; // denominator
    let mut reservation_failures = 0;
    let mut run_port_reservation = true;

    loop {
        if run_port_reservation {
            handle_natpmpc_call(&mut reservation_failures, &config.natpmpc_path, &config.natpmpc_call_tcp, &app_tx);
            handle_natpmpc_call(&mut reservation_failures, &config.natpmpc_path, &config.natpmpc_call_udp, &app_tx);
        }

        push_thread_msg(&app_tx, NATPMPMessage::FailureCount(reservation_failures));

        if reservation_failures >= 10 {
            run_port_reservation = false;
            push_thread_msg(&app_tx, NATPMPMessage::Error(NATPMPError::FailureThresholdReached));
        }

        for _t in 0..update_app_interval {
            thread::sleep(time::Duration::from_secs(update_reservation_interval/update_app_interval));
            if let Ok(msg) = nat_rx.try_recv() {
                handle_msg(msg);
            }
        }
    }
}

fn push_thread_msg(
    app_tx: &UnboundedSender<ThreadMessage>,
    tmsg: NATPMPMessage,
){
    match app_tx.send(ThreadMessage::NATPMP(tmsg.clone())){
        Ok(_) => {
            debug!("push_thread_msg:{}", tmsg);
        },
        Err(e) => {
            error!("push_thread_msg:{}:{}", tmsg, e);
        },
    }
}

fn handle_msg(
    msg: ThreadMessage,
) {
    // TODO:
    debug!("natpmpc::handle_msg was called, but not implemented");
}

fn handle_natpmpc_call(
    failures: &mut i32,
    bin: &str,
    args: &str,
    app_tx: &UnboundedSender<ThreadMessage>,
) {
    if let Ok(output) = natpmpc::cmd::call_bin(bin, args) {
        match natpmpc::parser::parse_natpmpc_output(output) {
            Ok(res) => {
                match app_tx.send(ThreadMessage::NATPMP(NATPMPMessage::Result(res))) {
                    Ok(_) => { debug!("Successfully passed NP result to App.") },
                    Err(e) => { error!("Failed to pass NP result to App: {}", e) },
                }
                *failures = 0;
            },
            Err(e) => {
                match app_tx.send(ThreadMessage::NATPMP(NATPMPMessage::Error(e))) {
                    Ok(_) => { debug!("Successfully passed NP parse error to App.") },
                    Err(e) => { error!("Failed to pass NP parse error to App: {}", e) },
                }
                *failures += 1 ;
            },
        }
    }
    else {
        match app_tx.send(ThreadMessage::NATPMP(NATPMPMessage::ErrorProcessCall)) {
            Ok(_) => { debug!("Successfully passed NP call error to App.") },
            Err(e) => { error!("Failed pass NP call error to App: {}", e) },
        }
        *failures += 1 ;
    }
}
