//! Explicit nested protocol probe. No authentication or real session security.
mod buffer;
mod protocol;
use std::time::{Duration, Instant};
use wayland_client::Connection;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.is_empty() || args == ["--help"] {
        println!(
            "bd-lock --protocol-probe [--test-unlock-after-ms N | --test-abandon-after-ms N]\nTEST ONLY: requires the compositor-created socket on fd 0. No authentication. Never use as a real lock screen."
        );
        return Ok(());
    }
    if args.first().is_none_or(|arg| arg != "--protocol-probe")
        || !matches!(args.len(), 1 | 3)
        || std::env::var("WAYLAND_SOCKET").as_deref() != Ok("0")
        || std::env::var("BD_LOCK_PROTOCOL_FIXTURE").as_deref() != Ok("private-socket-pair")
        || std::env::var_os("WAYLAND_DISPLAY").is_some()
        || std::env::var_os("DISPLAY").is_some()
    {
        return Err("Refused: requires explicit protocol probe over inherited socket fd 0; never launches on a real desktop".into());
    }
    let deadline = if args.len() == 3 {
        let ms: u64 = args[2].parse()?;
        if !(50..=60_000).contains(&ms) {
            return Err("Probe duration must be 50..=60000 ms".into());
        }
        let unlock = match args[1].as_str() {
            "--test-unlock-after-ms" => true,
            "--test-abandon-after-ms" => false,
            _ => return Err("Unknown probe option".into()),
        };
        Some((Duration::from_millis(ms), unlock))
    } else {
        None
    };
    let conn = Connection::connect_to_env()?;
    let mut queue = conn.new_event_queue();
    let handle = queue.handle();
    let mut state = protocol::Probe::default();
    let _registry = conn.display().get_registry(&handle, ());
    queue.roundtrip(&mut state)?;
    queue.roundtrip(&mut state)?;
    state.request_lock(&handle)?;
    // Roundtrips drive events during a timed fixture without relying on a
    // client repaint or host input. Never reads or stores passwords.
    let mut started = None;
    loop {
        queue.roundtrip(&mut state)?;
        if let Some(error) = state.error.take() {
            return Err(error.into());
        }
        if state.locked && started.is_none() {
            started = Some(Instant::now());
            println!("TEST LOCK ACKNOWLEDGED (no authentication)");
        }
        if let (Some((duration, unlock)), Some(start)) = (deadline, started)
            && start.elapsed() >= duration
        {
            if unlock {
                state.unlock_test()?;
                queue.roundtrip(&mut state)?;
                println!("TEST UNLOCK PROCESSED");
            } else {
                println!("TEST ABANDONING LOCK (must remain black)");
            }
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(16));
    }
}
