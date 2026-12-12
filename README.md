# Sonorous

**A Rust API design for native audio I/O.** Inspect the stream the host
can actually deliver, size your DSP state, then give the audio thread
exclusive access to it.

This repository contains a type-checkable design. All callable bodies are
placeholders that panic. There is no driver code, runtime or dependency,
and publishing is disabled. Read the examples or compile them. Do not run
them.

[Native API coverage](docs/backends.md) · [Rust declarations](src/lib.rs) ·
[Client examples](examples) · [Design decisions](docs/decisions.md)

## Play a mono clip on every output channel

```no_run
use sonorous::{Choice::Require, Flow, Host, Rate, Result, playback};
use std::time::Duration;

fn play(host: &Host, clip: Vec<f32>, hz: Rate, timeout: Duration) -> Result<()> {
    let request = playback().rate(Require(hz));
    let ready = host.prepare(&request)?;
    let mut samples = clip.into_iter();
    let mut stream = ready.bind(move |out| {
        for frame in out.samples.chunks_exact_mut(out.channels) {
            let Some(sample) = samples.next() else {
                return Flow::Finish;
            };
            frame.fill(sample);
        }
        if samples.len() == 0 { Flow::Finish } else { Flow::Continue }
    });
    stream.start()?;
    stream.wait(timeout)?.check()
}
```

The example requires the clip's rate. The default allows PCM representation
conversion and forbids nominal resampling. The callback sees an interleaved
`&mut [f32]` even when the host uses another representation. It can stop
halfway through the final block because every unwritten sample is already
silent. The timeout is the caller's budget for the whole run. If it expires,
this function returns and drops the owner, requesting cancellation.

## Inspect the cost before starting

A professional interface may support eight channels at 48 kHz and two at
96 kHz. A settings panel that independently combines those counts and
rates can offer a nonexistent mode. Sonorous negotiates **one complete
tuple**. The first branch below can run before any DSP state is allocated.

```no_run
use sonorous::{
    Adapt, Choice::{Prefer, Require}, Frames, Host, Playback, Port, Prepared,
    Quantum, Rate, Result, playback,
};

fn reserve(host: &Host) -> Result<Prepared<Playback>> {
    let request = playback()
        .rate(Require(Rate::hz(48_000)?))
        .output(Port::default()
            .period(Prefer(Frames::new(192).unwrap()))
            .adapt(Adapt::Convert))
        .quantum(Quantum::Fixed(Frames::new(128).unwrap()));

    let ready = host.prepare(&request)?;
    let plan = ready.plan();
    if !plan.misses.is_empty() {
        eprintln!("missed preferences {:?}", plan.misses);
    }
    let path = &plan.paths.output;
    eprintln!("period {:?}, processing {:?}", path.period, path.steps);
    Ok(ready)
}
```

A 128-frame callback can coexist with a 192-frame engine period. If that
requires staging, the plan says so. Choosing `Adapt::Direct` instead makes
the same request fail when it cannot borrow the exact block in place.

## The public model

```text
Host ── inventory / profiles / watch ──► endpoint snapshots
  │
  ├── probe(&request) ────────────────► candidate, unknown or rejection
  │
  └── prepare(&request) ──────────────► Prepared<D> ── plan() ──► &Plan<D>
                                           │
                                   bind / bind_with
                                           │
                                       Stream<S> ── control() ──► Control
                                           │
                                start → wait → try_reclaim
                                           │
                                      Completion<S>
```

| Decision | Where it lives | What it buys |
|---|---|---|
| Playback, capture or duplex | Request type | The callback has exactly the legs it can use |
| Interleaved, planar or native PCM | Type per leg | No per-block sample-format matching for typed DSP |
| Hard requirements and preferences | Request values | No silent weakening of a hard constraint |
| Actual formats and library work | Prepared plan | Allocate once and reject undesirable adaptation |
| Clock coupling | Mandatory duplex argument | Independent devices require an explicit drift budget |
| Stop and recovery | Owner, control handle and completion | Cancellation from other threads, state returned only after quiescence |

## Read by task

| Client | Main point | Contract |
|---|---|---|
| [Short tone](examples/tone.rs) | Use the negotiated rate and a variable quantum | [Negotiation](docs/negotiation.md) |
| [Record to a worker](examples/record.rs) | Bounded handoff, overflow and end-of-stream | [Callback and sample rules](docs/realtime.md) |
| [Duplex monitor](examples/monitor.rs) | Mixed buffer layouts, adaptive input and recovered state | [Clocks and continuity](docs/clocks.md) |
| [Inspect ASIO channels](examples/native.rs) | Packed bytes, per-lane encoding and no raw pointers | [Desktop mappings](docs/desktop.md) |
| [Meter a Windows render mix](examples/loopback.rs) | Capture an output without microphone fallback | [Native scope](docs/backends.md) |
| [Reopen a lost endpoint](examples/reopen.rs) | Resolve a key, revalidate and bound the retry | [Lifecycle and recovery](docs/lifecycle.md) |

The [mobile mappings](docs/mobile.md) cover app-owned sessions, route changes,
permission boundaries and asynchronous activation. The [type tests](docs/type-tests.md)
show what safe Rust rejects before a driver is involved.

## Verify the design

Use a Rust toolchain supporting edition 2024 with rustfmt and Clippy.
The crate is self-contained and these commands run offline.

```sh
cargo fmt --all -- --check
cargo check --offline --all-targets
cargo clippy --offline --all-targets -- -D warnings
cargo test --offline --doc
cargo doc --offline --no-deps
```

Open `target/doc/sonorous/index.html` for the generated API reference. The
negotiation, buffer, stream and time modules embed their normative guides.
The tests compile client programs and intentionally reject invalid clients.
They make no claims about runtime audio, performance or device compatibility.
