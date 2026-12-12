//! A design for native, real-time PCM input and output.
//!
//! **Signature specimen only.** Every function body is a placeholder. Type-check
//! examples with `cargo check --examples`. Do not run them.
//!
//! Start with [`Host`], [`playback`], [`capture`] or [`duplex`]. Inspect the
//! [`Plan`] before binding a processor to a [`Prepared`] stream. Use [`Stream`]
//! from its owner thread and [`Control`] for cross-thread cancellation.
//!
//! ```no_run
//! use sonorous::{Host, Flow, Result, playback};
//! use std::time::Duration;
//!
//! fn main() -> Result<()> {
//!     let host = Host::system("one block")?;
//!     let ready = host.prepare(&playback())?;
//!     let mut stream = ready.bind(|out| {
//!         out.samples.fill(0.0);
//!         Flow::Finish
//!     });
//!     stream.start()?;
//!     stream.wait(Duration::from_secs(2))?.check()
//! }
//! ```
//!
//! The request, negotiation and lifecycle contracts in the repository are normative.
//! No backend, hardware, permission UI or executor is included in this specimen.
#![allow(unused_variables)]

// The only body used for callable declarations. No fallback values or fake devices.
macro_rules! spec {
    () => {
        unimplemented!("sonorous is a public API design only")
    };
}

mod sealed {
    pub trait Sealed {}
}

/// Audio buffer types and callback protocol.
#[doc = include_str!("../docs/realtime.md")]
pub mod buffer;
/// Discovery, endpoint identity and inventory changes.
pub mod device;
/// Structured failures and negotiation diagnostics.
pub mod error;
/// PCM encoding, channel assignments and rates.
pub mod format;
/// Backend-specific, checked options.
pub mod native;
/// Stream requests, policies and the negotiated plan.
#[doc = include_str!("../docs/negotiation.md")]
pub mod negotiation;
/// Bounded handoff between a processor and another thread.
pub mod pipe;
/// Ownership, stopping, completion and statistics.
#[doc = include_str!("../docs/lifecycle.md")]
pub mod stream;
/// First-frame timestamps, epochs and signal continuity.
#[doc = include_str!("../docs/clocks.md")]
pub mod time;

pub use buffer::{Flow, Input, Interleaved, Native, Output, Planar};
pub use device::{Backend, DeviceId, Direction, Host, Role};
pub use error::{Error, ErrorKind, Result};
pub use format::{Channels, Frames, Layout, Rate};
pub use negotiation::{
    Access, Adapt, Capture, Choice, Clocking, Duplex, Plan, Playback, Port, Quantum, Request,
    Target, capture, duplex, playback,
};
pub use stream::{Control, Outcome, Prepared, State, Stop, Stream};

#[cfg(doctest)]
#[doc = include_str!("../docs/type-tests.md")]
struct TypeTests;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
