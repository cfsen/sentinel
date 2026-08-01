use log::debug;

use crate::natpmpc::errors::NATPMPError;

#[derive(Clone, PartialEq, Debug)]
pub struct NATPMPResult {
    pub success: bool,
    pub port: Option<u16>,
    pub protocol: Option<Transport>,
    pub lifetime: Option<u16>,
    pub raw: Option<String>,
    pub undefined_count: i32,

    pub init: bool,
    pub gateway: Option<String>,
    pub send_pub_adr_req: Option<String>,
    pub read_nat_res_or_retry: Option<String>,
    pub public_ip: Option<String>,
    pub epoch: Option<i32>,
    pub send_new_port_map_req: Option<bool>,
    pub close_nat_pmp: Option<bool>,
}
impl Default for NATPMPResult {
    fn default() -> Self {
        Self {
            success: false,
            port: None,
            protocol: None,
            lifetime: None,
            raw: None,
            undefined_count: 0,

            init: false,
            gateway: None,
            send_pub_adr_req: None,
            read_nat_res_or_retry: None,
            public_ip: None,
            epoch: None,
            send_new_port_map_req: None,
            close_nat_pmp: None,
        }
    }
}
impl NATPMPResult {
    pub fn port_mapping_success(&self) -> bool {
        !(
            !self.init
            || self.port == None
            || self.protocol == None
            || self.lifetime == None
            || self.gateway == None
            || self.send_pub_adr_req == None
            || self.read_nat_res_or_retry == None
            || self.public_ip == None
            || self.epoch == None
            || self.send_new_port_map_req == None
            || self.close_nat_pmp == None
        )
    }
    pub fn debug_output_state(&self) {
        debug!("NATPMPResult");
        debug!("success: {}", self.success);
        debug!("port: {:?}", self.port);
        debug!("protocol: {:?}", self.protocol);
        debug!("lifetime: {:?}", self.lifetime);
        debug!("gateway: {:?}", self.gateway);
        debug!("send_pub_adr_req: {:?}", self.send_pub_adr_req);
        debug!("read_nat_res_or_retry: {:?}", self.read_nat_res_or_retry);
        debug!("public_ip: {:?}", self.public_ip);
        debug!("epoch: {:?}", self.epoch);
        debug!("send_new_port_map_req: {:?}", self.send_new_port_map_req);
        debug!("close_nat_pmp: {:?}", self.close_nat_pmp);
    }
}

pub enum NATPMPRow {
    InitNATPMP,
    Gateway,
    SendPublicAddressRequest,
    ReadNATPMPresponseOrRetry,
    PublicIP,
    Epoch,
    SendNewPortMappingRequest,
    Confirmation,
    CloseNATPMP,
    Undefined,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Transport {
    TCP,
    UDP,
}
impl std::fmt::Display for Transport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Transport::TCP => write!(f, "TCP"),
            Transport::UDP => write!(f, "UDP"),
        }
    }
}

#[derive(Clone, PartialEq)]
pub enum NATPMPMessage {
    Result(NATPMPResult),
    Error(NATPMPError),
    FailureCount(i32),
    ErrorProcessCall,
    Undefined,
}
impl std::fmt::Display for NATPMPMessage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NATPMPMessage::Result(_) => write!(f, "NATPMP:Result"),
            NATPMPMessage::Error(_) => write!(f, "NATPMP:Error"),
            NATPMPMessage::FailureCount(_) => write!(f, "NATPMP:FailureCount"),
            NATPMPMessage::ErrorProcessCall => write!(f, "ErrorProcessCall"),
            NATPMPMessage::Undefined => write!(f, "Undefined"),
        }
    }
}
