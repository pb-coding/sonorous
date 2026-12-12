# Desktop audio contracts and Fuchsia

These are design tests for a future adapter. Each **Check** describes an input
and an observable outcome. None implies an available driver or a passing
hardware test. A backend can decline a request when it cannot honor the
contract. The most useful failure identifies the unsupported combination.

## Windows

### WASAPI and MMDevice

* Treat an endpoint choice, a default-device change and a device removal as
  separate facts. A user switching defaults need not have unplugged the
  previous device. [MMDevice events](https://learn.microsoft.com/en-us/windows/win32/coreaudio/device-events)
* Probe format, access mode and period together. Exclusive streams require
  device-supported formats. Shared engine periods can be restricted to
  multiples of a fundamental period within a range. Exclusive event-driven
  initialization requires matching buffer duration and period.
  [Device formats](https://learn.microsoft.com/en-us/windows/win32/coreaudio/device-formats) ·
  [Shared periods](https://learn.microsoft.com/en-us/windows/win32/api/audioclient/nf-audioclient-iaudioclient3-getsharedmodeengineperiod) ·
  [Initialization](https://learn.microsoft.com/en-us/windows/win32/api/audioclient/nf-audioclient-iaudioclient-initialize)
* Endpoint loopback captures a render endpoint in shared mode. Process-tree
  capture has a different scope and can span endpoints. Never widen a capture
  request when its scope is unavailable. [Endpoint loopback](https://learn.microsoft.com/en-us/windows/win32/coreaudio/loopback-recording) ·
  [Application loopback](https://learn.microsoft.com/en-us/samples/microsoft/windows-classic-samples/applicationloopbackaudio-sample/)
* A capture packet can carry several flags at once. Device position counts
  frames. The accompanying QPC reading is already scaled to 100 ns units.
  Honor the packet's acquire/release pairing even on error.
  [Capture packets](https://learn.microsoft.com/en-us/windows/win32/api/audioclient/nf-audioclient-iaudiocaptureclient-getbuffer)

**Check** — With a period range of 48–480 and fundamental of 48, a 128-frame
native period is impossible. A 128-frame *client* block is a separate question.
Feed a packet marked silent, discontinuous and timestamp-invalid. Deliver
initialized silence, preserve the gap indication and withhold the invalid
time. A silent packet advances the timeline. An empty poll does not.

### ASIO

An ASIO buffer switch names one half of a double buffer for the selected
input and output channels. Channel indices are directional. Check each channel's
sample type, including byte order and valid bits. The legal sizes may follow a
power-of-two rule or a step. Driver reset, resynchronization and latency-change
requests carry different meanings.
[Steinberg SDK](https://www.steinberg.net/developers/) ·
[SDK interface and callback contracts, mirrored header](https://raw.githubusercontent.com/audiosdk/asio/master/common/asio.h)

**Check** — Select inputs 3 and 0 in that order. Give one 24-bit packed
samples and the other 24 valid bits in a 32-bit container. Preserve order and
apply only permitted conversions, or decline the pair. A reset during a
buffer switch must not free either half while borrowed. Revalidate channel
selection and format before admitting another cycle after reset.

### Other Windows transports

| Transport | Native constraint | Check |
|---|---|---|
| [WinMM wave I/O](https://learn.microsoft.com/en-us/windows/win32/multimedia/managing-data-blocks-by-polling) | A reset can return pending blocks. | Reclaim a returned block once. Do not equate return with audible playback. |
| [DirectSound](https://learn.microsoft.com/en-us/previous-versions/windows/desktop/ee418073%28v%3Dvs.85%29) | A lock can return two regions at a wrap. | Never manufacture one contiguous Rust slice spanning both addresses. |
| [WDM-KS / WaveRT](https://learn.microsoft.com/en-us/windows-hardware/drivers/audio/understanding-the-wavert-port-driver) | A mapped cyclic buffer can have a different size than requested. | Validate the actual size. Never expose a mutable slice that can race the device. |
| [XAudio2 source voice](https://learn.microsoft.com/en-us/windows/win32/api/xaudio2/nf-xaudio2-ixaudio2sourcevoice-submitsourcebuffer) | Sample storage must outlive submission, until consumed. | Returning from a client callback cannot release queued storage to a writer. |
| [AudioGraph](https://learn.microsoft.com/en-us/uwp/api/windows.media.audio.audiographsettings.desiredsamplesperquantum) | Desired and actual quanta can differ. | Read back the created graph's quantum before promising a fixed block. |

These checks cover PCM transport only. Voice mixing, effect graphs, compressed
streams and driver programming lie outside that boundary.

## Apple platforms

### Core Audio HAL on macOS

An I/O cycle carries separate timestamps for wakeup, first input and first
output. A disabled stream can retain a byte count with a null data pointer.
The device can expose multiple streams, each with its own channel count,
and varying frame counts. [AudioDeviceIOBlock](https://developer.apple.com/documentation/coreaudio/audiodeviceioblock?language=objc) ·
[AudioHardwareDevice](https://developer.apple.com/documentation/coreaudio/audiohardwaredevice)

An aggregate can combine physical devices and taps under a chosen time base.
Synchronization by an aggregate says little about whether its members share
a hardware oscillator. System audio capture via a tap is a distinct source.
[Aggregate devices](https://developer.apple.com/documentation/coreaudio/audiohardwareaggregatedevice) ·
[Core Audio taps](https://developer.apple.com/documentation/CoreAudio/capturing-system-audio-with-core-audio-taps)

**Check** — Present two stereo buffers, one disabled. Never form a slice
from the null pointer. Expose only the contracted lanes, or report a lost
route if the missing lanes are required. Delay the callback thread by 1 ms.
Preserve the device times independently of wakeup jitter.

### HAL Output Audio Unit

AUHAL addresses one device and can flatten streams and map channels.
Apple's input example keeps the device rate and handles resampling separately.
An Audio Unit chain with conversion can have different maximum slice sizes
at different stages. [AUHAL channel mapping](https://developer.apple.com/library/archive/technotes/tn2091/_index.html) ·
[Maximum frames per slice](https://developer.apple.com/library/archive/qa/qa1533/_index.html)

**Check** — Route the last two lanes of a four-channel device to a stereo
client. Verify the source map independently of sample representation.
Recalculate the worst-case client block after a rate change before using
previously allocated storage.

### Audio Queue Services

The recording callback delivers a filled buffer and a timestamp for its
start. The playback callback returns a buffer for reuse, potentially before
its sound is audible. A non-immediate stop completes asynchronously.
[Recording callback](https://developer.apple.com/documentation/audiotoolbox/audioqueueinputcallback) ·
[Playback callback](https://developer.apple.com/documentation/audiotoolbox/audioqueueoutputcallback) ·
[Queue stop](https://developer.apple.com/documentation/audiotoolbox/audioqueuestop%28_%3A_%3A%29)

**Check** — Return the last playback buffer while the queue is still running.
Keep callback state alive and defer drain completion until the queue stops.
End capture borrows before re-enqueuing the filled buffer.

## Linux and Unix audio servers

### ALSA

The PCM hardware parameters describe a constrained configuration space.
An installed configuration can limit a later query. A PCM name can identify
a converting plugin. Memory-mapped channel areas may have complex layouts.
Linking two streams joins state transitions. Sample synchronization depends
on the hardware, and an all-zero synchronization ID means unknown.
[Hardware parameters](https://www.alsa-project.org/alsa-doc/alsa-lib/group___p_c_m___h_w___params.html) ·
[PCM access, synchronization and recovery](https://www.alsa-project.org/alsa-doc/alsa-lib/pcm.html) ·
[PCM plugins](https://www.alsa-project.org/alsa-doc/alsa-lib/pcm_plugins.html)

**Check** — Offer 8 channels at 48 kHz and 2 at 96 kHz. Never infer 8 at
96 kHz. Link two streams with unset synchronization IDs and decline a demand
for proven hardware lock. After successful recovery from `-EPIPE`, report
the underrun or overrun even when its exact frame count is unavailable.

### PipeWire

A stream adapter can convert to the server's format. Format selection
precedes buffer negotiation. A dequeued buffer belongs to its stream and
becomes reusable when queued. Delaying output past the process event can
add a cycle. Real-time processing restricts which functions can be called.
[Stream negotiation and processing](https://docs.pipewire.org/page_streams.html)

**Check** — Negotiate a client format, then change the server-side buffer
pool. End all Rust borrows before returning each buffer. A replacement pool
must still meet the published block bounds or processing must stop before
an out-of-contract block reaches the client. Never infer the physical
device format from the client format alone.

### ChromeOS CRAS

The server can pin a stream to an I/O device group. Multiple members of
that group can be eligible for attachment.
[CRAS stream attachment rules](https://chromium.googlesource.com/chromiumos/third_party/adhd/%2B/82ac3d3a3038d48828c118d016240169df1bebfd/cras/src/server/cras_iodev_list.c#960)

**Check** — Select a pinned group with two possible members. Report a
managed route whenever the server can change the underlying destination.
Decline a requirement to stay on one physical member in that case.

### PulseAudio

The server can move a running stream to a different sink or source. During
capture, `pa_stream_peek` distinguishes a hole from an empty queue using the
byte count accompanying a null pointer. Only the hole consumes queue space.
[Stream movement and capture](https://www.freedesktop.org/software/pulseaudio/doxygen/stream_8h.html)

**Check** — At two channels of 16-bit PCM, null with 960 bytes means a
240-frame gap. Consume it once and account for the lost interval. Null with
zero bytes requires no drop and advances nothing. After a sink move, discard
stale latency estimates even if the sample format stayed constant.

### JACK

The default audio port carries one channel of 32-bit float. Port addresses
must be reacquired each process cycle. The server can change its buffer size
and the process callback cannot block or allocate.
[Port types](https://jackaudio.org/api/types_8h.html) ·
[Buffer lifetime](https://jackaudio.org/api/group__PortFunctions.html) ·
[Callback constraints](https://jackaudio.org/api/group__ClientCallbacks.html)

**Check** — A two-port output must preserve port order without assuming
adjacent allocations. Change the server quantum from 128 to 512 while the
client allows at most 256. Honor the bound through permitted adaptation
or stop. Growing a vector in the process callback fails the test.

## BSD

* **sndio** returns effective parameters after configuration. The application
  buffer requirement differs from the end-to-end capacity. In duplex mode
  the playback buffer must fill before synchronized I/O begins. Stop drains
  playback and flush can discard it. [OpenBSD sndio](https://man.openbsd.org/sio_open.3)
* **OSS on FreeBSD** can mix and convert through virtual channels. Opening
  a device file alone establishes neither the hardware rate nor exclusive
  access. [FreeBSD sound driver](https://man.freebsd.org/cgi/man.cgi?query=sound&sektion=4)
* **NetBSD audio(4)** can accept an open for both directions on half-duplex
  hardware and select playback alone. Check `AUDIO_PROP_FULLDUPLEX` via
  `AUDIO_GETPROPS` and reject unsupported duplex before starting either
  direction. [NetBSD audio driver](https://man.netbsd.org/audio.4)

**Check** — Start sndio duplex with an initially empty playback buffer.
Waiting for capture before preparing any playback can stall indefinitely.
Prime within the agreed policy or decline the mode. Do not label priming
silence as acquired input. On FreeBSD with virtual channels enabled, leave
unverified hardware properties unknown.

## Fuchsia

The media renderer schedules packets against a reference clock. Its minimum
lead time can change. A `SendPacket` reply releases the payload for reuse.
In asynchronous capture, the client explicitly returns each delivered
packet with `ReleasePacket`. [AudioRenderer and AudioCapturer protocols](https://fuchsia.dev/reference/fidl/fuchsia.media/)

**Check** — Increase minimum lead time from 5 to 15 ms without changing
the packet size. Reassess scheduling independently of block size. Never
overwrite an outstanding render payload. Release a capture packet exactly
once after its last borrow ends, even when the processor requests a stop.
