//! Build requests by value. Omission delegates a choice to the host. A
//! preference can miss, a requirement cannot. [`crate::Host::prepare`] is the
//! only authority on what will reach the processor.

use crate::{
    Backend, Channels, DeviceId, Frames, Interleaved, Rate, Role,
    buffer::Storage,
    device::Route,
    error::Constraint,
    format::{Encoding, Format},
    native::Setting as NativeOption,
    sealed,
    time::ClockId,
};
use std::{marker::PhantomData, num::NonZeroU32, time::Duration};

/// How strictly the host should interpret a requested value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Choice<T> {
    /// Any valid alternative is acceptable. Misses appear in [`Plan::misses`].
    Prefer(T),
    /// Reject the entire request unless the value can be guaranteed.
    Require(T),
}

/// Endpoint selection. Never substitutes a different logical device after prepare.
#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Target {
    /// Resolve once at prepare, including a possible managed logical route.
    Default(Role),
    /// Require this exact logical endpoint.
    Device(DeviceId),
    /// Capture the mix of this render endpoint. Input only, no microphone fallback.
    Loopback(DeviceId),
}

/// Sharing at the native client boundary. Exclusive does not imply bit transparency.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Access {
    /// Other clients can use the endpoint.
    Shared,
    /// Exclusive ownership of this native endpoint.
    Exclusive,
}

/// Cumulative permission for library-side work on one path. No level permits
/// mixing, upmixing, downmixing or implicit changes of signal source.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Adapt {
    /// Borrow client memory in place. No sample copy or staging.
    Direct,
    /// Also allow staging, reblocking, lossless packing and known channel permutations.
    Repack,
    /// Also allow PCM number or precision conversion, including quantization.
    Convert,
    /// Also allow nominal sample-rate conversion. Drift correction is separate.
    Resample,
}

/// Requested callback sizes in application frames. A fixed callback size
/// does not constrain a hardware period.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Quantum {
    /// Positive, possibly varying lengths up to a finite negotiated maximum.
    Variable,
    /// Positive lengths bounded by the supplied maximum.
    AtMost(Frames),
    /// Exactly the supplied length, including startup and the last call.
    Fixed(Frames),
}

/// Coupling of input and output in a duplex processor.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Clocking {
    /// Require evidence of a common sample clock. Equal rates are insufficient.
    Shared,
    /// Output drives the processor. Authorize adaptive input resampling and a
    /// bounded elastic queue. This explicitly permits a separate input clock.
    Adaptive {
        /// Maximum magnitude of correction about the nominal ratio, below 1,000,000.
        max_ppm: NonZeroU32,
        /// Desired queue occupancy in application frames.
        target: Frames,
        /// Maximum queue occupancy in application frames. Must exceed target.
        capacity: Frames,
    },
}

/// Per-direction constraints. Scalar setters replace the previous value.
/// Defaults select the system role and allow [`Adapt::Convert`].
#[must_use]
#[derive(Clone, Debug)]
pub struct Port {
    _private: (),
}

impl Default for Port {
    fn default() -> Self {
        spec!()
    }
}

impl Port {
    /// Start with the specified logical endpoint or role.
    pub fn new(target: Target) -> Self {
        spec!()
    }
    /// Forbid externally reroutable paths, including managed virtual sources.
    pub fn require_fixed_route(self) -> Self {
        spec!()
    }
    /// Constrain channel count or exact application ordering.
    pub fn channels(self, constraint: Choice<Channels>) -> Self {
        spec!()
    }
    /// Constrain the native client sharing mode.
    pub fn access(self, constraint: Choice<Access>) -> Self {
        spec!()
    }
    /// Constrain the rate of this native endpoint independently of the DSP rate.
    pub fn native_rate(self, constraint: Choice<Rate>) -> Self {
        spec!()
    }
    /// Constrain native sample representation for every lane of this path.
    pub fn encoding(self, constraint: Choice<Encoding>) -> Self {
        spec!()
    }
    /// Constrain the native engine period, in native frames.
    pub fn period(self, constraint: Choice<Frames>) -> Self {
        spec!()
    }
    /// Constrain the total native buffer capacity, in native frames.
    pub fn capacity(self, constraint: Choice<Frames>) -> Self {
        spec!()
    }
    /// Permit only the specified level of library adaptation.
    pub fn adapt(self, permission: Adapt) -> Self {
        spec!()
    }
}

/// Sealed set of processor shapes. Each shape also describes the paths in a plan.
pub trait Mode: sealed::Sealed + Clone + std::fmt::Debug + Send + Sync + 'static {}

/// Playback-only plan, with output storage F.
#[derive(Clone, Debug)]
pub struct Playback<F: Storage = Interleaved<f32>> {
    /// Render leg.
    pub output: Path,
    _storage: PhantomData<F>,
}

/// Capture-only plan, with input storage F.
#[derive(Clone, Debug)]
pub struct Capture<F: Storage = Interleaved<f32>> {
    /// Capture leg.
    pub input: Path,
    _storage: PhantomData<F>,
}

/// One input and one output serviced in the same call.
#[derive(Clone, Debug)]
pub struct Duplex<I: Storage = Interleaved<f32>, O: Storage = Interleaved<f32>> {
    /// Capture leg.
    pub input: Path,
    /// Render leg.
    pub output: Path,
    /// Negotiated coupling, including adaptive queue bounds if selected.
    pub clocking: Clocking,
    _storage: PhantomData<(I, O)>,
}

impl<F: Storage> sealed::Sealed for Playback<F> {}
impl<F: Storage> sealed::Sealed for Capture<F> {}
impl<I: Storage, O: Storage> sealed::Sealed for Duplex<I, O> {}
impl<F: Storage> Mode for Playback<F> {}
impl<F: Storage> Mode for Capture<F> {}
impl<I: Storage, O: Storage> Mode for Duplex<I, O> {}

/// Reusable description. Contains no driver resources or user callbacks.
#[derive(Clone, Debug)]
#[must_use]
pub struct Request<D: Mode> {
    _mode: PhantomData<D>,
}

/// Interleaved f32 playback on the system default, native rate and channel order.
pub fn playback() -> Request<Playback> {
    spec!()
}
/// Interleaved f32 capture. The application must arrange consent before prepare.
pub fn capture() -> Request<Capture> {
    spec!()
}
/// Duplex requires an explicit clock policy and one common application rate.
pub fn duplex(clocking: Clocking) -> Request<Duplex> {
    spec!()
}

impl<D: Mode> Request<D> {
    /// Nominal rate of every application buffer.
    pub fn rate(self, rate: Choice<Rate>) -> Self {
        spec!()
    }
    /// Application block size policy. Defaults to [`Quantum::Variable`].
    pub fn quantum(self, quantum: Quantum) -> Self {
        spec!()
    }
    /// Append a mandatory native option. Conflicts and foreign options are errors.
    pub fn native(self, option: NativeOption) -> Self {
        spec!()
    }
}

impl<F: Storage> Request<Playback<F>> {
    /// Replace the output constraints.
    pub fn output(self, port: Port) -> Self {
        spec!()
    }
    /// Select the application's output view.
    pub fn format<T: Storage>(self) -> Request<Playback<T>> {
        spec!()
    }
}

impl<F: Storage> Request<Capture<F>> {
    /// Replace the input constraints.
    pub fn input(self, port: Port) -> Self {
        spec!()
    }
    /// Select the application's input view.
    pub fn format<T: Storage>(self) -> Request<Capture<T>> {
        spec!()
    }
}

impl<I: Storage, O: Storage> Request<Duplex<I, O>> {
    /// Replace the input constraints.
    pub fn input(self, port: Port) -> Self {
        spec!()
    }
    /// Replace the output constraints.
    pub fn output(self, port: Port) -> Self {
        spec!()
    }
    /// Select input and output views independently, in that order.
    pub fn formats<A: Storage, B: Storage>(self) -> Request<Duplex<A, B>> {
        spec!()
    }
}

/// A non-reserving query cannot always return a candidate.
#[derive(Clone, Debug)]
pub enum Probe<D: Mode> {
    /// A correlated candidate, subject to change or rejection at prepare.
    Candidate(Box<Plan<D>>),
    /// Acquiring device or session resources would be necessary to decide.
    Unknown,
}

/// Nonzero inclusive callback limits in application frames. Equal bounds mean fixed.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BlockSize {
    /// Smallest possible block.
    pub min: Frames,
    /// Largest possible block, suitable for preallocation.
    pub max: Frames,
}

/// Work performed inside the library along one signal path, in signal order.
#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Step {
    /// Temporary buffer or copy, including alignment repair.
    Stage,
    /// Split or aggregate native packets.
    Reblock,
    /// Destination channel i reads source channel `map[i]`.
    Permute(Vec<u16>),
    /// Change packing without changing numerical sample values.
    Repack,
    /// Change PCM representation, possibly losing precision.
    Convert,
    /// Change the nominal rate.
    Resample,
    /// Apply adaptive input clock correction with bounded buffering.
    TrackClock,
}

/// Native I/O scheduling at the application boundary.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Dispatch {
    /// Entered on the host's data callback.
    Callback,
    /// Driven by an adapter-owned worker servicing native packets or events.
    Worker,
}

/// Description of one leg. Timing and capacity observations may be unavailable.
#[non_exhaustive]
#[derive(Clone, Debug)]
pub struct Path {
    /// Resolved logical endpoint. For loopback, the monitored output endpoint.
    pub device: DeviceId,
    /// Whether this path captures an output mix.
    pub loopback: bool,
    /// Route stability guaranteed for this plan.
    pub route: Route,
    /// Access obtained at the client boundary. None if unverifiable.
    pub access: Option<Access>,
    /// Client format accepted by the host, before any hidden processing.
    pub native: Format,
    /// Format exposed to the processor.
    pub application: Format,
    /// Ordered library transformations. Empty means a direct borrow.
    pub steps: Vec<Step>,
    /// Native engine period in native frames, if stable and observable.
    pub period: Option<Frames>,
    /// Native queue capacity in native frames, if known.
    pub capacity: Option<Frames>,
    /// Estimated one-way latency at setup including known adapter buffering.
    pub latency: Option<Duration>,
    /// Sample clock domain when identified. This is not a timestamp timebase.
    pub clock: Option<ClockId>,
}

/// Full result of negotiation. A prepared plan remains immutable through shutdown.
#[non_exhaustive]
#[derive(Clone, Debug)]
pub struct Plan<D: Mode> {
    /// Host that owns this stream.
    pub backend: Backend,
    /// Common application rate.
    pub rate: Rate,
    /// Application block bounds.
    pub quantum: BlockSize,
    /// Direction-specific path information.
    pub paths: D,
    /// How the processor is entered.
    pub dispatch: Dispatch,
    /// Every unsatisfied preference, in deterministic priority order.
    pub misses: Vec<Constraint>,
    /// Accepted native options in request order.
    pub native: Vec<NativeOption>,
}
