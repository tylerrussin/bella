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
    let child = probe_command()
        .arg(PROBE_FLAG)
        .spawn()
        .map_err(|error| format!("could not launch the Wayland relative motion probe: {error}"))?;
    wait_for_probe(child, PROBE_TIMEOUT)
}

fn probe_command() -> Command {
    // Resolve the kernel link at exec so recapture uses the running image after an update.
    let mut command = Command::new("/proc/self/exe");
    command
        .env_remove("WAYLAND_SOCKET")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command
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
    use std::fs;
    use std::io::Read;
    use std::os::fd::OwnedFd;
    use std::os::unix::net::UnixStream;
    use std::os::unix::process::ExitStatusExt;
    use std::path::PathBuf;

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
    const UNLINK_CHILD_ENV: &str = "BELLA_CE015_TEST_UNLINK_CHILD";
    const CONFIRM_REEXEC_ENV: &str = "BELLA_CE015_TEST_CONFIRM_REEXEC";
    const FIXTURE_ARGS: [&str; 2] = [
        "--exact",
        "relative_motion::tests::ce015_wayland_probe_child_fixture",
    ];

    #[test]
    fn ce015_wayland_probe_reuses_unlinked_running_image() {
        let running = std::env::current_exe().unwrap();
        // Use a second name for the test executable on the same filesystem.
        let alias = running.with_file_name(format!("bella-ce015-probe-{}", std::process::id()));
        fs::hard_link(&running, &alias).unwrap();
        let child = Command::new(&alias)
            .args(FIXTURE_ARGS)
            .env(UNLINK_CHILD_ENV, &alias)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        let result = child
            .map_err(|error| error.to_string())
            .and_then(|child| wait_for_probe(child, Duration::from_secs(5)));
        let cleanup = fs::remove_file(&alias);
        result.unwrap();
        assert_eq!(cleanup.unwrap_err().kind(), io::ErrorKind::NotFound);
    }

    #[test]
    fn ce015_wayland_probe_timeout_terminates_blocked_child() {
        let (mut parent, child_input) = UnixStream::pair().unwrap();
        let child_input = OwnedFd::from(child_input);
        let child = probe_command()
            .args(FIXTURE_ARGS)
            .env(BLOCK_CHILD_ENV, "1")
            .stdin(child_input)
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
        if let Some(alias) = std::env::var_os(UNLINK_CHILD_ENV) {
            let alias = PathBuf::from(alias);
            assert_eq!(std::env::current_exe().unwrap(), alias);
            fs::remove_file(alias).unwrap();
            let child = probe_command()
                .args(FIXTURE_ARGS)
                .env_remove(UNLINK_CHILD_ENV)
                .env(CONFIRM_REEXEC_ENV, "1")
                .spawn()
                .unwrap();
            wait_for_probe(child, Duration::from_secs(3)).unwrap();
            ProbeExit::Supported.exit();
        }
        if std::env::var_os(CONFIRM_REEXEC_ENV).is_some() {
            ProbeExit::Supported.exit();
        }
        if std::env::var_os(BLOCK_CHILD_ENV).is_some() {
            io::copy(&mut io::stdin(), &mut io::sink()).unwrap();
        }
    }
}
