use crate::natpmpc::ds::NATPMPMessage;

pub enum ThreadMessage {
    App,
    NATPMP(NATPMPMessage),
}
