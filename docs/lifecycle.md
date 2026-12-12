# Ownership, termination and recovery

A stream is a single run. Reopening spends a fresh reservation. That keeps
a changed device, a new timing origin and a new processor lifetime together.
Silence or pause inside a still-running DSP graph is an application decision.
To relinquish hardware, stop and reclaim.

## Who owns what

| Value | May move to another thread | May be shared concurrently | Purpose |
|---|---|---|---|
| Host, Watch, Prepared, Stream | No | No | Control on their creating thread |
| Inventory, Request, Plan, Error | Yes | Yes | Owned data and diagnostics |
| Control | Yes | Yes | Observe and stop from any control thread |
| Bound processor and named state | Yes | Exclusively accessed during calls | Move with the scheduled work |
| Each pipe endpoint | Yes | No | Single writer or single reader |
| Samples | Borrowed for this call | Subject to ordinary Rust aliasing | Never retain across calls |

The owner can be a dedicated application thread. The adapter owns any
necessary driver thread or dispatch loop. Waits must make progress without
a manual owner-thread pump. A host that needs an unavailable external
context fails at connect or prepare. Applications should keep required UI
and session dispatch running and avoid blocking their event loops. A bounded
wait cannot force a hung native driver or user callback to return.

A child keeps its native context alive after the original host handle
is dropped. A prepared reservation owns both duplex legs and all bounded
workspaces. Dropping it unbound releases them on the control side. Binding
moves in the processor and optional state without calling user code. No
further native negotiation occurs during binding. The ordinary Rust
allocation-failure policy applies to infallible ownership transfers.

## State machine

```text
prepare  ->  Prepared  --bind-->  Ready  --start-->  Starting  -->  Running
                                    |                   |              |
                                    |                   |       Finish or Drain
                                    |                   |              v
                                    |                   |          Draining
                                    |                   |              |
                                    +-------------------+------->  Closing
                                                                       |
                                                                       v
                                                               Closed(outcome)
                                                                       |
                                                                try_reclaim
                                                                       v
                                                               Completion<S>
```

Abort and terminal failure can enter Closing from **every** nonterminal
state. Start can fail synchronously. An accepted start may enter Running,
execute a callback and even close before `start` returns. A late start
notification cannot reopen a closing stream. Neither a stop request nor
successful start is proof that a processor has run.

| Operation | Rule |
|---|---|
| Start in Ready | Consume the activation opportunity. Recheck the contract before admitting work. Immediate native failure returns the same cause retained for closure. |
| Start in any other state | Return InvalidState without changing the state or outcome. |
| Stop before Running | Both modes cancel activation and resolve as Aborted unless a terminal fault intervenes. |
| Drain in Running | Close admission atomically, allow the one admitted call to complete, then flush buffered output and retire input. |
| Finish from a callback | Commit the block and initiate the same drain. |
| Abort before close | Close admission, suppress uncommitted output, cancel a pending drain and discard queued output where possible. |
| Repeated stop | Same or weaker requests have no effect. Any stop after Closed is a no-op. |
| Wait | A successful observation always contains an outcome, even if activation failed. Timeout leaves ownership and stop intent unchanged. |
| Reclaim | Succeeds exactly in Closed. Otherwise returns the same owning stream. No wait or cancellation is implicit. |
| Drop of Stream | Request abort if active, give up recovery and delegate retirement. Never join on Drop. A retained Control can still observe closure. |

The diagram omits host-initiated transitions for readability. Closing is a
**retirement barrier**. The first terminal error observed before publication
wins over abort, which wins over normal finish. This includes errors during
drain and native release. A native cancellation acknowledgement caused by
our own abort is not a new error. Suppress stale notifications from old
incarnations. Serialize callback admission, output commitment and control
intent so a racing abort either suppresses that commit or follows it.
A stop can return while an admitted call still owns its buffers.

Finish means every accepted output block was submitted. Report Consumed
only on positive evidence from the client queue. Submitted is permitted
when consumption cannot be observed. An adapter that destroys still-needed
packet storage has not fulfilled submission. Capture returns NoOutput.
A flush failure is an error. None of these acknowledgements promises that
a human heard the signal.

## Quiescence and state recovery

Publish Closed only after all borrowed blocks have expired, no future
processor entry is possible, the processing closure and captures have been
retired off the audio thread, and the native stream has been released or
permanently isolated after a release error. A failing native close never
licenses reuse of live buffers. If the driver cannot prove it has let go,
retain affected native resources outside application ownership until safe.
A hung callback or unisolatable driver may keep the stream in Closing.
Never manufacture a successful join to meet a timeout.

Named state from `bind_with` stays alive through Closed independently of
the processing closure. A successful reclaim transfers it once, including
after failure or cancellation. Without reclaim the owner or a non-audio
cleanup thread destroys it after quiescence. Captures and state must
tolerate destruction on a different thread. Application destructors must
not wait for their own stream to close. In particular a pipe writer captured
**by the closure** signals EOF before Closed. A writer stored **in named
state** can remain open until the caller drops the reclaimed state.

A control token never keeps the processor running. Its coherent status
persists after the owner goes away. Revisions identify one stream and one
transition. A foreign revision is invalid. Snapshot and sleep registration
must be race-free. Return immediately on an outdated revision or closure.
Observers may miss intermediate states. They cannot lose the final cause.
Counters and latency updates alone do not change the revision. Poll when
metering. A zero-duration wait is a poll. A watch timeout returns None,
whereas stream and revision waits report Timeout.

## Adversarial traces

| Timeline | Required observation |
|---|---|
| Start accepted, unplug, late native started callback | Closed with DeviceLost. Late start admits no work. |
| Final callback returns Finish, cancellation wins before commit | Output suppressed. Outcome Aborted. |
| Finish committed, drain underway, device vanishes | Outcome Failed with DeviceLost. Already released samples cannot be retracted. |
| Stop requested, wait expires, callback returns | The caller still has the stream. Wait again or observe closure through Control. |
| Control stops a bound but inactive stream | No user calls. Reclaim returns the original state unchanged. |
| Observer sleeps through every transition | One status read yields Closed with the retained outcome and totals. |
| Host interrupts capture while the app is backgrounded | Close with Interrupted, never silently restart on resume. |
| User just changed the default microphone | Existing logical capture stays pinned. Explicitly choose a new target before preparing again. |

## Recovery is a policy decision

Device loss, interruption, a changed format and loss of clock coupling
are terminal. The application observes the cause, waits for quiescence,
reclaims usable state, refreshes inventory and revalidates capture consent.
It can now prepare again, compare both plans and rebuild rate-dependent
state and delay lines. A new run has new epochs. Never reuse sample counters
or driver addresses across runs. Recovery that would switch microphones,
weaken exclusive access or silently replace a clock policy requires a new
request from the application.
