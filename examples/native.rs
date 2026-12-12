//! Inspect real ASIO sample containers without a layout guess or a pointer cast.
//! A hardware-specific inspector can be strict without affecting other clients.
use sonorous::{
    Access, Backend, Choice::Require, Direction, Flow, Host, Native, Port, Result, Target, capture,
    native::Setting,
};
use std::time::Duration;

#[derive(Default)]
struct FirstSample {
    bytes: [u8; 8],
    used: usize,
}

fn main() -> Result<()> {
    let host = Host::connect(Backend::Asio, "channel inspector")?;
    let Some(source) = host
        .inventory()?
        .devices
        .into_iter()
        .find(|dev| dev.direction == Direction::Input)
    else {
        return Ok(());
    };
    let request = capture()
        .input(Port::new(Target::Device(source.id)).access(Require(Access::Exclusive)))
        .format::<Native>()
        .native(Setting::AsioChannels(Direction::Input, vec![3, 0]));
    let ready = host.prepare(&request)?;
    let format = ready.plan().paths.input.native.clone();
    let mut stream = ready.bind_with(FirstSample::default(), |first, input| {
        let Some(bytes) = input.samples.sample(0, 0) else {
            return Flow::Abort;
        };
        first.used = bytes.len();
        first.bytes[..first.used].copy_from_slice(bytes);
        Flow::Finish
    });
    stream.start()?;
    stream.wait(Duration::from_secs(2))?;
    let done = stream.try_reclaim().expect("closed");
    done.outcome.check()?;
    let first = &done.state.bytes[..done.state.used];
    eprintln!("input 3, {:?}, {first:02x?}", format.lanes[0].encoding);
    Ok(())
}
