pub enum ConfigError {
    CreateConfigDir(std::io::Error),
    Deserialization(toml::de::Error),
    Serialization(toml::ser::Error),
    FileRead(std::io::Error),
    FileWrite(std::io::Error),
    OpenUserDir(std::env::VarError),
    OutdatedConfig(String),
    InvalidNatPmpcCall(String),
}
impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let prefix = "ConfigError";
        match self {
            Self::CreateConfigDir(e) => { write!(f, "{}: CreateConfigDir: {}", prefix, e) },
            Self::Deserialization(e) => { write!(f, "{}: Deserialization: {}", prefix, e) },
            Self::Serialization(e) => { write!(f, "{}: Serialization: {}", prefix, e) },
            Self::FileRead(e) => { write!(f, "{}: FileRead: {}", prefix, e) },
            Self::FileWrite(e) => { write!(f, "{}: FileWrite: {}", prefix, e) },
            Self::OpenUserDir(e) => { write!(f, "{}: OpenUserDir: {}", prefix, e) },
            Self::OutdatedConfig(version) => { write!(f, "{}: OutdatedConfig: {}", prefix, version) },
            Self::InvalidNatPmpcCall(call) => { write!(f, "{}: InvalidNatPmpcCall: {}", prefix, call) },
        }
    }
}
