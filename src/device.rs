//! A host owns one native API instance. Enumeration is advisory, including the
//! default assignments. Identifiers name logical endpoints in one live host.

use crate::{
    Result,
    format::Format,
    negotiation::{Mode, Probe, Request},
    stream::Prepared,
};
use std::{marker::PhantomData, rc::Rc, time::Duration};

/// Adapter identities. Availability is discovered, never inferred from target OS.
/// Wrappers over the same API do not introduce new endpoint namespaces.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Backend {
    /// Windows Audio Session API.
    Wasapi,
    /// ASIO driver.
    Asio,
    /// Windows DirectSound.
    DirectSound,
    /// Windows waveform audio.
    WinMm,
    /// Windows XAudio2 source voice to mastering voice.
    XAudio2,
    /// Windows kernel streaming.
    WdmKs,
    /// Windows.Media.Audio graph.
    AudioGraph,
    /// macOS HAL or AUHAL.
    CoreAudio,
    /// Apple Remote I/O or Voice Processing I/O.
    AudioUnit,
    /// Apple Audio Queue Services.
    AudioQueue,
    /// ALSA PCM.
    Alsa,
    /// PipeWire graph.
    PipeWire,
    /// PulseAudio protocol, including compatible servers.
    PulseAudio,
    /// JACK graph.
    Jack,
    /// Open Sound System PCM.
    Oss,
    /// OpenBSD sndio.
    Sndio,
    /// ChromeOS CRAS.
    Cras,
    /// NetBSD audio(4).
    NetBsd,
    /// Android AAudio.
    AAudio,
    /// Android OpenSL ES.
    OpenSlEs,
    /// Android AudioTrack and AudioRecord.
    AndroidAudio,
    /// HarmonyOS OHAudio.
    OhAudio,
    /// Fuchsia media audio renderer and capturer.
    Fuchsia,
}

/// Direction relative to the application.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Direction {
    /// Samples from a source to the application.
    Input,
    /// Samples from the application to a sink.
    Output,
}

/// Host policy for resolving a default, independently for each direction.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Role {
    /// General system default.
    System,
    /// Music and video default.
    Media,
    /// Voice communications default.
    Communications,
}

/// Host-scoped identity with incarnation and direction. Cannot be forged from a
/// display name. A removed endpoint's ID cannot be rebound to a replacement.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct DeviceId {
    _identity: (u64, u64),
}

/// How precisely the backend can identify where the signal goes.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Route {
    /// Backend can prevent a change of destination/source without a new prepare.
    Fixed,
    /// Policy or external graph connections can change below this endpoint.
    Managed,
}

/// An owned snapshot. Multiple endpoints can describe one physical box.
#[non_exhaustive]
#[derive(Clone, Debug)]
pub struct Device {
    /// Pass to [`crate::Target::Device`] to open this endpoint.
    pub id: DeviceId,
    /// Localized, non-unique and possibly redacted.
    pub name: Option<String>,
    /// Direction of the normal client stream.
    pub direction: Direction,
    /// Roles that currently resolve to this endpoint.
    pub defaults: Vec<Role>,
    /// Route stability known at discovery time.
    pub route: Route,
    /// Optional correlated format hint. An empty value does not imply lack of support.
    pub preferred: Option<Format>,
    /// Opaque persistent reference when the backend supports one. Treat as sensitive.
    pub key: Option<DeviceKey>,
}

/// Persistable hint scoped to a backend, machine and user. Re-resolve and check
/// the result on each launch. Restoring a key never grants recording permission.
#[derive(Clone, Eq, Hash, PartialEq)]
pub struct DeviceKey {
    _bytes: Vec<u8>,
}

/// Redacts the key, including inside derived diagnostics for other types.
impl std::fmt::Debug for DeviceKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        spec!()
    }
}

impl DeviceKey {
    /// Versioned opaque contents, suitable for local storage.
    pub fn as_bytes(&self) -> &[u8] {
        spec!()
    }
    /// Validate structure only. This performs no device lookup.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        spec!()
    }
}

/// Inventory generation, comparable only within one host.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Generation(u64);

/// Point-in-time discovery including default roles.
#[non_exhaustive]
#[derive(Clone, Debug)]
pub struct Inventory {
    /// Changes when the host invalidates this snapshot.
    pub generation: Generation,
    /// Endpoints visible to this client. An empty inventory is valid.
    pub devices: Vec<Device>,
}

/// One advertised native tuple. A period rule applies only to this tuple.
/// These rows do not imply simultaneous duplex feasibility.
#[non_exhaustive]
#[derive(Clone, Debug)]
pub struct Profile {
    /// One actual combination of rate, layout and packing.
    pub format: Format,
    /// Sharing mode associated with this row, if known.
    pub access: Option<crate::Access>,
    /// Legal native transfer periods for this format, if discoverable.
    pub periods: Option<Periods>,
}

/// Native frame counts. Every bound is inclusive.
#[non_exhaustive]
#[derive(Clone, Debug)]
pub enum Periods {
    /// Nonempty, unique, increasing counts.
    List(Vec<crate::Frames>),
    /// Values of the form min + k * step through max, for integer k >= 0.
    Stepped {
        /// First valid count.
        min: crate::Frames,
        /// Upper bound.
        max: crate::Frames,
        /// Interval between legal counts.
        step: crate::Frames,
    },
    /// Only powers of two within the bounds.
    PowersOfTwo {
        /// First legal power of two.
        min: crate::Frames,
        /// Last legal power of two.
        max: crate::Frames,
    },
}

/// Point-in-time coverage of one endpoint's advertised native formats.
#[derive(Clone, Debug)]
pub enum Profiles {
    /// All exposed format and access combinations at this instant.
    Complete(Vec<Profile>),
    /// Only representative combinations. Empty means enumeration is unavailable.
    Partial(Vec<Profile>),
}

/// A coalescing change subscription. Independent of stream status. Owner thread only.
#[derive(Debug)]
pub struct Watch {
    _local: PhantomData<Rc<()>>,
}

impl Watch {
    /// Return the newest inventory after invalidation, or None on timeout. A
    /// failed refresh leaves the subscription dirty. Zero timeout only polls.
    pub fn changed(&mut self, timeout: Duration) -> Result<Option<Inventory>> {
        spec!()
    }
}

/// Connection to one backend. Owner-thread only. Descendants keep the native
/// context alive even if the original handle is dropped.
#[derive(Debug)]
pub struct Host {
    _local: PhantomData<Rc<()>>,
}

impl Host {
    /// Adapter identities compiled into this build, without opening a device.
    pub fn backends() -> Vec<Backend> {
        spec!()
    }
    /// Connect to the platform's preferred general-purpose backend. Never
    /// silently retries a stream on a different backend. Name is a client label.
    pub fn system(name: &str) -> Result<Self> {
        spec!()
    }
    /// Explicit backend selection. Unavailable adapters fail before enumeration.
    pub fn connect(backend: Backend, name: &str) -> Result<Self> {
        spec!()
    }
    /// Adapter actually selected.
    pub fn backend(&self) -> Backend {
        spec!()
    }
    /// Bracket a reading of a live timestamp timebase with two monotonic
    /// application instants. Fails if the host cannot sample that timebase.
    pub fn correlate(&self, base: crate::time::Timebase) -> Result<crate::time::Correlation> {
        spec!()
    }
    /// Inspect endpoints without starting I/O or requesting permission.
    pub fn inventory(&self) -> Result<Inventory> {
        spec!()
    }
    /// Discover correlated native modes for a settings UI without reservation.
    /// Use probe for a whole request including both legs or a loopback source.
    pub fn profiles(&self, device: &DeviceId) -> Result<Profiles> {
        spec!()
    }
    /// Subscribe and take an initial inventory with no missed-change window.
    /// Fails with Unsupported if reliable change observation is unavailable.
    pub fn watch(&self) -> Result<(Inventory, Watch)> {
        spec!()
    }
    /// Resolve an exact, unambiguous persistent key. No default fallback.
    pub fn resolve(&self, key: &DeviceKey) -> Result<DeviceId> {
        spec!()
    }
    /// Query the entire tuple without reserving, prompting or starting I/O.
    pub fn probe<D: Mode>(&self, request: &Request<D>) -> Result<Probe<D>> {
        spec!()
    }
    /// Acquire a stopped stream and fix every callback invariant. Failure
    /// releases partial acquisitions and leaves the request reusable.
    pub fn prepare<D: Mode>(&self, request: &Request<D>) -> Result<Prepared<D>> {
        spec!()
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        spec!()
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        spec!()
    }
}
