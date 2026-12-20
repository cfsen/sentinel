use std::collections::VecDeque;
use chrono::{DateTime, Local};

use crate::natpmpc::{ds::{NATPMPMessage, NATPMPResult}, errors::NATPMPError};

const G_EVENT_LOG_SIZE: usize = 200;

#[derive(Debug, Default)]
pub struct State {
    // tracks sequential failures to reserve a port, set to 0 on success
    pub reservation_failures: i32,

    pub event_log: VecDeque<LogEntity>,

    pub current_port: Option<String>,
    pub current_pub_ip: Option<String>,
    pub current_gw: Option<String>,
    pub current_epoch: Option<String>,
}
impl State {
    pub fn update_from_result(&mut self, res: NATPMPResult) {
        self.current_port = Some(res_to_string(&res.port));
        self.current_pub_ip = Some(res_to_string(&res.public_ip));
        self.current_gw = Some(res_to_string(&res.gateway));
        self.current_epoch = Some(res_to_string(&res.epoch));

        self.event_log.push_back(LogEntity::from(res));
        self.event_log_prune();

        fn res_to_string<T: std::fmt::Display>(opt: &Option<T>) -> String {
            match opt {
                Some(val) => val.to_string(),
                None => "ERR".to_string(),
            }
        }
    }
    pub fn update_from_error(&mut self, res: NATPMPError) {
        self.current_port = None;
        self.current_pub_ip = None;
        self.current_gw = None;
        self.current_epoch = None;

        self.event_log.push_back(LogEntity::from(res));
        self.event_log_prune();
    }
    pub fn update_reservation_failures(&mut self, failures: i32) {
        self.reservation_failures = failures;
    }
    fn event_log_prune(&mut self) {
        if self.event_log.len() >= G_EVENT_LOG_SIZE {
            self.event_log.pop_front();
        }
    }
}

#[derive(Debug, Clone)]
pub struct LogEntity {
    pub time: DateTime<Local>,
    pub data: LogEntityData,
}
impl From<NATPMPError> for LogEntity {
    fn from(value: NATPMPError) -> Self {
        Self {
            time: Local::now(),
            data: LogEntityData::Failure(value),
        }
    }
}
impl From<NATPMPResult> for LogEntity {
    fn from(value: NATPMPResult) -> Self {
        Self {
            time: Local::now(),
            data: LogEntityData::Success(value),
        }
    }
}

#[derive(Debug, Clone)]
pub enum LogEntityData {
    Success(NATPMPResult),
    Failure(NATPMPError),
}


pub enum Message {
    NATPMP(NATPMPMessage),
    TUI(TUIMessage),
}

pub enum TUIMessage {
    LogAppend(LogEntity),
    CurrentPort(Option<String>),
    CurrentPublicIP(Option<String>),
    CurrentGateway(Option<String>),
    CurrentEpoch(Option<String>),
}
