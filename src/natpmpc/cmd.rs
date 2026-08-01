use std::{
    process::{
        Command, Output
    }
};

use log::debug;

use crate::natpmpc::{
    errors::NATPMPError,
};

pub fn call_bin(bin: &str, args: &str) -> Result<Output, NATPMPError> {
    let output = Command::new(bin)
        .args(args.split_whitespace())
        .output()
        .map_err(|e| {
            debug!("{}", e);
            NATPMPError::WIP
        })?;

    Ok(output)
}
