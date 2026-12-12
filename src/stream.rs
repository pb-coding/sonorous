//! One-shot streams and orderly reclamation. The owner thread prepares,
//! binds, starts and reclaims. A cloneable [`Control`] can stop and observe.
//! A successful start accepts a request. Only [`State::Closed`] proves quiescence.

use crate::{
    Capture, Duplex, Error, Flow, Input, Output, Plan, Playback, Result, buffer::Storage,
    negotiation::Mode,
};
use std::{marker::PhantomData, rc::Rc, time::Duration};

/// Stopped, negotiated resource. Inspect the plan, then bind exactly once.
/// Dropping it without binding releases the reservation.
#[must_use]
#[derive(Debug)]
pub struct Prepared<D: Mode> {
    _local: PhantomData<(Rc<()>, D)>,
}

impl<D: Mode> Prepared<D> {
    /// Immutable contract for all invocations. Clone to retain after binding.
    pub fn plan(&self) -> &Plan<D> {
        spec!()
    }
}

impl<F: Storage> Prepared<Playback<F>> {
    /// Bind an owned output processor. Cannot invoke user code until start.
    pub fn bind<P>(self, process: P) -> Stream<()>
    where
        P: for<'a> FnMut(Output<'a, F>) -> Flow + Send + 'static,
    {
        spec!()
    }

    /// Keep a named state value that can be recovered after quiescence.
    pub fn bind_with<S, P>(self, state: S, process: P) -> Stream<S>
    where
        S: Send + 'static,
        P: for<'a> FnMut(&mut S, Output<'a, F>) -> Flow + Send + 'static,
    {
        spec!()
    }
}

impl<F: Storage> Prepared<Capture<F>> {
    /// Bind an owned input processor. Cannot invoke user code until start.
    pub fn bind<P>(self, process: P) -> Stream<()>
    where
        P: for<'a> FnMut(Input<'a, F>) -> Flow + Send + 'static,
    {
        spec!()
    }

    /// Keep a named state value that can be recovered after quiescence.
    pub fn bind_with<S, P>(self, state: S, process: P) -> Stream<S>
    where
        S: Send + 'static,
        P: for<'a> FnMut(&mut S, Input<'a, F>) -> Flow + Send + 'static,
    {
        spec!()
    }
}

impl<I: Storage, O: Storage> Prepared<Duplex<I, O>> {
    /// Bind an owned paired input and output processor. Cannot invoke user code until start.
    pub fn bind<P>(self, process: P) -> Stream<()>
    where
        P: for<'a> FnMut(Input<'a, I>, Output<'a, O>) -> Flow + Send + 'static,
    {
        spec!()
    }

    /// Keep a named state value that can be recovered after quiescence.
    pub fn bind_with<S, P>(self, state: S, process: P) -> Stream<S>
    where
        S: Send + 'static,
        P: for<'a> FnMut(&mut S, Input<'a, I>, Output<'a, O>) -> Flow + Send + 'static,
    {
        spec!()
    }
}

/// Stop requests are idempotent. Abort can escalate a pending drain.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stop {
    /// Complete an in-flight call and flush buffered output.
    Drain,
    /// Suppress any uncommitted output and discard queued output where possible.
    Abort,
}

/// The strongest drain acknowledgement available at the native boundary.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Drain {
    /// Capture only, no playback to drain.
    NoOutput,
    /// Final data handed off, no observation of consumption.
    Submitted,
    /// The client queue reported final data consumed. No acoustic guarantee.
    Consumed,
}

/// Latched terminal outcome. Always available in a closed snapshot.
#[non_exhaustive]
#[derive(Clone, Debug)]
pub enum Outcome {
    /// Normal finish from a processor or control-side drain.
    Finished(Drain),
    /// Cancelled before completion, possibly before start.
    Aborted,
    /// The first terminal error, including asynchronous start or close failure.
    Failed(Error),
}

impl Outcome {
    /// Return the underlying error on failure. Intentional abort counts as success.
    pub fn check(&self) -> Result<()> {
        spec!()
    }
}

/// State observations can skip intermediate states.
#[non_exhaustive]
#[derive(Clone, Debug)]
pub enum State {
    /// Bound and inactive.
    Ready,
    /// Activation accepted. No successful first block required yet.
    Starting,
    /// Admission of processor calls is enabled.
    Running,
    /// No new callbacks. Flush committed and completing output.
    Draining,
    /// Closing admission and retiring resources.
    Closing,
    /// Processor quiescent, native resources released or isolated. State can be reclaimed.
    Closed(Outcome),
}

/// A monotonically changing state revision scoped to a single stream.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Revision(u64, u64);

/// Per-leg cumulative statistics. Unknown loss counts are recorded separately.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Counters {
    /// Processor frames presented to the application, including priming.
    pub frames: u64,
    /// Detected under- or overruns.
    pub xruns: u64,
    /// Sum of known gap lengths in application frames.
    pub lost_frames: u64,
    /// Breaks for which frame loss could not be quantified.
    pub unknown_gaps: u64,
    /// Number of synthesized silence frames, excluding untouched playback.
    pub synthetic_frames: u64,
    /// Current native buffering limit, in native frames. May differ from capacity.
    pub buffer_size: Option<crate::Frames>,
    /// Latest one-way estimate, invalidated on a route change.
    pub latency: Option<Duration>,
}

/// Coherent observation. Counters saturate and freeze at close.
#[non_exhaustive]
#[derive(Clone, Debug)]
pub struct Status {
    /// Revision for state transitions only. Counter changes do not wake observers.
    pub revision: Revision,
    /// Current state or retained outcome.
    pub state: State,
    /// Total admitted calls including the last, possibly failed, invocation.
    pub calls: u64,
    /// Present exactly when the plan has an input.
    pub input: Option<Counters>,
    /// Present exactly when the plan has an output.
    pub output: Option<Counters>,
}

/// Thread-safe observation and stop token. Does not prolong active playback.
/// These are control-plane calls. Use [`Flow`] within the processor.
#[derive(Clone, Debug)]
pub struct Control {
    _private: (),
}

impl Control {
    /// Read current state including any terminal result.
    pub fn status(&self) -> Status {
        spec!()
    }
    /// Wait for a different state revision, returning immediately if already
    /// changed or closed. A revision from another stream is invalid.
    pub fn changed(&self, since: Revision, timeout: Duration) -> Result<Status> {
        spec!()
    }
    /// Request termination without waiting. After close this has no effect.
    pub fn stop(&self, mode: Stop) {
        spec!()
    }
}

/// Recovered after all calls have returned. If a processor panicked, the state
/// is memory-safe but its logical invariants may be broken.
#[non_exhaustive]
#[derive(Debug)]
pub struct Completion<S> {
    /// Exact state object originally supplied to bind_with.
    pub state: S,
    /// Final outcome, also available via [`Control::status`].
    pub outcome: Outcome,
}

/// Single owner. Drop requests abort and delegates cleanup. It is not a join.
#[must_use]
pub struct Stream<S: Send + 'static = ()> {
    _local: PhantomData<(Rc<()>, S)>,
}

/// Opaque identity only. Never reads the processor or its state.
impl<S: Send + 'static> std::fmt::Debug for Stream<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        spec!()
    }
}

impl<S: Send + 'static> Stream<S> {
    /// Obtain a thread-safe observation and cancellation handle.
    pub fn control(&self) -> Control {
        spec!()
    }
    /// Start exactly once. Immediate activation failure initiates closure.
    pub fn start(&mut self) -> Result<()> {
        spec!()
    }
    /// Convenience equivalent of stopping through a [`Control`].
    pub fn stop(&self, mode: Stop) {
        spec!()
    }
    /// Wait for closure. A timeout does not consume, restart or cancel the stream.
    /// The inner outcome distinguishes processor failure from wait failure.
    pub fn wait(&self, timeout: Duration) -> Result<Outcome> {
        spec!()
    }
    /// Recover state after closure. Returns the untouched stream if still active.
    pub fn try_reclaim(self) -> std::result::Result<Completion<S>, Self> {
        spec!()
    }
}

impl<D: Mode> Drop for Prepared<D> {
    fn drop(&mut self) {
        spec!()
    }
}

impl<S: Send + 'static> Drop for Stream<S> {
    fn drop(&mut self) {
        spec!()
    }
}
