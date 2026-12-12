//! Reopen after device loss only if the saved output identity resolves.
//! One bounded retry. Existing streams never migrate implicitly.
use sonorous::{
    Choice::{Prefer, Require},
    ErrorKind, Flow, Frames, Host, Outcome, Port, Quantum, Rate, Result, Target,
    device::DeviceKey,
    negotiation::Probe,
    playback,
};
use std::time::Duration;

fn attempt(host: &Host, key: &DeviceKey) -> Result<()> {
    let id = host.resolve(key)?;
    let request = playback()
        .output(Port::new(Target::Device(id)).period(Prefer(Frames::new(128).unwrap())))
        .rate(Require(Rate::hz(48_000)?))
        .quantum(Quantum::AtMost(Frames::new(256).unwrap()));
    match host.probe(&request)? {
        Probe::Candidate(candidate) => {
            eprintln!("tentative period {:?}", candidate.paths.output.period)
        }
        Probe::Unknown => eprintln!("negotiation requires a reservation"),
    }
    let ready = host.prepare(&request)?;
    eprintln!("actual preference misses {:?}", ready.plan().misses);
    let mut stream = ready.bind(|_| Flow::Finish);
    stream.start()?;
    match stream.wait(Duration::from_secs(2))? {
        Outcome::Failed(error) => Err(error),
        outcome => outcome.check(),
    }
}

fn main() -> Result<()> {
    let host = Host::system("output check")?;
    let (inventory, mut watch) = host.watch()?;
    let Some(key) = inventory
        .devices
        .into_iter()
        .filter(|device| device.direction == sonorous::Direction::Output)
        .find_map(|device| device.key)
    else {
        return Ok(());
    };
    match attempt(&host, &key) {
        Err(err) if err.kind() == ErrorKind::DeviceLost => {
            if watch.changed(Duration::from_secs(5))?.is_none() {
                return Err(err);
            }
            attempt(&host, &key)
        }
        other => other,
    }
}
