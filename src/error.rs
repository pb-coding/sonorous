//! Control-plane errors. Match on [`ErrorKind`] and constraints. A diagnostic
//! string or a native error code is never the portable control protocol.

use crate::{
    Backend, Channels, Direction, Frames, Rate,
    format::Encoding,
    native::Setting,
    negotiation::{Access, Adapt, Clocking, Quantum, Target},
};
use std::fmt;

/// Control-plane result type.
pub type Result<T> = std::result::Result<T, Error>;

/// Stable classification, separate from a backend's diagnostic.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ErrorKind {
    /// Malformed value, contradictory options or foreign identity.
    InvalidRequest,
    /// Backend absent from this build or unavailable at runtime.
    Unavailable,
    /// No endpoint currently satisfies the requested default role.
    NoDefault,
    /// Selected endpoint has disappeared or been invalidated.
    DeviceLost,
    /// A stored device reference does not identify a unique endpoint.
    Ambiguous,
    /// Known permission denial or missing authorization.
    PermissionDenied,
    /// The app's current session policy cannot satisfy the request.
    SessionConflict,
    /// Endpoint or required access mode temporarily held by another client.
    Busy,
    /// The backend lacks the requested operation or guarantee.
    Unsupported,
    /// No correlated configuration satisfies the requirements.
    NoMatch,
    /// A previously fixed contract can no longer be upheld.
    Changed,
    /// Session or route policy interrupted processing.
    Interrupted,
    /// Proven coupling was lost or adaptive correction exceeded its budget.
    ClockLost,
    /// Operation is not legal in the observed stream state.
    InvalidState,
    /// A bounded wait expired. No implicit cancellation.
    Timeout,
    /// An allocation, queue size or backend limit prevented preparation.
    ResourceLimit,
    /// Invalid host data prevented safe sample access.
    MalformedBuffer,
    /// Unwinding processor panic contained at the callback boundary.
    ProcessorPanicked,
    /// Other native failure. Inspect diagnostics on the owner thread.
    Backend,
}

/// Requested value involved in a failure or missed preference. A combination
/// can conflict even when every member is individually supported.
#[non_exhaustive]
#[derive(Clone, Debug)]
pub enum Constraint {
    /// Logical endpoint or default role.
    Target(Direction, Target),
    /// No managed routing.
    FixedRoute(Direction),
    /// Application channels.
    Channels(Direction, Channels),
    /// Native sharing.
    Access(Direction, Access),
    /// Rate at the host's client boundary.
    NativeRate(Direction, Rate),
    /// Native sample encoding.
    Encoding(Direction, Encoding),
    /// Native transfer period.
    Period(Direction, Frames),
    /// Native queue capacity.
    Capacity(Direction, Frames),
    /// Maximum permitted adaptation.
    Adapt(Direction, Adapt),
    /// Compile-time buffer view.
    Storage(Direction),
    /// Application sample rate.
    Rate(Rate),
    /// Application block size.
    Quantum(Quantum),
    /// Duplex clock contract.
    Clocking(Clocking),
    /// Backend extension.
    Native(Setting),
}

/// Operation which first observed a failure.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Operation {
    /// Validate an application value.
    Validate,
    /// Connect to the host.
    Connect,
    /// Enumerate, watch or resolve.
    Discover,
    /// Evaluate feasibility.
    Probe,
    /// Reserve and configure.
    Prepare,
    /// Activate.
    Start,
    /// Service a running stream.
    Process,
    /// Drain or abort.
    Stop,
    /// Release native resources.
    Close,
    /// Wait for an observation.
    Wait,
}

/// Optional lossless platform error identifier.
#[non_exhaustive]
#[derive(Clone, Debug)]
pub struct NativeCode {
    /// Namespace such as HRESULT, OSStatus or errno.
    pub domain: String,
    /// Signed container large enough for a signed or unsigned 32-bit code.
    pub value: i64,
}

/// Owned, cloneable diagnostic. Safe to keep after closing a host.
/// Display and Debug must not reveal opaque device keys.
#[derive(Clone, Debug)]
pub struct Error {
    _private: (),
}

impl Error {
    /// Portable classification.
    pub fn kind(&self) -> ErrorKind {
        spec!()
    }
    /// Failing operation.
    pub fn operation(&self) -> Operation {
        spec!()
    }
    /// Associated backend for native operations.
    pub fn backend(&self) -> Option<Backend> {
        spec!()
    }
    /// Implicated leg for directional failures.
    pub fn direction(&self) -> Option<Direction> {
        spec!()
    }
    /// All known conflicting constraints, possibly empty. No minimality guarantee.
    pub fn conflicts(&self) -> &[Constraint] {
        spec!()
    }
    /// Native code with its namespace, where available.
    pub fn code(&self) -> Option<&NativeCode> {
        spec!()
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        spec!()
    }
}
impl std::error::Error for Error {}
