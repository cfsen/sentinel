use std::process::Output;

use crate::natpmpc::{
    ds::{Transport, NATPMPResult, NATPMPRow},
    errors::{ExtractError, NATPMPError},
};

pub fn parse_natpmpc_output(output: Output) -> Result<NATPMPResult, NATPMPError> {
    let buf = String::from_utf8(output.stdout)
        .map_err(|_| NATPMPError::WIP)?;

    let mut res = NATPMPResult::default();

    for row in buf.lines() {
        res = parse_natpmpc_row(row, res).map_err(|e| NATPMPError::Extract(e))?;
    }

    res.raw = Some(buf);

    if res.undefined_count == 0 {
        res.success = res.port_mapping_success();
    }

    res.debug_output_state();

    match res.success {
        true => Ok(res),
        false => Err(NATPMPError::WIP),
    }
}

fn parse_natpmpc_row(row: &str, res: NATPMPResult) -> Result<NATPMPResult, ExtractError> {
    get_extractor(natpmp_row_kind(row))(row, res)
}

fn get_extractor(kind: NATPMPRow) -> fn(&str, NATPMPResult) -> Result<NATPMPResult, ExtractError> {
    match kind {
        NATPMPRow::InitNATPMP => extract_row_init,
        NATPMPRow::Gateway => extract_row_gateway,
        NATPMPRow::SendPublicAddressRequest => extract_row_send_pub_adr_req,
        NATPMPRow::ReadNATPMPresponseOrRetry => extract_row_read_np_res,
        NATPMPRow::PublicIP => extract_row_pub_ip,
        NATPMPRow::Epoch => extract_row_epoch,
        NATPMPRow::SendNewPortMappingRequest => extract_row_send_port_req,
        NATPMPRow::Confirmation => extract_row_confirmation,
        NATPMPRow::CloseNATPMP => extract_row_close_np,
        _ => extract_row_undefined,
    }
}

// match conditions for natpmpc output
const G_MATCH_INIT: &str = "initnatpmp() returned ";
const G_MATCH_GATEWAY: &str = "using gateway : ";
const G_MATCH_SEND_PUB_ADR_REQ: &str = "sendpublicaddressrequest returned ";
const G_MATCH_READ_NP_RES: &str = "readnatpmpresponseorretry returned ";
const G_MATCH_PUBLIC_IP: &str = "Public IP address : ";
const G_MATCH_EPOCH: &str = "epoch = ";
const G_MATCH_SEND_PORT_REQ: &str = "sendnewportmappingrequest returned ";
const G_MATCH_CONFIRMATION: &str = "Mapped public port ";
const G_MATCH_CLOSE_NP: &str = "closenatpmp() returned ";

// tails
const G_MATCH_SUCCESS: &str = " (SUCCESS)";
const G_MATCH_OK: &str = " (OK)";

/// determines kind of row for use with row extraction fns
fn natpmp_row_kind(row: &str) -> NATPMPRow {
    if row.starts_with(G_MATCH_INIT) {
        NATPMPRow::InitNATPMP
    }
    else if row.starts_with(G_MATCH_GATEWAY) {
        NATPMPRow::Gateway
    }
    else if row.starts_with(G_MATCH_SEND_PUB_ADR_REQ) {
        NATPMPRow::SendPublicAddressRequest
    }
    else if row.starts_with(G_MATCH_READ_NP_RES) {
        NATPMPRow::ReadNATPMPresponseOrRetry
    }
    else if row.starts_with(G_MATCH_PUBLIC_IP) {
        NATPMPRow::PublicIP
    }
    else if row.starts_with(G_MATCH_EPOCH) {
        NATPMPRow::Epoch
    }
    else if row.starts_with(G_MATCH_SEND_PORT_REQ) {
        NATPMPRow::SendNewPortMappingRequest
    }
    else if row.starts_with(G_MATCH_CONFIRMATION) {
        NATPMPRow::Confirmation
    }
    else if row.starts_with(G_MATCH_CLOSE_NP) {
        NATPMPRow::CloseNATPMP
    }
    else {
        NATPMPRow::Undefined
    }
}

fn extract_row_undefined(_row: &str, mut res: NATPMPResult) -> Result<NATPMPResult, ExtractError> {
    res.success = false;
    res.undefined_count += 1;
    Ok(res)
}

fn extract_row_init(row: &str, mut res: NATPMPResult) -> Result<NATPMPResult, ExtractError> {
    if !row.ends_with(G_MATCH_SUCCESS) {
        res.init = false;
        return Err(ExtractError::InitFailed)
    }

    res.init = true;
    Ok(res)
}

fn extract_row_gateway(row: &str, mut res: NATPMPResult) -> Result<NATPMPResult, ExtractError> {
    if row.len() <= G_MATCH_GATEWAY.len() {
        return Err(ExtractError::GatewayResponseInvalidLength)
    }

    res.gateway = Some(row[G_MATCH_GATEWAY.len()..].to_string());
    Ok(res)
}

fn extract_row_send_pub_adr_req(row: &str, mut res: NATPMPResult) -> Result<NATPMPResult, ExtractError> {
    if !row.ends_with(G_MATCH_SUCCESS) {
        return Err(ExtractError::PubAdrReqFailed)
    }

    res.send_pub_adr_req = Some(extract_slice(row, G_MATCH_SEND_PUB_ADR_REQ, G_MATCH_SUCCESS)?);
    Ok(res)
}

fn extract_row_read_np_res(row: &str, mut res: NATPMPResult) -> Result<NATPMPResult, ExtractError> {
    if !row.ends_with(G_MATCH_OK) {
        log::debug!("NP: {}", row);
        return Err(ExtractError::ReadNpResFailed)
    }

    res.read_nat_res_or_retry = Some(extract_slice(row, G_MATCH_READ_NP_RES, G_MATCH_OK)?);
    Ok(res)
}

fn extract_row_pub_ip(row: &str, mut res: NATPMPResult) -> Result<NATPMPResult, ExtractError> {
    if row.len() <= G_MATCH_PUBLIC_IP.len() {
        return Err(ExtractError::PubIpInvalidLength)
    }

    res.public_ip = Some(row[G_MATCH_PUBLIC_IP.len()..].to_string());
    Ok(res)
}

fn extract_row_epoch(row: &str, mut res: NATPMPResult) -> Result<NATPMPResult, ExtractError> {
    if row.len() <= G_MATCH_EPOCH.len() {
        return Err(ExtractError::EpochInvalidLength)
    }

    res.epoch = Some(
        row[G_MATCH_EPOCH.len()..]
        .parse::<i32>()
        .map_err(|_| ExtractError::EpochIntParseFailed)?
    );
    Ok(res)
}

fn extract_row_send_port_req(row: &str, mut res: NATPMPResult) -> Result<NATPMPResult, ExtractError> {
    if row.len() <= G_MATCH_SEND_PORT_REQ.len() {
        return Err(ExtractError::SendPortReqInvalidLength)
    }

    if row.ends_with(G_MATCH_SUCCESS) {
        res.send_new_port_map_req = Some(true);
    }

    Ok(res)
}

fn extract_row_confirmation(row: &str, mut res: NATPMPResult) -> Result<NATPMPResult, ExtractError> {
    let mut capture_port = false;
    let mut capture_protocol = false;
    let mut capture_lifetime = false;

    for word in row.split_whitespace() {
        if word == "port" {
            capture_port = true;
            continue;
        }
        else if word == "protocol" {
            capture_protocol = true;
            continue;
        }
        else if word == "lifetime" {
            capture_lifetime = true;
            continue;
        }

        if capture_port && res.port == None {
            res.port = Some(word.parse::<u16>().map_err(|_| ExtractError::Undefined)?);
        }
        if capture_protocol && res.protocol == None {
            res.protocol = extract_ip_protocol(word);
        }
        if capture_lifetime && res.lifetime == None {
            res.lifetime = Some(word.parse::<u16>().map_err(|_| ExtractError::Undefined)?);
        }
    }

    Ok(res)
}

fn extract_row_close_np(row: &str, mut res: NATPMPResult) -> Result<NATPMPResult, ExtractError> {
    if row.ends_with(G_MATCH_SUCCESS) {
        res.close_nat_pmp = Some(true);
    }

    Ok(res)
}

fn extract_ip_protocol(word: &str) -> Option<Transport> {
    match word {
        "TCP" => Some(Transport::TCP),
        "UDP" => Some(Transport::UDP),
        _ => None
    }
}

fn extract_slice(row: &str, pre: &str, suf: &str) -> Result<String, ExtractError> {
    if row.len() <= (pre.len() + suf.len()) {
        // debug!("Tried to slice: {}", row);
        // debug!("pre: {}", pre);
        // debug!("suf: {}", suf);
        return Err(ExtractError::SlicingInvalidLength)
    }
    Ok(row[pre.len()..row.len()-suf.len()].to_string())
}
