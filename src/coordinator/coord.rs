use log::error;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use crate::{config::config::SentinelConfig, coordinator::data::{Message, State, TUIMessage::LogAppend}, natpmpc::ds::NATPMPMessage};

pub struct SentinelCoordinator {
    state: State,
    config: SentinelConfig,
}
impl SentinelCoordinator {
    pub(crate) fn default(config: SentinelConfig) -> SentinelCoordinator {
        Self {
            state: State::default(),
            config
        }
    }

    pub async fn listen(
        &mut self,
        mut rx_coord: UnboundedReceiver<Message>,
        mut tx_natpmpc: UnboundedSender<Message>,
        mut tx_app: UnboundedSender<Message>,
    ) {
        loop {
            tokio::select! {
                Some(Message::NATPMP(npmsg)) = rx_coord.recv()
                    => { self.handle_natpmpc_msg(npmsg, &tx_app); },
                else => {
                    error!("UNK MSG");
                    break;
                },
            };
        }
    }

    fn handle_natpmpc_msg(
        &mut self,
        msg: NATPMPMessage,
        tx_app: &UnboundedSender<Message>,
    ) {
        match msg {
            NATPMPMessage::Result(natpmpresult) => {
                self.state.update_from_result(natpmpresult);
                self.push_app_log(&tx_app);
            },
            NATPMPMessage::Error(natpmperror) => {
                self.state.update_from_error(natpmperror);
                // TODO: error handling
                self.push_app_log(&tx_app);
            },
            NATPMPMessage::FailureCount(failures) => {
                self.state.update_reservation_failures(failures);
            },
            NATPMPMessage::ErrorProcessCall => {
                // TODO: critical, terminate
                log::debug!("ERROR PROC CALL");
            },
            // TODO: remove key from enum
            NATPMPMessage::Undefined => {
                log::debug!("ERROR UNDEFINED");
            },
        }
    }
    fn handle_natpmpc_error(&self){
        // TODO: 
    }

    fn push_app_log(&self, tx_app: &UnboundedSender<Message>){
        if let Some(log) = self.state.event_log.back().cloned() {
            let _ = tx_app.send(Message::TUI(LogAppend(log)));
        }
        else {
            log::error!("empty log");
        }
    }
    
}
