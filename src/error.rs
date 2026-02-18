use thiserror::Error;

pub type Result<T> = std::result::Result<T, PrivacyError>;

#[derive(Error, Debug)]
pub enum PrivacyError {
    #[error("Invalid public key: {0}")]
    InvalidPublicKey(String),

    #[error("Routing failed: {0}")]
    RoutingFailed(String),

    #[error("Transaction failed: {0}")]
    TransactionFailed(String),

    #[error("Insufficient balance: required {required}, available {available}")]
    InsufficientBalance { required: u64, available: u64 },

    #[error("RPC error: {0}")]
    RpcError(String),

    #[error("Timeout exceeded: {0}s")]
    Timeout(u64),

    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),

    #[error("Cryptographic error: {0}")]
    CryptoError(String),

    #[error(transparent)]
    Other(#[from] anyhow::Error),
}
