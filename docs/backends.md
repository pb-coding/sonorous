# Native scope

This is an adapter design, with **23 named backend identities**. No entry
claims a working driver. The portable unit is a directional PCM endpoint
or a coordinated pair of endpoints. Each adapter must preserve the same
Rust borrow, timing, lifecycle and failure rules. It can reject a mode it
cannot support. It may never silently replace the requested native API.

## Which layer is the endpoint?

| Platform | Backend identity | Boundary to expose | Distinguishing constraint |
|---|---|---|---|
| Windows | Wasapi | MMDevice render or capture client | Shared engine period, exclusive access, endpoint loopback |
| Windows | Asio | Driver plus directional channels | One buffer switch, heterogeneous sample formats, driver reset |
| Windows | WdmKs | Kernel streaming PCM pin | Cyclic storage cannot race a mutable borrow |
| Windows | WinMm | Wave input or output queue | Buffer return and reset are distinct from playback |
| Windows | DirectSound | Capture or secondary playback ring | A wrapped lock can consist of two regions |
| Windows | XAudio2 | Source voice to mastering output | Playback only, submission extends storage lifetime |
| Windows | AudioGraph | Graph device node | Actual graph quantum is authoritative |
| macOS | CoreAudio | HAL device, aggregate or AUHAL | Buffer lists, separate capture and presentation times |
| Apple mobile | AudioUnit | Remote I/O or Voice Processing I/O | App owns session, watch maximum frames per slice |
| Apple | AudioQueue | Input or output queue | Asynchronous stop and buffer reuse |
| Linux | Alsa | Named PCM client | Hardware parameters interact, linked start alone proves no clock lock |
| Linux and Unix | PipeWire | Graph stream and negotiated ports | Buffer pool changes, server-side conversion |
| Linux and Unix | PulseAudio | Server sink or source | Stream movement, holes and empty reads |
| Linux and Unix | Jack | Ordered graph ports | Reacquire per process cycle, external patching |
| BSD and Unix | Oss | PCM device node | Virtual mixing and rate conversion |
| OpenBSD | Sndio | Negotiated I/O handle | Playback priming before duplex input |
| NetBSD | NetBsd | audio(4) stream | Validate actual full-duplex ability |
| ChromeOS | Cras | Client stream pinned to a device group | Group membership can conceal physical changes |
| Android | AAudio | Low-latency input or output stream | Read back grant, async state changes and disconnect |
| Android | OpenSlEs | Recorder or player buffer queue | Independent clocks and migrating callback threads |
| Android | AndroidAudio | AudioRecord or AudioTrack | Partial transfer can precede a dead object |
| HarmonyOS | OhAudio | Renderer or capturer | Validate callback byte count against frame format |
| Fuchsia | Fuchsia | AudioRenderer or AudioCapturer | Packet retention and reference-clock lead time |

See the [desktop and server evidence](desktop.md) and [mobile evidence](mobile.md)
for native sources and adversarial adapter scenarios. The rows describe
distinct transports. For example, an application connecting through the
PulseAudio protocol sees PulseAudio semantics even if a different daemon
implements that protocol. Oboe can be an implementation detail of the
Android adapters. A Core Audio aggregate remains a HAL endpoint.

## Host selection

`Host::backends()` describes build availability. `Host::connect` is the
runtime test. The proposed system defaults for a general-purpose build
are Wasapi on Windows, CoreAudio on macOS, AudioUnit on Apple mobile,
AAudio on supported Android versions, OpenSlEs on older Android, PipeWire
on Linux, Cras on ChromeOS, Sndio on OpenBSD, NetBsd on NetBSD, Oss on
FreeBSD, OhAudio on HarmonyOS and Fuchsia on Fuchsia. These are library
policy choices. A build may designate its available equivalent up front.
Never switch hosts during a request. In particular a failed connection
to a sound server must not trigger an implicit attempt to take over an
ALSA device. Select a different backend explicitly to change policy.

## Native options as checked capabilities

Each option states **what the adapter must establish**. It does not imply
additional effects the native host does not guarantee. Options are part
of the request and retained by the plan. Errors identify the option.

| Setting | Required acknowledgement |
|---|---|
| WasapiRaw | The requested leg accepts the [raw processing option](https://learn.microsoft.com/en-us/windows/win32/api/audioclient/ne-audioclient-audclnt_streamoptions). |
| AsioChannels | Select the exact ordered [directional ASIO channels](desktop.md#asio), including discontiguous indices. |
| CoreAudioChannels | Apply a validated [AUHAL channel map](https://developer.apple.com/library/archive/technotes/tn2091/_index.html) before layout matching. |
| AppleVoiceProcessing | Use the [voice-processing path](mobile.md#ios-and-ipados) with a compatible externally owned session. |
| AlsaNoAutoConvert | Set all three [ALSA no-auto flags](https://www.alsa-project.org/alsa-doc/alsa-lib/group___p_c_m.html). They cannot prove an arbitrary plugin chain is transparent. |
| PipeWireRole | Set the supplied [media.role property](https://docs.pipewire.org/group__pw__keys.html). Server policy can interpret it independently. |
| JackPorts | Register the named [ports](https://jackaudio.org/api/group__PortFunctions.html) in order, leaving patching to the graph owner. |
| PulseName | Set the requested [stream name](https://www.freedesktop.org/software/pulseaudio/doxygen/stream_8h.html) for the corresponding leg. |
| AAudioLowLatency | Verify the actual [performance mode](https://developer.android.com/ndk/reference/group/audio) on the requested stream. |
| AAudioVoiceCommunication | Apply the [voice communication input preset](https://developer.android.com/ndk/reference/group/audio). It is no guarantee of a particular echo canceller. |

## Where the contract ends

The library transports live PCM, including virtual endpoints and a render
mix where available. Host graph editors, arbitrary hardware controls,
plugin SDKs, file decoding, MIDI, spatial object rendering, compressed
bitstreams and DSD require different signal or ownership contracts.
A graph API can still supply an endpoint without exporting its entire graph.
This boundary also explains why there is no generic native pointer escape.

[Web Audio](mobile.md#browser-boundary) is a useful stress test. Its browser
lifecycle needs a separate asynchronous entry point and user-gesture
integration. It is intentionally outside the native backend list. Native
hardware hidden behind a middleware library is represented at the actual
client boundary, without inventing access to a deeper device.
