# Type boundaries checked with rustdoc

These are consumer tests. Each rejected example isolates one API misuse. The last
block checks the sendable side of the same contracts. Run `cargo test --doc`.

## A callback cannot retain input

```compile_fail,E0521
use sonorous::{Capture, Flow, Prepared};
fn bad(ready: Prepared<Capture>) {
    let _stream = ready.bind_with(None::<&'static [f32]>, |saved, input| {
        *saved = Some(input.samples);
        Flow::Continue
    });
}
```

## An output slice cannot escape either

```compile_fail,E0521
use sonorous::{Flow, Playback, Prepared};
fn bad(ready: Prepared<Playback>) {
    let _stream = ready.bind_with(None::<&'static mut [f32]>, |saved, out| {
        *saved = Some(out.samples);
        Flow::Continue
    });
}
```

## Recording provides no mutable input

```compile_fail,E0596
use sonorous::Input;
fn bad(input: Input<'_>) {
    input.samples.fill(0.0);
}
```

## Two outstanding writable plane borrows need the disjoint iterator

```compile_fail,E0499
use sonorous::{Output, Planar};
fn bad(mut out: Output<'_, Planar<f32>>) {
    let a = out.samples.get_mut(0).unwrap();
    let b = out.samples.get_mut(0).unwrap();
    a.copy_from_slice(b);
}
```

## A processor cannot close over thread-local ownership

```compile_fail,E0277
use sonorous::{Flow, Playback, Prepared};
use std::rc::Rc;
fn bad(ready: Prepared<Playback>) {
    let local = Rc::new(0.5_f32);
    let _stream = ready.bind(move |out| {
        out.samples.fill(*local);
        Flow::Continue
    });
}
```

## A reservation is consumed once

```compile_fail,E0382
use sonorous::{Flow, Playback, Prepared};
fn bad(ready: Prepared<Playback>) {
    let _first = ready.bind(|_| Flow::Finish);
    let _second = ready.bind(|_| Flow::Finish);
}
```

## A playback request has no input leg

```compile_fail,E0599
use sonorous::{playback, Port};
let _request = playback().input(Port::default());
```

## An arbitrary Rust type cannot become sample memory

```compile_fail,E0277
use sonorous::{capture, Interleaved};
let _request = capture().format::<Interleaved<bool>>();
```

## Cross-thread clients get a control handle

```compile_fail,E0277
fn transferable<T: Send>() {}
transferable::<sonorous::Stream>();
```

## A queue endpoint cannot be shared concurrently

```compile_fail,E0277
fn shared<T: Sync>() {}
shared::<sonorous::pipe::Writer<i16>>();
```

## Positive controls

```no_run
use sonorous::{Control, Error, Output, Planar, Playback, Request, pipe};
fn shared<T: Send + Sync + 'static>() {}
fn movable<T: Send + 'static>() {}
shared::<Control>();
shared::<Error>();
shared::<Request<Playback>>();
movable::<pipe::Writer<i16>>();
movable::<pipe::Reader<i16>>();
fn stereo(mut out: Output<'_, Planar<f32>>) {
    let mut planes = out.samples.iter_mut();
    let left = planes.next().unwrap();
    let right = planes.next().unwrap();
    right.copy_from_slice(left);
}
```
