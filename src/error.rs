use thiserror::Error;

#[derive(Error, Debug)]
pub enum LiteRecordError {
    #[error("音频设备错误: {0}")]
    AudioDevice(String),

    #[error("编码错误: {0}")]
    Encode(String),

    #[error("配置错误: {0}")]
    Config(String),

    #[error("IO 错误: {0}")]
    Io(#[from] std::io::Error),

    #[error("序列化错误: {0}")]
    Serialization(String),

    #[error("通道错误: {0}")]
    Channel(String),
}

pub type Result<T> = std::result::Result<T, LiteRecordError>;
