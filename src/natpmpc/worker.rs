use std::time;

use log::{debug, error};
use tokio::sync::mpsc::{
    UnboundedReceiver, UnboundedSender
};

use crate::{config::config::SentinelConfig, coordinator::data::Message, natpmpc::{self, ds::NATPMPMessage, errors::NATPMPError}};

pub async fn thread_np(
    mut rx_nat: UnboundedReceiver<Message>,
    tx_coord: UnboundedSender<Message>,
    config: SentinelConfig,
) {
    // TODO: reservation interval from config
    // TODO: update interval from config
    let update_reservation_interval = 60; // seconds 
    let update_app_interval = 12; // denominator
    let mut run_port_reservation = true;
    let mut reservation_failures = 0;

    loop {
        if run_port_reservation {
            handle_natpmpc_call(&mut reservation_failures, &config.natpmpc_path, &config.natpmpc_call_tcp, &tx_coord);
            handle_natpmpc_call(&mut reservation_failures, &config.natpmpc_path, &config.natpmpc_call_udp, &tx_coord);
        }

        push_thread_msg(&tx_coord, NATPMPMessage::FailureCount(reservation_failures));

        if reservation_failures >= 10 {
            run_port_reservation = false;
            push_thread_msg(&tx_coord, NATPMPMessage::Error(NATPMPError::FailureThresholdReached));
        }

        for _t in 0..update_app_interval {
            tokio::time::sleep(time::Duration::from_secs(update_reservation_interval/update_app_interval)).await;
            if let Ok(msg) = rx_nat.try_recv() {
                handle_msg(msg);
            }
        }
    }
}

fn push_thread_msg(
    app_tx: &UnboundedSender<Message>,
    tmsg: NATPMPMessage,
){
    match app_tx.send(Message::NATPMP(tmsg.clone())){
        Ok(_) => {
            debug!("push_thread_msg:{}", tmsg);
        },
        Err(e) => {
            error!("push_thread_msg:{}:{}", tmsg, e);
        },
    }
}

fn handle_msg(
    msg: Message,
) {
    // TODO:
    debug!("natpmpc::handle_msg was called, but not implemented");
}

fn handle_natpmpc_call(
    failures: &mut i32,
    bin: &str,
    args: &str,
    app_tx: &UnboundedSender<Message>,
) {
    if let Ok(output) = natpmpc::cmd::call_bin(bin, args) {
        match natpmpc::parser::parse_natpmpc_output(output) {
            Ok(res) => {
                match app_tx.send(Message::NATPMP(NATPMPMessage::Result(res))) {
                    Ok(_) => { debug!("Successfully passed NP result to App.") },
                    Err(e) => { error!("Failed to pass NP result to App: {}", e) },
                }
                *failures = 0;
            },
            Err(e) => {
                match app_tx.send(Message::NATPMP(NATPMPMessage::Error(e))) {
                    Ok(_) => { debug!("Successfully passed NP parse error to App.") },
                    Err(e) => { error!("Failed to pass NP parse error to App: {}", e) },
                }
                *failures += 1 ;
            },
        }
    }
    else {
        match app_tx.send(Message::NATPMP(NATPMPMessage::ErrorProcessCall)) {
            Ok(_) => { debug!("Successfully passed NP call error to App.") },
            Err(e) => { error!("Failed pass NP call error to App: {}", e) },
        }
        *failures += 1 ;
    }
}
