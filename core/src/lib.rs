//! Shared core scaffold. No backend is assumed functional until verified.
pub mod runtime;
pub mod cache;
pub mod session;
pub mod api;
pub mod transport;
pub mod models;
pub mod operations;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendKind {
    OfficialLocalRuntime,
    ExistingAccountMatrix,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verification {
    Unverified,
    Verified,
    Unsupported,
}
