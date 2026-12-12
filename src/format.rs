//! Formats describe the native **client boundary**. A mixer or driver can still
//! process samples beyond that boundary. One frame contains one sample per channel.

use crate::Result;
use std::num::NonZeroU32;

/// A positive count in frames, never bytes or individual samples.
/// At the native boundary the unit uses that path's own rate.
pub type Frames = NonZeroU32;

/// Positive nominal frames per second. Equality is exact rational equality.
/// The stored fraction is reduced. Measured oscillator error belongs in telemetry.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Rate {
    _ratio: (u64, u64),
}

impl Rate {
    /// Integral Hz. Zero is invalid.
    pub fn hz(value: u32) -> Result<Self> {
        spec!()
    }
    /// Exact numerator and denominator, both nonzero.
    pub fn ratio(numerator: u64, denominator: u64) -> Result<Self> {
        spec!()
    }
    /// Canonical (numerator, denominator).
    pub fn fraction(self) -> (u64, u64) {
        spec!()
    }
    /// Approximation for DSP coefficient calculation.
    pub fn as_hz(self) -> f64 {
        spec!()
    }
}

/// Semantic position in a channel order. Discrete and unknown have different meanings.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Channel {
    /// A single mono signal, with no spatial assignment.
    Mono,
    /// Front left.
    Left,
    /// Front right.
    Right,
    /// Front center.
    Center,
    /// Low-frequency effects.
    Lfe,
    /// Left surround at the side.
    SideLeft,
    /// Right surround at the side.
    SideRight,
    /// Rear left.
    RearLeft,
    /// Rear right.
    RearRight,
    /// Rear center.
    RearCenter,
    /// Elevated front left.
    TopFrontLeft,
    /// Elevated front right.
    TopFrontRight,
    /// Elevated rear left.
    TopRearLeft,
    /// Elevated rear right.
    TopRearRight,
    /// Numbered, spatially unassigned channel. Zero based.
    Discrete(u16),
    /// Ambisonic Channel Number. Normalization is specified separately by the application.
    Acn(u16),
    /// No reliable mapping. May occur more than once in an observed layout.
    Unknown,
}

/// Nonempty ordered channel list. Layout equality includes order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Layout {
    _order: Vec<Channel>,
}

impl Layout {
    /// One mono channel.
    pub fn mono() -> Self {
        spec!()
    }
    /// Left followed by right.
    pub fn stereo() -> Self {
        spec!()
    }
    /// One to 65535 distinct known positions. Mono must stand alone.
    pub fn ordered(order: impl IntoIterator<Item = Channel>) -> Result<Self> {
        spec!()
    }
    /// Actual channel order, including any unknown positions.
    pub fn order(&self) -> &[Channel] {
        spec!()
    }
    /// Number of samples in a frame.
    pub fn count(&self) -> usize {
        spec!()
    }
}

/// Constraint on the application's channels. Neither choice permits implicit mixing.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Channels {
    /// Accept any order and meaning with this many channels.
    Count(std::num::NonZeroU16),
    /// Match an exact channel order. Unknown positions cannot prove a match.
    Ordered(Layout),
}

/// Byte order of a stored sample, after identifying its container.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Endian {
    /// Least significant byte at the lowest address.
    Little,
    /// Most significant byte at the lowest address.
    Big,
}

/// Interpretation of the significant bits.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Number {
    /// Two's complement.
    Signed,
    /// Offset binary with silence at the midpoint.
    Unsigned,
    /// IEEE 754 binary32 or binary64.
    Float,
}

/// One byte-addressable PCM container. Validity is checked at probe or prepare.
/// Integer widths are 1..=64 bits. Floats occupy their entire container.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Encoding {
    /// Arithmetic interpretation.
    pub number: Number,
    /// Total occupied bytes, 1..=8.
    pub bytes: u8,
    /// Number of significant bits, greater than zero.
    pub bits: u8,
    /// Unused bits below the significant field. `bits + shift <= bytes * 8`.
    pub shift: u8,
    /// Order of the bytes of the entire container. Ignored for a single byte.
    pub endian: Endian,
}

/// Canonical high bits above the significant field. Low padding is always zero.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Padding {
    /// Zero unused bits, including the case of no padding.
    Zero,
    /// Repeat the sign bit into unused high bits of a signed integer.
    SignExtend,
}

/// Address of channel c, frame f is `group_base[group] + offset + f * stride`.
/// A lane describes samples, never a license to inspect intervening memory.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Lane {
    /// Buffer group index local to this path, zero based.
    pub group: u16,
    /// Offset of the first sample in bytes relative to this block's group.
    pub offset: usize,
    /// Positive distance between consecutive samples of this channel in bytes.
    pub stride: usize,
    /// Encoding for this channel.
    pub encoding: Encoding,
    /// Canonical padding to produce when writing this lane.
    pub padding: Padding,
}

/// Actual client PCM, possibly with heterogeneous lanes or grouped planes.
#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Format {
    /// Nominal rate at this boundary.
    pub rate: Rate,
    /// Semantic channel order.
    pub layout: Layout,
    /// One lane per channel in layout order. Contents must be non-overlapping.
    pub lanes: Vec<Lane>,
}
