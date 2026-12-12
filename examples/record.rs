//! Hand off 200 mono blocks to a worker. Reject known continuity failures.
//! The worker consumes to EOF, including blocks queued before shutdown.
use sonorous::{
    Channels,
    Choice::Require,
    Flow, Host, Interleaved, Outcome, Port, capture,
    pipe::{self, PopError},
    time::{Content, Gap},
};
use std::{
    num::{NonZeroU16, NonZeroUsize},
    time::Duration,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The host application has already obtained recording permission.
    let mono = NonZeroU16::new(1).unwrap();
    let request = capture()
        .input(Port::default().channels(Require(Channels::Count(mono))))
        .format::<Interleaved<i16>>();
    let ready = Host::system("field recorder")?.prepare(&request)?;
    let max = ready.plan().quantum.max;
    let (mut tx, mut rx) = pipe::blocks(NonZeroUsize::new(16).unwrap(), mono, max)?;
    let worker = std::thread::spawn(move || {
        let mut scratch = vec![0_i16; max.get() as usize];
        let mut total = 0_u64;
        loop {
            match rx.try_pop(&mut scratch) {
                Ok(packet) => {
                    let block = &scratch[..packet.samples]; // File I/O belongs here.
                    total += block.len() as u64;
                }
                Err(PopError::Empty) => std::thread::sleep(Duration::from_millis(1)),
                Err(PopError::Closed) => return total,
                Err(PopError::TooSmall(_)) => unreachable!("one plane at the negotiated maximum"),
            }
        }
    });
    let mut stream = ready.bind(move |input| {
        let t = input.timing;
        if t.xrun
            || t.gap != Gap::None
            || (t.call > 0 && t.frame == 0)
            || !matches!(t.content, Content::Ordinary | Content::Silent)
            || tx.try_push(input.samples, Some(t)).is_err()
        {
            return Flow::Abort;
        }
        if input.timing.call >= 199 {
            Flow::Finish
        } else {
            Flow::Continue
        }
    });
    stream.start()?;
    let outcome = stream.wait(Duration::from_secs(30))?;
    // The closure and its writer have been retired before wait returns.
    let samples = worker.join().expect("worker completed");
    outcome.check()?;
    let counts = stream.control().status().input.expect("capture");
    if !matches!(outcome, Outcome::Finished(_))
        || counts.xruns != 0
        || counts.lost_frames != 0
        || counts.unknown_gaps != 0
        || counts.synthetic_frames != 0
        || counts.frames != samples
    {
        return Err("incomplete take".into());
    }
    eprintln!("{samples} samples, {outcome:?}");
    Ok(())
}
