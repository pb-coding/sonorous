//! Sample clocks and timestamp timebases are distinct. All identifiers are
//! scoped to live host instances. Never subtract values in different domains.

use std::time::Duration;

/// Equality is positive evidence of sample-clock coupling at the client boundary.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ClockId(u64);

/// Origin and tick source of a monotonic timestamp. Equality permits comparison
/// within a continuous run. This value has no wall-clock interpretation.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Timebase(u64);

/// One local measurement for synchronizing external work to a stream.
/// The bracket captures sampling delay. It provides no long-term drift guarantee.
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Correlation {
    /// Application monotonic time immediately before sampling.
    pub before: std::time::Instant,
    /// Native time observed between the two instants.
    pub reading: Stamp,
    /// Application monotonic time immediately after sampling.
    pub after: std::time::Instant,
}

/// A continuous segment of a single direction's frame timeline.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Epoch(u64);

/// Origin of a timestamp.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Quality {
    /// Direct observation supplied by the backend.
    Observed,
    /// Extrapolation, interpolation or latency model.
    Estimated,
}

/// Time of a particular event. Missing uncertainty does not mean zero error.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Stamp {
    /// Comparable timestamps share this origin.
    pub base: Timebase,
    /// Signed nanoseconds from an arbitrary origin.
    pub nanos: i64,
    /// Provenance of this measurement.
    pub quality: Quality,
    /// Absolute error bound if available.
    pub uncertainty: Option<Duration>,
}

/// Missing frames immediately before a block. Silence filling and lost time
/// are independent properties.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Gap {
    /// No detected break.
    None,
    /// Known positive number of missing application frames.
    Frames(u64),
    /// Detected break of indeterminate extent.
    Unknown,
}

/// What the host knows about the block's input. Output always has Ordinary.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Content {
    /// No special indication. Samples may be numerically silent.
    Ordinary,
    /// The host explicitly flagged the entire block as silence.
    Silent,
    /// Capture is known to have been silenced by host policy.
    PolicyMuted,
    /// All samples were synthesized as silence for priming or loss recovery.
    Synthetic,
    /// More than one provenance within this block after adaptation.
    Mixed,
}

/// A copyable point on one path. Both directions share a call index, never
/// an implied presentation instant. No fabricated zero timestamps.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Timing {
    /// Zero-based processor invocation index since start.
    pub call: u64,
    /// Continuity token for this direction.
    pub epoch: Epoch,
    /// Index of the first frame in this epoch, starting at zero.
    pub frame: u64,
    /// Optional first-frame position at the native boundary in native frames.
    pub native_frame: Option<u64>,
    /// First input sample's capture or first output sample's projected presentation.
    pub signal: Option<Stamp>,
    /// Processor entry time, identical for both legs of a duplex call.
    pub callback: Option<Stamp>,
    /// Best known completion deadline. Never inferred from block duration alone.
    pub deadline: Option<Stamp>,
    /// Loss detected immediately before this block.
    pub gap: Gap,
    /// Host indication of an overrun or underrun, independently of gap size.
    pub xrun: bool,
    /// Provenance of this block.
    pub content: Content,
    /// Current occupancy of the adaptive input queue in application frames.
    pub queued: Option<u32>,
    /// Applied input consumption correction, in signed parts per million.
    pub correction_ppm: Option<i32>,
}
