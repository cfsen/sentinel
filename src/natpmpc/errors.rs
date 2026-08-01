#[derive(Clone, PartialEq, Debug)]
pub enum NATPMPError {
    WIP,
    Extract(ExtractError),
    FailureThresholdReached,
}
impl std::fmt::Display for NATPMPError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NATPMPError::WIP => write!(f, "WIP"),
            NATPMPError::Extract(err) => write!(f, "Extract: {}", err),
            NATPMPError::FailureThresholdReached => write!(f, "Failure threshold reached"),
        }
    }
}
#[derive(Clone, PartialEq, Debug)]
pub enum ExtractError {
    Undefined,

    InitFailed,
    PubAdrReqFailed,
    ReadNpResFailed,
    PubIpInvalidLength,
    GatewayResponseInvalidLength,
    EpochInvalidLength,
    EpochIntParseFailed,
    SendPortReqInvalidLength,
    SlicingInvalidLength,
}
impl std::fmt::Display for ExtractError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExtractError::Undefined => write!(f, "Undefined"),

            ExtractError::InitFailed => write!(f, "InitFailed"),
            ExtractError::PubAdrReqFailed => write!(f, "PubAdrReqFailed"),
            ExtractError::ReadNpResFailed => write!(f, "ReadNpResFailed"),
            ExtractError::PubIpInvalidLength => write!(f, "PubIpInvalidLength"),
            ExtractError::GatewayResponseInvalidLength => write!(f, "GatewayResponseInvalidLength"),
            ExtractError::EpochInvalidLength => write!(f, "EpochInvalidLength"),
            ExtractError::EpochIntParseFailed => write!(f, "EpochIntParseFailed"),
            ExtractError::SendPortReqInvalidLength => write!(f, ""),
            ExtractError::SlicingInvalidLength => write!(f, "SlicingInvalidLength"),
        }
    }
}
