# What a successful prepare means

A client that can render any rate asks for none. A client with a fixed DSP
graph asks for its **application** rate. A recorder that must receive a device's
original 96 kHz samples also constrains the **native** rate and forbids
unwanted work on the input. All three are different requests.

## Four boundaries

| Boundary | Caller can rely on | Caller must still check |
|---|---|---|
| Inventory | Endpoint identity, direction and the snapshot's role assignments | Changes since enumeration, permission, busy devices |
| Probe | A correlated candidate, an explicit unknown, or a known failure | No resources reserved, no promise about the next open |
| Prepare | A stopped reservation with the complete application and native client formats | Missed preferences, transformations, route stability and timing estimates |
| Start | Activation was accepted | Asynchronous failure, actual first block and eventual closure |

The plan on the reservation is authoritative. A cloned plan is data, never a
token to reopen a device. Reject an unacceptable plan by dropping its
reservation. Acceptance consists of consuming it with `bind` or `bind_with`.
A reservation can become invalid before use. Starting it must fail or close
with an error before admitting any incompatible callback.

The host must not activate a microphone merely to answer a probe. Prepare can
acquire exclusive resources and configure a native client. It cannot deliver
application data, initiate a permission prompt or assume control of an
app-owned session. If a platform requires activation to establish the format,
the host application establishes that session first. If only a live start can
validate a bounded candidate, prepare may promise that candidate only when it
can prevent any incompatible data from crossing the callback boundary.
Unsupported operations fail explicitly.

## Identity and consent

* Each host is one backend connection. A client name is a nonempty label without
  embedded NUL. The system constructor selects a general-purpose OS backend,
  with the chosen identity observable before any stream request. A connection
  failure is reported. Explicit host connections never fall back.
* `DeviceId` is a directional logical endpoint incarnation. Names are display
  text and not unique. A duplex interface may appear twice. Using an ID from
  another host or the wrong direction is invalid. A stale ID is lost. IDs
  cannot be recycled into live or retained observations. A persistent key
  is a local, sensitive hint. An ambiguous lookup fails even when both names
  match. Do not log serialized keys.
* Defaults are resolved once per prepare. Absence of the requested role is
  `NoDefault`. The library never substitutes another role, microphone or mix.
  A subsequent default change alone leaves a reserved logical endpoint alone.
  To follow defaults, watch, choose and prepare again. Reconfirm input scope
  with the user where needed.
* A managed endpoint can hide routing changes, including changes in graph
  connections. A fixed endpoint promises the backend can prevent unapproved
  source or destination substitution. Require a fixed route for sensitive
  recordings. Inability to prove stability is grounds for refusal. Even with
  managed routing, an observed change of actual source or destination closes
  the stream with `Changed` or `DeviceLost`. In-flight data may predate the
  notification. A backend with invisible routing cannot offer a privacy
  guarantee about downstream hardware.
* Explicitly requesting `Setting::JackPorts` makes the exported ports
  themselves the endpoint. External patching is then part of the requested
  behavior. It cannot satisfy a fixed route. On an observed connection edit,
  invalidate latency and start a fresh epoch on the affected leg. Loss of
  the exported port itself still ends the stream.
* Loopback takes an output ID and yields an input. It means the endpoint mix.
  A process filter, a microphone, or a partial projection cannot satisfy it.
  Known permission denials fail even when a native client would return zeros.
  The application owns focus, permissions, session activation and any required
  usage descriptions. No stream changes another stream's session policy.
* The watch subscribes before establishing its baseline. Invalidations coalesce
  into a dirty bit and a new generation. Refresh returns a full replacement.
  A change racing refresh belongs either to that result or to the next dirty
  generation. A failed refresh loses no notification. An adapter without a
  reliable watch returns `Unsupported`. Polling inventory remains possible.
  Intermediate hotplug history is deliberately unavailable.

## Negotiation rules

For a settings panel, `Host::profiles` exposes correlated rows with period
rules scoped to each row. A partial list can omit valid configurations,
especially for continuous rate domains. Complete covers the advertised
native format and access combinations at that instant only. Unspecified
periods remain unknown. Neither list proves availability, a particular
buffer capacity or compatibility with a second endpoint.

1. Validate units, nonempty layouts, PCM containers, direction, ID ownership,
   conflicting settings, clock budgets and size arithmetic. An invalid
   request fails even when the malformed value was only preferred. Setters
   replace the previous scalar choice. Native settings accumulate. Repeated
   settings of the same kind for the same scope are invalid.
2. Resolve targets. Intersect **whole** native configurations and allowed
   application transformations with every requirement. This includes both
   legs of a duplex stream, their joint activation limits and all required
   settings. Never take the Cartesian product of observed channel counts,
   rates and periods. A hard constraint whose truth is unknown cannot pass.
3. Rank feasible candidates by the first differing preference they meet.
   The order is application rate, then channels, access, native rate,
   encoding, period and capacity. For each per-leg field input comes before
   output. An exact match beats a miss. No numerical distance metric is
   implicit. Ties favor no clock or rate conversion, no precision loss,
   fewer copies, then the backend's usual configuration and stable enumeration
   order. This ranking applies to candidates the adapter can actually negotiate.
   It does not imply exhaustive discovery of a driver's private modes.
4. An omitted access preference uses the backend's ordinary access. Never seize
   exclusive access on a shared-by-default host just to improve a match.
   A caller may opt into that with an exclusive preference or requirement.
   A backend whose only ordinary mode is exclusive must report it. With an
   explicit shared preference on such a host, report a miss. A hard shared
   constraint still fails. Unknown access satisfies neither hard choice.
5. Acquire both legs as one reservation, read back effective parameters and
   revalidate the tuple. Release any partial acquisition on failure. Where a
   native operation cannot be undone reliably, refuse it before acting. Record
   every preference miss with its requested value and leg. The corresponding
   actual value is in the plan. Native settings are mandatory. Never drop a
   setting or retry a weaker configuration invisibly.

`InvalidRequest` covers malformed or contradictory input, including a foreign
native setting. `Unsupported` covers a missing backend operation or guarantee.
`NoMatch` covers a valid but infeasible tuple. Use `Busy` for current contention.
Expose conflicting fields when known without claiming an irreducible set.
Keep the original native code and failing operation. Do not infer permanent
incompatibility from a transient failure.

## Boundaries of adaptation

| Permission | Additional work allowed | Example |
|---|---|---|
| Direct | Native, initialized, aligned storage borrowed until return | JACK planes borrowed by a planar processor |
| Repack | Copy, stage, reblock, repack losslessly, permute known channels | Two interleaved channels split into separate planes |
| Convert | PCM numeric conversion and precision changes | Signed 24-bit input delivered as float |
| Resample | Nominal rate conversion | A 44.1 kHz file player driving a 48 kHz client |

Permissions are cumulative ceilings. The default is Convert, variable quantum,
system role and otherwise unconstrained values. The native byte view always
tightens its own leg to Direct, even if a more permissive port was supplied.
Direct forbids splitting and coalescing as well as copying. Output initialization
and suppressing a failed output block remain mandatory. If direct access cannot
meet either requirement, reject it. A known layout permutation is a bijection.
No level invents speaker positions, duplicates channels, folds channels down
or guesses a mapping for unknown lanes. An explicit native channel selection
establishes the native client's channel set before this comparison.

Application rate is common to both legs. Without Resample, require equality
with each native nominal rate. Adaptive clock tracking is an extra, explicit
permission to adjust the input consumption ratio about its nominal value.
It requires at least Convert on input, and Resample there when nominal rates
differ. A native or Direct adaptive input is invalid. Native output may drive
an adaptive pair if it independently meets all output obligations.

A plan lists transformations in signal order, native to application on capture,
application to native on playback. Include buffering and tracking even if fused
with conversion. Empty steps mean direct borrowing at the native client boundary.
The OS mixer, graph and driver remain beyond that observation. No portable
request claims a bit-perfect path to a physical transducer.

## A counterexample to greedy matching

A single endpoint offers these two inseparable tuples. Its shared server
period must be used directly, but the library may reblock.

| Candidate | Channels | Native rate | Period |
|---|---|---|---|
| A | 8 discrete | 48,000 Hz | 192 |
| B | Left, right | 96,000 Hz | 96 |

With 8 channels required, 96 kHz preferred, fixed 128 application frames
and Convert, only A survives. The plan reports a rate miss, 48 kHz, a
192-frame period, a 128-frame quantum and a reblocking step. With 96 kHz
required as well, the answer is `NoMatch`. If Resample is explicitly allowed,
A can satisfy the **application** rate but still cannot satisfy a **native**
96 kHz requirement. With Direct and fixed 128 neither tuple works. These
answers all follow from the same two advertised modes.
