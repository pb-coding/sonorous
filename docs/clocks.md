# Clocks, continuity and duplex

At 48 kHz, a 128-frame block spans about 2.67 ms of signal. It might be
requested 12 ms before presentation, or less than a millisecond before
a deadline. The block length alone establishes neither quantity.

## Four coordinates

| Quantity | Identifies | Correct use |
|---|---|---|
| `Timing.call` | Processor invocation, starting at zero | Pair both sides of one duplex call |
| `(epoch, frame)` | First application frame on a continuous path segment | Schedule DSP and detect resets |
| `(Path.clock, native_frame)` | An optional sample-clock identity and a native frame observation | Track a single path's device progression |
| `(Stamp.base, nanos)` | A point on a named monotonic timebase | Compare times only when the base matches |

A shared sample clock establishes rate coupling at the client boundary.
It does not establish a common sample counter origin or equal input and
output latency. A common timebase makes timestamps comparable. It does
not prove synchronized sample clocks. Tokens for clocks, timebases and
epochs must never compare equal by accidental reuse across hosts, resets
or new streams. If identity cannot be established, leave it absent.

`signal` refers to frame zero **of this block**. On input it represents
capture, on output projected presentation. `callback` is the same entry
observation for both sides. A deadline must come from host scheduling
information. Estimates include conversion and buffering delay where known.
Withhold an invalid native observation. A valid independent estimate is
allowed only when labelled estimated. A synthesized frame has no observed
capture time. Unknown uncertainty is not a zero error bar. Leave
`native_frame` absent if conversion prevents an unambiguous integral
position. Sample-clock reset or wrap requires safe extension or a new epoch.

For example, input at 1,000 ms, callback at 1,005 ms and output at 1,012 ms
on one timebase imply a 12 ms signal separation. With respective input and
output error bounds of 0.3 and 0.5 ms, the conservative interval is
11.2 through 12.8 ms. A host correlation brackets a new timebase reading with
application instants. If the bracket is 200 µs wide, its midpoint adds up to
100 µs sampling ambiguity before adding reading uncertainty and clock drift.
Use signed wide arithmetic when subtracting readings. Repeat correlations
over time. Never reinterpret the timebase origin as Unix time.

## Discontinuities

* The first admitted frame in a direction has index zero. Subsequent
  blocks advance by the previous block's frame count. A loss, uncertain
  continuity, clock reset or transition between startup synthesis and
  acquired input opens a new epoch at zero. A new epoch can have no gap.
  Call indices continue across epochs. Never silently wrap frame counters.
* A gap counts frames **missing before** this block in application units.
  A native loss whose converted length is uncertain yields Unknown.
  A host xrun is a separate observation and may accompany a gap, silence,
  a bad timestamp, or none of those. Do not double-count filled silence
  as missing frames. Input explicitly marked silent still advances time.
* Never present a block that spans two epochs. If a discontinuity lands
  halfway through a fixed capture block, discard the unexposed prefix,
  include it in loss accounting, reset filter history and begin again
  with the first post-break sample. Where a paired output cannot wait,
  close with `ClockLost` instead of splicing timelines. A variable quantum
  may end the previous block early within its bounds.
* A change in known content provenance within a continuous block can use
  Mixed. Silence based on host policy is distinct from a missing packet.
  Loss after the final callback remains visible in terminal counters.
  `Status` reports cumulative totals. Frame and call counters count admitted
  application work, not audible samples.

For example, an adapter has accumulated 80 of 128 input frames when it
detects 24 missing frames. If the clock mapping remains exact, the next
complete callback starts a fresh epoch with `Gap::Frames(104)`. If the
driver only reported an overrun, use Unknown and preserve the 80 known
discarded frames in cumulative loss statistics.

## Duplex policies

**Shared** requires positive evidence that both native client paths have
one sample-clock domain. Publish equal, present clock IDs. Linking start
commands, matching nominal rates or serving two devices from one thread
is insufficient. A server may itself maintain a synchronized domain over
different physical clocks. The claim ends at the server. Loss of coupling
closes both legs. Where startup needs native playback priming, the
adapter may prefill native silence before admitting acquired input only
when buffering is authorized. Include that delay in the plan's estimate.
No synthetic input is delivered under Shared.

**Adaptive** uses output as the cadence and an explicit, bounded input
queue. The target must be positive and below capacity. Maximum correction
is positive and below one million ppm. Prepare must also validate the
block maximum, conversion history and burst sizes against the stated
budget. Queue occupancy excludes filter scratch. Both capacity and target
are in equivalent application frames. Positive correction consumes more
input per output frame. The consumption ratio is

```text
(native input rate / application rate) × (1 + correction_ppm / 1,000,000)
```

Report the current queue fill immediately before consuming the block
and the applied correction rounded to the nearest integer ppm. Both are
absent on output and outside adaptive operation. A tracking step is
mandatory even when the instantaneous correction is zero. Keep the queue
bounded without dropping or repeating individual samples to fake lock.

Until target fill and the first complete block are available, the processor
may receive entire input blocks of marked synthetic silence, with no
capture timestamp. Count these frames and enter a new epoch on real input.
An application requiring a startup deadline can observe status and abort
from a control thread. After priming, failure to produce a complete paired
block, queue exhaustion, overflow or a proven need for sustained correction
outside the authorized range is terminal `ClockLost`. No silent shift to
an asynchronous pair. Two independent streams remain the alternative
for applications that implement their own synchronization.

**Budget check.** At 48 kHz and 100 ppm relative skew, the offset grows
4.8 frames per second. A 192-frame cushion drains in 40 seconds without
correction. With a 50 ppm correction ceiling the best remaining mismatch
is 2.4 frames per second, so the cushion buys at most 80 seconds in the
draining direction. Matching rates at open cannot establish long-term lock.
