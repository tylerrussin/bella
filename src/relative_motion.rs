use std::io;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use wayland_client::{ConnectError, Display, GlobalManager};

const PROBE_FLAG: &str = "--bella-internal-wayland-relative-pointer-probe";
const PROBE_TIMEOUT: Duration = Duration::from_millis(500);
const REAP_TIMEOUT: Duration = Duration::from_millis(100);
const POLL_INTERVAL: Duration = Duration::from_millis(5);

#[repr(i32)]
enum ProbeExit {
    Supported = 40,
    Unsupported = 41,
    Connect = 42,
    Roundtrip = 43,
    InheritedSocket = 44,
    MissingRuntime = 45,
    MissingLibrary = 46,
}

impl ProbeExit {
    fn from_status(status: ExitStatus) -> Result<(), String> {
        // Use dedicated statuses so an unrelated successful exit cannot authorize capture.
        match status.code() {
            Some(code) if code == Self::Supported as i32 => Ok(()),
            Some(code) if code == Self::Unsupported as i32 => Err(
                "Wayland compositor lacks relative motion (zwp_relative_pointer_manager_v1)".into(),
            ),
            Some(code) if code == Self::Connect as i32 => {
                Err("relative motion probe could not connect to the Wayland compositor".into())
            }
            Some(code) if code == Self::Roundtrip as i32 => {
                Err("Wayland relative motion probe could not read the compositor registry".into())
            }
            Some(code) if code == Self::InheritedSocket as i32 => {
                Err("cannot verify relative motion on an inherited Wayland socket".into())
            }
            Some(code) if code == Self::MissingRuntime as i32 => {
                Err("relative motion probe requires XDG_RUNTIME_DIR to connect to Wayland".into())
            }
            Some(code) if code == Self::MissingLibrary as i32 => {
                Err("relative motion probe could not load the Wayland client library".into())
            }
            _ => Err(format!(
                "Wayland relative motion probe exited unexpectedly ({status})"
            )),
        }
    }

    fn exit(self) -> ! {
        std::process::exit(self as i32);
    }
}

pub(crate) fn run_probe_mode() {
    let mut args = std::env::args_os().skip(1);
    if args.next().is_none_or(|arg| arg != PROBE_FLAG) || args.next().is_some() {
        return;
    }
    if std::env::var_os("WAYLAND_SOCKET").is_some() {
        ProbeExit::InheritedSocket.exit();
    }

    let display = Display::connect_to_env().unwrap_or_else(|error| {
        match error {
            ConnectError::XdgRuntimeDirNotSet => ProbeExit::MissingRuntime,
            ConnectError::NoWaylandLib => ProbeExit::MissingLibrary,
            _ => ProbeExit::Connect,
        }
        .exit()
    });
    let mut queue = display.create_event_queue();
    let attached = (*display).clone().attach(queue.token());
    let globals = GlobalManager::new(&attached);
    if queue.sync_roundtrip(&mut (), |_, _, _| {}).is_err() {
        ProbeExit::Roundtrip.exit();
    }
    let outcome = if has_relative_pointer(&globals.list()) {
        ProbeExit::Supported
    } else {
        ProbeExit::Unsupported
    };
    // The locked bindings leave the registry attached when the queue drops.
    // End this dedicated process with both live so the OS reclaims the connection and memory.
    outcome.exit();
}

pub(crate) fn has_relative_pointer(globals: &[(u32, String, u32)]) -> bool {
    globals
        .iter()
        .any(|(_, name, version)| name == "zwp_relative_pointer_manager_v1" && *version >= 1)
}

pub(crate) fn check_wayland_motion() -> Result<(), String> {
    let executable = std::env::current_exe()
        .map_err(|error| format!("could not locate the Wayland relative motion probe: {error}"))?;
    let child = Command::new(executable)
        .arg(PROBE_FLAG)
        .env_remove("WAYLAND_SOCKET")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("could not launch the Wayland relative motion probe: {error}"))?;
    wait_for_probe(child, PROBE_TIMEOUT)
}

fn poll_exit(child: &mut Child, timeout: Duration) -> io::Result<Option<ExitStatus>> {
    let deadline = Instant::now() + timeout;
    loop {
        let status = child.try_wait()?;
        let remaining = deadline.saturating_duration_since(Instant::now());
        if status.is_some() || remaining.is_zero() {
            return Ok(status);
        }
        thread::sleep(remaining.min(POLL_INTERVAL));
    }
}

fn wait_for_probe(mut child: Child, timeout: Duration) -> Result<(), String> {
    let mut cause = match poll_exit(&mut child, timeout) {
        Ok(Some(status)) => return ProbeExit::from_status(status),
        Ok(None) => format!(
            "Wayland relative motion probe timed out after {} ms",
            timeout.as_millis()
        ),
        Err(error) => format!("could not wait for the Wayland relative motion probe: {error}"),
    };

    let kill_error = child.kill().err();
    if !matches!(poll_exit(&mut child, REAP_TIMEOUT), Ok(Some(_))) {
        if let Some(error) = kill_error {
            cause.push_str(&format!("; could not stop probe: {error}"));
        }
        // Keep even an unresponsive process out of the event thread's wait path.
        if let Err(error) = thread::Builder::new().spawn(move || {
            let _ = child.wait();
        }) {
            cause.push_str(&format!("; could not start probe reaper: {error}"));
        }
    }
    Err(cause)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::os::fd::OwnedFd;
    use std::os::unix::net::UnixStream;
    use std::os::unix::process::ExitStatusExt;

    #[test]
    fn ce015_wayland_probe_accepts_only_explicit_support() {
        let exited = |code| ExitStatus::from_raw(code << 8);
        assert!(ProbeExit::from_status(exited(ProbeExit::Supported as i32)).is_ok());
        for (outcome, message) in [
            (ProbeExit::Unsupported, "lacks relative motion"),
            (ProbeExit::Connect, "could not connect"),
            (ProbeExit::Roundtrip, "could not read"),
            (ProbeExit::InheritedSocket, "inherited Wayland socket"),
            (ProbeExit::MissingRuntime, "XDG_RUNTIME_DIR"),
            (ProbeExit::MissingLibrary, "client library"),
        ] {
            assert!(
                ProbeExit::from_status(exited(outcome as i32))
                    .unwrap_err()
                    .contains(message)
            );
        }
        for status in [exited(0), exited(101), ExitStatus::from_raw(9)] {
            assert!(
                ProbeExit::from_status(status)
                    .unwrap_err()
                    .contains("unexpectedly")
            );
        }
    }

    const BLOCK_CHILD_ENV: &str = "BELLA_CE015_TEST_BLOCK_CHILD";

    #[test]
    fn ce015_wayland_probe_timeout_terminates_blocked_child() {
        let (mut parent, child_input) = UnixStream::pair().unwrap();
        let child_input = OwnedFd::from(child_input);
        let child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "relative_motion::tests::ce015_wayland_probe_child_fixture",
            ])
            .env(BLOCK_CHILD_ENV, "1")
            .stdin(child_input)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        assert!(
            wait_for_probe(child, Duration::ZERO)
                .unwrap_err()
                .contains("timed out")
        );
        let (done, closed) = std::sync::mpsc::channel();
        thread::spawn(move || {
            let _ = done.send(parent.read(&mut [0]));
        });
        assert_eq!(
            closed
                .recv_timeout(Duration::from_secs(5))
                .unwrap()
                .unwrap(),
            0
        );
    }

    #[test]
    fn ce015_wayland_probe_child_fixture() {
        if std::env::var_os(BLOCK_CHILD_ENV).is_some() {
            io::copy(&mut io::stdin(), &mut io::sink()).unwrap();
        }
    }
}
