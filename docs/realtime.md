# The callback contract

The native adapter owns admission. Each admitted call receives one nonempty
block per direction. It must return before any other call for this stream
can begin. Different streams may run concurrently. No particular thread
identity, priority, deadline accuracy or uninterrupted delivery is promised.
The closure and its named state are `Send + 'static`. They need no `Sync`
bound. A migration between calls transfers exclusive access.

## What happens on each call

1. Reacquire or validate all native storage. Check size arithmetic, layout,
   alignment, accessible lifetime, ownership and the maximum after adaptation.
   A zero-length poll never generates a user call. Malformed storage causes
   `MalformedBuffer`. A changed contract causes `Changed` before an invalid
   block is admitted.
2. Finish any permitted input work. Initialize every application output
   sample to **numerical silence**. Input is immutable. Output samples are
   disjoint from one another, from live input and from everything concurrently
   accessed by the host. A device, DMA engine or driver that cannot grant this
   exclusivity requires staging or refusal.
3. Issue a fresh borrow for one invocation. Duplex uses equal frame counts
   and one call index. It can have different encodings, channel counts,
   layouts, epochs, native positions and signal times. The user can copy
   timing metadata out. Safe Rust cannot store sample references in state.
4. Commit the entire output on Continue or Finish, including any silent
   remainder. Finish admits no further calls. A partially filled final block
   still counts as a full block. Abort or an unwinding panic discards the
   current output or replaces it with silence before native submission.
   Already committed packets may still be audible.
5. Release or return every native buffer once, after all borrows end. Keep
   submitted memory unavailable for reuse for as long as native ownership
   requires. Reacquire addresses even if the previous cycle had identical
   dimensions.

On the normal processing path the library must make **no** heap allocation
or deallocation, blocking lock acquisition, unbounded retry, file or network
I/O, logging, user destructor calls, or control-plane calls. Native buffer
operations prescribed by the real-time interface are allowed. A blocking
transport must be serviced outside the processor's critical section on a
suitable worker. Prepare reserves scratch, queue and conversion storage for
the published maxima. Adapters unable to bound that work must refuse the plan.

Users have the same obligations. Rust enforces borrow rules, not a time
budget. Even the last drop of an `Arc`, logging an error, a scoped thread join
or waiting for a GUI can violate the contract. The permitted library calls in
a processor are the borrowed view accessors and iterators, copying value
metadata, and `try_push` or `try_pop` on an existing pipe. Use `Flow` to
stop. For background on why ordinary locks are dangerous, see
[PortAudio's callback guidance](https://files.portaudio.com/docs/v19-doxydocs/writing_a_callback.html).

## Exact sample semantics

* The negotiated layout count is in 1 through 65,535. Interleaved storage
  has exactly `frames × channels` initialized samples in frame-major order.
  Planar storage has exactly one contiguous slice per channel of length
  `frames`. Neither representation permits a gap between adjacent elements
  of a slice. Primitive views use natural alignment and native byte order.
* Index arithmetic is checked before constructing references. Each slice
  fits one allocation and the Rust slice size limit. Group numbers identify
  allocations within a call. A lane addresses each container independently.
  The native byte view exposes all bytes of an initialized container, never
  an uninitialized gap or the memory between strided channels. Aliasing
  even a single mutable byte is forbidden. Bit-strided or compressed data
  must be converted into a representable native client format by the host
  or refused.
* Decode an integer container by reading its byte order, right shifting
  by `shift`, extracting `bits` bits, then sign extending signed data or
  subtracting the unsigned midpoint. The scale is two to the power
  `bits - 1`. Divide by this scale for normalized float. Signed zero, offset
  binary midpoint and positive floating-point zero encode silence. Ignore
  endianness for matching one-byte containers, irrespective of structural
  equality of descriptors.
* A library float-to-integer conversion maps NaN to silence, clamps infinite
  and finite overrange values, scales, rounds to nearest with ties to even
  and saturates to the representable range before applying unsigned bias.
  Integer-to-integer conversion uses the same normalized model without
  intermediate precision loss. No implicit dither. A floating-point
  destination uses standard rounding and preserves headroom where possible.
  Direct data is never normalized or sanitized. The caller must supply
  finite, device-appropriate output. Adapters may only expose native output
  where every bit pattern is memory-safe for the host to receive.
* Padding must be initialized before a byte borrow. On output, clear unused
  low bits and obey `Lane.padding` for high bits. A direct writer is
  responsible for canonical padding. If a driver makes a stronger condition
  a safety requirement, the adapter must enforce it or reject direct access.

For example, little-endian bytes `00 00 80` with 24 signed bits, three bytes
and shift zero represent −1.0. Bytes `00 00 00 80` with 24 signed bits,
four bytes and shift eight have the same value. Treating the second sample
as three packed bytes would corrupt the next address. A two-channel 16-bit
interleaved packet of 1,536 bytes has 384 frames. A packet of 1,535 bytes
is malformed, even if integer division produces a plausible prefix.

## Handoff under load

A pipe has one movable producer and one movable consumer. The queue is
bounded by complete blocks, with all storage allocated at construction.
Operations must finish in a bounded number of steps plus a bounded copy.
Unsupported atomic capabilities must be reported at creation. A successful
write publishes all samples and timing together in FIFO order. Only
successful reads consume a block. Choose an application policy for a full
queue, such as dropping the attempted packet and counting it, or aborting
a take. No unread data is evicted. A short playback read leaves the untouched
tail silent only if the caller has not otherwise written there.

A writer drop permits remaining reads before EOF. A reader drop prevents
future writes. A concurrent operation may complete if it linearized before
the drop. Neither endpoint's destructor is promised real-time safe. Keep
it in processor captures or recovered state until cleanup.

## Panic boundary

No panic may unwind through a native frame. In unwind builds a processor
panic poisons the processor, stops admission and reports
`ProcessorPanicked`. Retire captured objects and the panic payload away
from the audio callback. Recoverable named state is returned only after
quiescence and may violate application invariants. A panic hook, unwinding
stack locals, a second panic or an abort profile can still block or end
the process. Real-time guarantees apply to successful processing only.
The API has no promise of recovery from process termination.
