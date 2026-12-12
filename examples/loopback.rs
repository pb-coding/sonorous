//! Capture the mix of the selected Windows render endpoint.
//! There is no attempt to use the default microphone on any failure.
use sonorous::{
    Access, Backend, Choice::Require, Direction, Flow, Host, Port, Result, Role, Target, capture,
};
use std::time::Duration;

fn main() -> Result<()> {
    let host = Host::connect(Backend::Wasapi, "render meter")?;
    let Some(sink) = host
        .inventory()?
        .devices
        .into_iter()
        .find(|d| d.direction == Direction::Output && d.defaults.contains(&Role::System))
    else {
        eprintln!("no default output");
        return Ok(());
    };
    let request =
        capture().input(Port::new(Target::Loopback(sink.id)).access(Require(Access::Shared)));
    let ready = host.prepare(&request)?;
    let mut stream = ready.bind_with(0.0_f32, |peak, block| {
        for &sample in block.samples {
            *peak = peak.max(sample.abs());
        }
        Flow::Finish
    });
    stream.start()?;
    // A silent system may supply no packet before this deadline.
    stream.wait(Duration::from_secs(2))?;
    let done = stream.try_reclaim().expect("closed");
    done.outcome.check()?;
    eprintln!("first packet peak {}", done.state);
    Ok(())
}
