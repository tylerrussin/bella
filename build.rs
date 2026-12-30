use std::{
    fs, io,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

fn source_files(directory: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            source_files(&entry.path(), files)?;
        } else {
            files.push(entry.path());
        }
    }
    Ok(())
}

fn successful(output: std::process::Output) -> io::Result<String> {
    if !output.status.success() {
        return Err(io::Error::other(String::from_utf8_lossy(&output.stderr)));
    }
    String::from_utf8(output.stdout).map_err(io::Error::other)
}

fn fingerprint() -> io::Result<String> {
    let mut files = ["Cargo.toml", "Cargo.lock", "build.rs"]
        .map(PathBuf::from)
        .to_vec();
    source_files(Path::new("src"), &mut files)?;
    files.sort_by(|left, right| left.as_os_str().cmp(right.as_os_str()));

    // Aggregate GNU sha256sum's sorted per-file manifest. Relative paths
    // distinguish filenames without embedding the absolute checkout location.
    let manifest = successful(Command::new("sha256sum").arg("--").args(files).output()?)?;
    let mut hash = Command::new("sha256sum")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    hash.stdin.take().unwrap().write_all(manifest.as_bytes())?;
    let output = successful(hash.wait_with_output()?)?;
    output
        .split_whitespace()
        .next()
        .filter(|digest| digest.len() == 64 && digest.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(str::to_owned)
        .ok_or_else(|| io::Error::other("sha256sum returned no valid digest"))
}

fn inject(name: &str, value: io::Result<String>) {
    match value {
        Ok(value) => println!("cargo:rustc-env={name}={}", value.trim().escape_debug()),
        Err(error) => {
            println!(
                "cargo:warning={name} unavailable: {}",
                error.to_string().escape_debug()
            );
            println!("cargo:rustc-env={name}=unavailable");
        }
    }
}

fn main() {
    for path in ["src", "Cargo.toml", "Cargo.lock", "build.rs"] {
        println!("cargo:rerun-if-changed={path}");
    }
    for variable in [
        "CARGO",
        "RUSTC",
        "RUSTC_WRAPPER",
        "RUSTC_WORKSPACE_WRAPPER",
        "RUSTFLAGS",
        "CARGO_ENCODED_RUSTFLAGS",
    ] {
        println!("cargo:rerun-if-env-changed={variable}");
    }
    inject("BELLA_BUILD_INPUTS_SHA256", fingerprint());
    inject(
        "BELLA_BUILD_RUSTC",
        std::env::var_os("RUSTC")
            .ok_or_else(|| io::Error::other("Cargo did not supply RUSTC"))
            .and_then(|rustc| successful(Command::new(rustc).arg("-vV").output()?)),
    );
    inject(
        "BELLA_BUILD_CARGO",
        std::env::var_os("CARGO")
            .ok_or_else(|| io::Error::other("Cargo did not supply CARGO"))
            .and_then(|cargo| successful(Command::new(cargo).arg("-V").output()?)),
    );
    for variable in [
        "PROFILE",
        "OPT_LEVEL",
        "DEBUG",
        "TARGET",
        "CARGO_ENCODED_RUSTFLAGS",
    ] {
        let value = std::env::var(variable).map_err(io::Error::other);
        inject(&format!("BELLA_BUILD_{variable}"), value);
    }
}
