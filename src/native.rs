//! Typed escape hatches for native contracts. No SDK types, OS handles, raw
//! pointers or target-dependent signatures leak into portable application code.
//! Every setting is mandatory, can occur once per applicable leg, and must be
//! reflected in the prepared plan. New settings are additive.

use crate::Direction;

/// Host-specific settings. A setting from another backend is an invalid request.
/// An unavailable feature on the correct backend is unsupported.
#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Setting {
    /// Require WASAPI raw signal processing on the given leg. Effects outside
    /// that processing mode are outside the library's control.
    WasapiRaw(Direction),
    /// Select ASIO channels in this order. Unique zero-based indices per direction.
    AsioChannels(Direction, Vec<u32>),
    /// Require the specified zero-based physical AUHAL channel map in client order.
    /// No duplicate indices, disabled entries or implicit downmix.
    CoreAudioChannels(Direction, Vec<u32>),
    /// Require Voice Processing I/O on an app-configured compatible Apple session.
    AppleVoiceProcessing,
    /// Require ALSA's no-auto-resample, no-auto-channels and no-auto-format flags.
    /// A named PCM plugin can still process the stream.
    AlsaNoAutoConvert,
    /// Set the PipeWire media.role property. Server policy remains authoritative.
    PipeWireRole(String),
    /// Register these JACK port short names in order, without auto-connecting.
    JackPorts(Direction, Vec<String>),
    /// Set a PulseAudio stream name for the indicated direction.
    PulseName(Direction, String),
    /// Require the low latency performance mode on the chosen AAudio leg.
    AAudioLowLatency(Direction),
    /// Require Android's voice communication input preset on AAudio.
    AAudioVoiceCommunication,
}
