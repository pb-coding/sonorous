# API decisions and tradeoffs

## Pay for certainty where it becomes available

| Evidence | Enforced by | Example |
|---|---|---|
| The client program itself | Rust types and borrows | A capture-only call cannot write input, a reservation cannot bind twice |
| One opened endpoint or pair | Validation and an immutable plan | Sample packing, block bounds and known clock coupling |
| Events while running | Per-block metadata and terminal status | An xrun, an interrupted session or an invalidated route |
| Information the host cannot establish | An explicit absence or refusal | Unknown timestamps, incomplete enumeration or unverifiable exclusive access |

Encoding every request detail in a type would make runtime device pickers
difficult and manufacture a different type for each user setting. The two
type axes that change the shape of the callback are **direction** and
**storage**. Rates, channels and periods remain negotiated values. A client
can choose them from a menu without compiling a matrix of specializations.

## Why this shape

**Reserve before binding.** Allocating state from a probe is racy. The open
can select a different period or layout. An owned, stopped reservation
provides a definite maximum and lets the application compare the accepted
contract with its budget before it transfers state. The tradeoff is that a
reservation can occupy scarce hardware while the application deliberates.
Keep it short. A settings window should normally use profiles and probe.

**One processor protocol.** Native event callbacks, driver buffer switches,
ring buffers and blocking packet interfaces differ in ownership. Every
adapter must be able to present a bounded borrow or decline. The client
has one update protocol. A worker can bridge push or pull transports, and
the application can move non-real-time work through a bounded pipe. Direct
access remains an independent, enforceable choice. A worker may add latency.

**Two ways to own DSP state.** An ordinary closure is enough when completion
only needs an outcome. A closure's captures are anonymous and cannot be
extracted reliably. `bind_with` moves in a named state object separately.
This lets the client reclaim a preallocated recorder or filter bank, even
on device loss, without an audio-thread mutex. The state type stays visible
in `Stream<S>`. The closure type and native driver type do not.

**A one-shot stream.** Live pause, migration and restart expose different
buffering and privacy behavior on different platforms. One run has one
contract and one outcome. Application state can survive a new prepare.
The cost is explicit reconfiguration and a potential audible interruption.
Applications needing continuous switching must orchestrate two reservations
where the host permits overlap.

**A restricted thread model.** Owner handles remain local even on permissive
backends. A small thread-safe control token suffices for cross-thread stop
and observation. The processor can move, cannot be called concurrently,
and can own state that is Send without being Sync. Supporting thread-local
processors would require a separately specified local execution model.

**Snapshots for lifecycle, metadata for media.** A lossy event queue can
drop the one terminal error an application needs. A queue that never drops
can block an audio thread. A retained terminal result, coalescing inventory
watch, cumulative counters and per-block continuity expose the important
facts with bounded storage. This loses the history of intermediate changes.
Applications needing detailed traces can record copyable timing metadata.

**Native options stay typed.** A backend-specific option is a checked
requirement, preserved in the plan. There is no stringly typed bag of
undocumented driver switches or safe method returning a raw device pointer.
A private adapter can evolve without pinning a public backend implementor
trait or promising raw resource lifetimes across device resets. Adding
another backend requires a library release.

## Evolution rules

* Public modules are stable paths. Root re-exports cover common client
  vocabulary. Platform names and settings stay visible on every target so
  shared application code can express preferences independently of the build.
* Backend identities, platform settings, observed states, host failures and
  telemetry that may grow are non-exhaustive. Match unknown cases
  conservatively. Fixed caller decision sets such as Flow are closed.
  Adding a variant to a closed enum is a breaking change.
* The storage, sample and mode families are sealed. Safe buffer construction
  depends on the library knowing every permitted representation. Public
  descriptors are observations. Modifying a cloned plan cannot change stream
  behavior or authorize a new borrow.
* Callback bounds, auto traits, units, defaults, lifetime guarantees,
  cancellation semantics and the meaning of Direct are part of the API.
  Weakening them is breaking even if Rust signatures still compile.
* Display text, allocation layout, concrete driver code and numerical
  resampler implementation are outside the stable contract. Diagnostics
  are matched by kind and structured constraints. No stable C ABI is
  implied.

## Before claiming adapter support

A future implementation must pass the native fixtures in the platform
guides, verify every hard requirement against the actual open, instrument
steady-state allocation and blocking, exercise callbacks under reset
and concurrent cancellation, test timebase rollover and clock skew, and
account for every outstanding packet through release. Use memory and
concurrency tooling on the adapter's buffer and teardown paths. The
compile-time design can prove none of those runtime properties.
