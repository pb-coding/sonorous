//! Borrowed audio. `Input` and `Output` exist only for the current processor
//! call. Views describe initialized storage. Output begins as numerical silence.
//! The application supplies finite float samples with nominal range -1 to +1.
//! See the real-time contract for out-of-range values and integer conversion.

use crate::{Frames, format::Lane, sealed, time::Timing};
use std::marker::PhantomData;

/// Closed set of naturally aligned, native-endian, full-width PCM primitives.
/// No user-defined types can introduce invalid bit patterns.
pub trait Sample: sealed::Sealed + Copy + std::fmt::Debug + Send + Sync + 'static {}

macro_rules! samples {
    ($($t:ty),+) => { $(
        impl sealed::Sealed for $t {}
        impl Sample for $t {}
    )+ };
}

samples!(i8, u8, i16, u16, i32, u32, f32, f64);

/// Sealed family of application buffer views.
pub trait Storage: sealed::Sealed + Copy + std::fmt::Debug + Send + Sync + 'static {
    /// Immutable capture view for one invocation.
    type Read<'a>;
    /// Exclusive playback view for one invocation.
    type Write<'a>;
}

/// Contiguous frame-major slice, length frames times channels. No padding.
#[derive(Clone, Copy, Debug)]
pub struct Interleaved<T: Sample>(PhantomData<T>);

/// One contiguous slice per channel. Separate planes need not be adjacent.
#[derive(Clone, Copy, Debug)]
pub struct Planar<T: Sample>(PhantomData<T>);

/// Native byte-addressable PCM. Preserves all sample containers and channel
/// ordering. Implies [`crate::Adapt::Direct`] on that path.
#[derive(Clone, Copy, Debug)]
pub struct Native;

impl<T: Sample> sealed::Sealed for Interleaved<T> {}
impl<T: Sample> sealed::Sealed for Planar<T> {}
impl sealed::Sealed for Native {}

impl<T: Sample> Storage for Interleaved<T> {
    type Read<'a> = &'a [T];
    type Write<'a> = &'a mut [T];
}

impl<T: Sample> Storage for Planar<T> {
    type Read<'a> = &'a [&'a [T]];
    type Write<'a> = PlanesMut<'a, T>;
}

impl Storage for Native {
    type Read<'a> = NativeRead<'a>;
    type Write<'a> = NativeWrite<'a>;
}

/// Disjoint writable planes. The descriptor table cannot be edited or reordered.
pub struct PlanesMut<'a, T: Sample> {
    _borrow: PhantomData<&'a mut [T]>,
}

impl<T: Sample> PlanesMut<'_, T> {
    /// Borrow an individual plane, or None for an invalid index.
    pub fn get_mut(&mut self, channel: usize) -> Option<&mut [T]> {
        spec!()
    }
    /// Borrow all planes independently in channel order.
    pub fn iter_mut(&mut self) -> PlanesIterMut<'_, T> {
        spec!()
    }
}

/// Allocation-free, exact-size traversal of disjoint output planes.
pub struct PlanesIterMut<'a, T: Sample>(PhantomData<&'a mut [T]>);

impl<'a, T: Sample> Iterator for PlanesIterMut<'a, T> {
    type Item = &'a mut [T];
    fn next(&mut self) -> Option<Self::Item> {
        spec!()
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        spec!()
    }
}

impl<T: Sample> ExactSizeIterator for PlanesIterMut<'_, T> {}

/// Read-only sample containers. Intervening bytes are never exposed.
pub struct NativeRead<'a> {
    _borrow: PhantomData<&'a [u8]>,
}

impl NativeRead<'_> {
    /// Describe a channel including its per-frame stride and packing.
    pub fn lane(&self, channel: usize) -> Option<Lane> {
        spec!()
    }
    /// Exactly one initialized container. Out-of-bounds returns None.
    pub fn sample(&self, frame: usize, channel: usize) -> Option<&[u8]> {
        spec!()
    }
}

/// Exclusive access to one complete sample container at a time.
pub struct NativeWrite<'a> {
    _borrow: PhantomData<&'a mut [u8]>,
}

impl NativeWrite<'_> {
    /// Describe a channel including its per-frame stride and packing.
    pub fn lane(&self, channel: usize) -> Option<Lane> {
        spec!()
    }
    /// Exactly one initialized container. Out-of-bounds returns None.
    pub fn sample_mut(&mut self, frame: usize, channel: usize) -> Option<&mut [u8]> {
        spec!()
    }
}

/// A nonempty capture block. In duplex both blocks have the same frame count.
#[non_exhaustive]
pub struct Input<'a, F: Storage = Interleaved<f32>> {
    /// Samples in application layout order.
    pub samples: F::Read<'a>,
    /// Frames per channel.
    pub frames: Frames,
    /// Number of channels.
    pub channels: usize,
    /// First-frame time and input discontinuities.
    pub timing: Timing,
}

/// A nonempty playback block. Any untouched samples remain silent.
#[non_exhaustive]
pub struct Output<'a, F: Storage = Interleaved<f32>> {
    /// Writable samples in application layout order.
    pub samples: F::Write<'a>,
    /// Frames per channel.
    pub frames: Frames,
    /// Number of channels.
    pub channels: usize,
    /// First-frame time and output discontinuities.
    pub timing: Timing,
}

/// Decision at a callback boundary. There is no implicit short write.
#[must_use]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Flow {
    /// Commit the whole block and request the next one.
    Continue,
    /// Commit this block, cease callbacks and request a drain.
    Finish,
    /// Suppress the current output block and request an immediate abort.
    Abort,
}
