//! Two independently clocked devices, explicit buffering and bounded drift.
//! Only use with appropriate input/output routing, e.g. headphones.
use sonorous::{
    Adapt, Channels, Choice::Require, Clocking, Flow, Frames, Host, Interleaved, Layout, Planar,
    Port, Quantum, Rate, Result, Stop, duplex,
};
use std::{num::NonZeroU32, time::Duration};

#[derive(Default)]
struct Meter {
    peak: f32,
    discontinuities: u64,
}

fn main() -> Result<()> {
    let host = Host::system("monitor")?;
    let stereo = Port::default()
        .channels(Require(Channels::Ordered(Layout::stereo())))
        .adapt(Adapt::Resample);
    let request = duplex(Clocking::Adaptive {
        max_ppm: NonZeroU32::new(500).unwrap(),
        target: Frames::new(384).unwrap(),
        capacity: Frames::new(1024).unwrap(),
    })
    .input(stereo.clone())
    .output(stereo)
    .formats::<Interleaved<f32>, Planar<f32>>()
    .rate(Require(Rate::hz(48_000)?))
    .quantum(Quantum::Fixed(Frames::new(128).unwrap()));

    let ready = host.prepare(&request)?;
    eprintln!("input work {:?}", ready.plan().paths.input.steps);
    let mut stream = ready.bind_with(Meter::default(), |meter, input, mut out| {
        if input.timing.frame == 0 && input.timing.call != 0 {
            meter.discontinuities = meter.discontinuities.saturating_add(1);
        }
        for (c, plane) in out.samples.iter_mut().enumerate() {
            for (dst, src) in plane.iter_mut().zip(input.samples[c..].iter().step_by(2)) {
                *dst = if src.is_finite() {
                    src.clamp(-1.0, 1.0) * 0.1
                } else {
                    0.0
                };
                meter.peak = meter.peak.max(dst.abs());
            }
        }
        Flow::Continue
    });
    stream.start()?;
    let control = stream.control();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(2));
        control.stop(Stop::Drain);
    });
    stream.wait(Duration::from_secs(5))?;
    let done = stream.try_reclaim().expect("wait observed quiescence");
    done.outcome.check()?;
    eprintln!(
        "peak {}, timeline breaks {}",
        done.state.peak, done.state.discontinuities
    );
    Ok(())
}
