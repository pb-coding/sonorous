# Mobile audio and host policy

A successful open establishes the PCM buffer contract. The host application
still owns consent, session policy and the decision to resume. These mappings
describe obligations for future adapters. The numbers are test fixtures.

## iOS and iPadOS

**Treat activation as a shared resource.** Two streams in one application
share the [AVAudioSession singleton](https://developer.apple.com/documentation/AVFAudio/AVAudioSession).
By default leave configuration and activation to the app. In particular,
dropping one stream must never deactivate an app-owned session. Reject an
incompatible request before changing a sibling's category or mode. An
inactive session can have incomplete route information. Read back the rate,
duration and channel counts after activation. Apple documents which
[preferences are hints and which queries require activation](https://developer.apple.com/library/archive/qa/qa1631/_index.html).

**Validate the path.** A chat mode restricts routing. Echo cancellation
requires an appropriate processing path, such as Voice Processing I/O or
an engine with voice processing enabled. Chat mode alone supplies no such
guarantee. Creating the voice unit can itself change the session mode.
Check compatibility with the host's session before instantiation.
[Apple's voice chat behavior](https://developer.apple.com/documentation/avfaudio/avaudiosession/mode-swift.struct/voicechat)
also rules out offering ordinary Remote I/O as an equivalent fallback.

**Separate four failure modes.**

| Observation | Adapter obligation |
|---|---|
| [Microphone access](https://developer.apple.com/documentation/avfaudio/avaudioapplication/requestrecordpermission%28completionhandler%3A%29) is denied | Surface known denial before capture. The app supplies usage descriptions and requests consent. Never infer permission from a buffer of zeros. |
| [A route changes](https://developer.apple.com/library/archive/documentation/Audio/Conceptual/AudioSessionProgrammingGuide/HandlingAudioHardwareRouteChanges/HandlingAudioHardwareRouteChanges.html) | Refresh the route, rate, channel counts and I/O duration. Let the app handle privacy-sensitive output changes such as headphone removal. |
| [An interruption ends](https://developer.apple.com/documentation/AVFAudio/handling-audio-interruptions) | Pass the recommendation to the host where available. A user pause during the interruption must survive its end. |
| [Media services reset](https://developer.apple.com/documentation/avfaudio/avaudiosession/mediaserviceswereresetnotification) | Invalidate old audio objects, let the host restore session policy and wait for user action before restarting. |

**Regression case.** A USB route disappears. The client rate stays at
48 kHz, but Remote I/O now requires conversion and its
[maximum frames per slice can grow](https://developer.apple.com/library/archive/qa/qa1777/_index.html).
Inject a 1,024-frame native request into a stream promising at most 512.
Never pass 1,024 frames to the client or index beyond prepared storage.
Only split if the agreed buffering and timing rules permit it. Otherwise
silence the native output, discontinue delivery and require renegotiation.
Checking only the sample rate misses this failure.

## Android

**Identify the underlying transport.** [Oboe](https://developer.android.com/games/sdk/oboe/low-latency-audio)
is a C++ wrapper over AAudio or OpenSL ES. Its presence says little about
the route actually granted. On [AAudio](https://developer.android.com/ndk/guides/audio/aaudio/aaudio),
read back sharing, performance mode and buffer capacity. Exclusive access
can become shared. Fail a hard exclusive request before publishing success.

| Quantity | Example | Meaning |
|---|---:|---|
| Frames per burst | 192 | Device transfer granularity |
| Buffer capacity | 1,536 | Allocated upper limit in frames |
| Active buffer size | 384 | Current buffering limit in frames |
| Frames in this callback | 96 | Exact extent of the current borrowed buffer |

The [NDK callback and timestamp contracts](https://developer.android.com/ndk/reference/group/audio)
allow variable callback sizes and a gap after a start request before the
first valid timestamp. Tag the chosen clock and report missing timing
during that gap. The 384-frame example gives 8 ms of buffer space at
48 kHz. It measures neither occupancy nor speaker latency.

**Test disconnect during start.** Race a successful start request with
loss of the device. [AAudio's state transitions are asynchronous](https://developer.android.com/ndk/guides/audio/aaudio/aaudio).
Latch the loss, stop and close on a different thread from the error callback,
and serialize close against reads, writes and state waits. A late start
notification cannot revive the lost stream. Reopen with fresh burst and
capacity values.

**Test duplex under skew.** [OpenSL ES](https://developer.android.com/ndk/guides/audio/opensl/opensl-prog-notes)
can deliver capture and playback buffer completions in either order, on
different threads, with unsynchronized clocks. Its callback threads can
change identity and lack JNI attachment. Never assume thread-local state,
call into the app's Java UI or expose concurrent mutable access to one
processor. Two nominal 48 kHz clocks with 100 ppm relative skew diverge by
288 frames per minute. A 192-frame initial cushion lasts only 40 seconds
in the draining direction. Require a supported synchronization strategy
or offer independent streams.

**Keep host integrations honest.**

- [AudioRecord](https://developer.android.com/reference/android/media/AudioRecord)
  and [AudioTrack](https://developer.android.com/reference/android/media/AudioTrack)
  can transfer a prefix before reporting a dead object on the next call.
  Account for the prefix exactly once. Never expose an unread tail.
- [Focus may be delayed or ducked](https://developer.android.com/media/optimize/audio-focus)
  and [capture policy can silence a running recorder](https://developer.android.com/media/platform/sharing-audio-input).
  Preserve known policy changes separately from underruns.
- [Playback capture](https://developer.android.com/media/platform/av-capture)
  uses a host-authorized projection and filters eligible sources. Reject
  requests for a complete device mix when only filtered capture is available.

## HarmonyOS OHAudio

The [stream builder](https://developer.huawei.com/consumer/en/doc/doccenter-references/api/capi-native-audiostreambuilder-h)
configures callback frames and separate interruption handlers. The
[renderer callback](https://developer.huawei.com/consumer/en/doc/doccenter-references/api/capi-native-audiostream-base-h)
receives a byte count and relinquishes its storage on return. With
interleaved stereo signed 16-bit PCM, 1,536 bytes contain 384 frames.
Reject a malformed 1,535-byte span before constructing any sample view.
Initialize the entire playable span, including any unwritten tail, and
keep renderer control calls outside the data callback.

## Browser boundary

Web Audio is a portability test outside the native backend set. A browser
adapter would need an asynchronous host entry point.
[Enumeration can omit devices](https://developer.mozilla.org/en-US/docs/Web/API/MediaDevices/enumerateDevices),
[capture permission can remain pending indefinitely](https://developer.mozilla.org/en-US/docs/Web/API/MediaDevices/getUserMedia)
and [resuming a context can require a user gesture](https://developer.mozilla.org/en-US/docs/Web/API/Web_Audio_API/Best_practices).
Never block the browser event loop waiting for these. After cancellation,
a late grant must release acquired tracks without starting a processor.

An [AudioWorklet processor](https://developer.mozilla.org/en-US/docs/Web/API/AudioWorkletProcessor/process)
receives per-channel float arrays. An unconnected input can have zero
channels while output still needs a complete block. Use the actual output
extent. Represent missing input explicitly or apply the contracted silence
policy. Treat the [Web Audio render quantum](https://www.w3.org/TR/webaudio/)
as a graph property, independent of the physical device period.
