//! Optional preallocated single-producer, single-consumer handoff. Useful for
//! capture to a file worker or decoded playback from another thread. This
//! utility transfers complete interleaved blocks. It never schedules a thread,
//! pads a block, resamples, overwrites unread data, or waits for space.

use crate::{Frames, Result, buffer::Sample, time::Timing};
use std::{
    cell::Cell,
    marker::PhantomData,
    num::{NonZeroU16, NonZeroUsize},
};

/// Allocate all slots before binding. Size calculations are checked. Each slot
/// holds up to max_frames times channels samples plus optional timing information.
pub fn blocks<T: Sample>(
    slots: NonZeroUsize,
    channels: NonZeroU16,
    max_frames: Frames,
) -> Result<(Writer<T>, Reader<T>)> {
    spec!()
}

/// Unique producer. Move into one processor or worker.
pub struct Writer<T: Sample> {
    _exclusive: PhantomData<Cell<T>>,
}

/// Unique consumer. Move into the opposite side.
pub struct Reader<T: Sample> {
    _exclusive: PhantomData<Cell<T>>,
}

impl<T: Sample> Drop for Writer<T> {
    fn drop(&mut self) {
        spec!()
    }
}

impl<T: Sample> Drop for Reader<T> {
    fn drop(&mut self) {
        spec!()
    }
}

/// Failure to send a complete block. No partial data is published.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PushError {
    /// Queue has no free slots.
    Full,
    /// Consumer has dropped its endpoint.
    Closed,
    /// Empty, fractional frame or above the prepared maximum.
    InvalidSize,
}

/// Failure to read a complete block. The destination remains unchanged.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PopError {
    /// No complete block yet.
    Empty,
    /// Producer dropped and every queued block has already been consumed.
    Closed,
    /// Required number of samples. The unread block stays queued.
    TooSmall(usize),
}

/// Metadata for the populated prefix of a successful copy.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Packet {
    /// Number of samples copied, including all channels.
    pub samples: usize,
    /// Optional producer-supplied timestamp and discontinuity metadata.
    pub timing: Option<Timing>,
}

impl<T: Sample> Writer<T> {
    /// Bounded copy into one free slot, or an immediate error.
    pub fn try_push(
        &mut self,
        data: &[T],
        timing: Option<Timing>,
    ) -> std::result::Result<(), PushError> {
        spec!()
    }
}

impl<T: Sample> Reader<T> {
    /// Copy the oldest block. The tail after Packet::samples is untouched.
    pub fn try_pop(&mut self, dst: &mut [T]) -> std::result::Result<Packet, PopError> {
        spec!()
    }
}
