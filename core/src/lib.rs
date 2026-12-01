//! Shared core scaffold. No backend is assumed functional until verified.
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
