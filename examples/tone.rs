//! Precompute a short mono tone at the actual rate, then fan it out.
//! No device selection, forced rate, assumed layout or fixed block size.
use sonorous::{Flow, Host, Result, playback};
use std::{f64::consts::TAU, time::Duration};

fn main() -> Result<()> {
    let host = Host::system("tone")?;
    let ready = host.prepare(&playback())?;
    let hz = ready.plan().rate.as_hz();
    let tone: Vec<f32> = (0..hz.round() as usize)
        .map(|n| (0.05 * (TAU * 440.0 * n as f64 / hz).sin()) as f32)
        .collect();
    let mut cursor = tone.into_iter();
    // Own the storage in the processor. A stack-borrowing iterator would not be 'static.
    let mut stream = ready.bind(move |out| {
        for frame in out.samples.chunks_exact_mut(out.channels) {
            let Some(sample) = cursor.next() else {
                return Flow::Finish; // The remainder was pre-silenced.
            };
            frame.fill(sample);
        }
        if cursor.len() == 0 {
            Flow::Finish
        } else {
            Flow::Continue
        }
    });
    stream.start()?;
    stream.wait(Duration::from_secs(3))?.check()
}
