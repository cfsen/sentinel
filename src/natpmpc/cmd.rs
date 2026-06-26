use std::{
    process::{
        Command, Output
    }
};

use log::debug;

use crate::natpmpc::{
    errors::NATPMPError,
};

pub fn call_natpmpc(args: &[&str]) -> Result<Output, NATPMPError> {
    let output = Command::new("/usr/bin/natpmpc")
        .args(args)
        .output()
        .map_err(|e| {
            debug!("{}", e);
            NATPMPError::WIP
        })?;

    Ok(output)
}
