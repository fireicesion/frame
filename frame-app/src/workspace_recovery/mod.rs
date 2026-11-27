mod model;
mod store;

pub use model::RecoverySnapshot;
pub use store::RecoveryStore;

use std::io;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RecoveryError {
    #[error("此环境不提供工作区恢复。")]
    Unavailable,
    #[error("另一个 Frame 窗口拥有此配置文件的工作区恢复。")]
    ProfileInUse,
    #[error("Could not read or save workspace recovery: {0}")]
    Io(#[from] io::Error),
    #[error("Could not read workspace recovery: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Unsupported workspace recovery version {0}.")]
    UnsupportedVersion(u32),
    #[error("工作区恢复超出大小限制。")]
    TooLarge,
    #[error("Invalid workspace recovery: {0}")]
    Invalid(&'static str),
    #[error("恢复快照尚未解析。")]
    Unresolved,
    #[error("已保存较新的恢复快照。")]
    StaleRevision,
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod store_tests;
