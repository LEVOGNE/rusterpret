#![forbid(unsafe_code)]

use std::os::fd::OwnedFd;
use std::os::unix::process::CommandExt;
use std::process::{Command, ExitCode, Stdio};

use nix::mount::{MsFlags, mount};
use nix::sys::reboot::{RebootMode, reboot};
use vsock::{VMADDR_CID_ANY, VsockListener};

struct Guest;

impl Guest {
    const PORT: u32 = 1024;
    const PROGRAM: &'static str = "/usr/bin/rusterpret";
    const FOLDER: &'static str = "/work";
    const CACHE: &'static str = "/cache";
    const SCRATCH: &'static str = "/tmp";
    const VISITOR: u32 = 1000;
    const ROOM: &'static str = "size=64m,mode=0755,uid=1000,gid=1000";
    const SPARE: &'static str = "size=64m,mode=1777";

    fn mounted() -> Result<(), String> {
        let quiet = MsFlags::MS_NOSUID | MsFlags::MS_NODEV;
        let places = [
            ("proc", "/proc", quiet | MsFlags::MS_NOEXEC, None),
            ("tmpfs", Self::FOLDER, quiet, Some(Self::ROOM)),
            ("tmpfs", Self::SCRATCH, quiet, Some(Self::SPARE)),
        ];
        for (kind, place, flags, data) in places {
            mount(Some(kind), place, Some(kind), flags, data)
                .map_err(|error| format!("{place} cannot be mounted: {error}"))?;
        }
        Ok(())
    }

    fn served() -> Result<(), String> {
        let listener = VsockListener::bind_with_cid_port(VMADDR_CID_ANY, Self::PORT)
            .map_err(|error| format!("the port {} cannot be opened: {error}", Self::PORT))?;
        let (stream, _) = listener
            .accept()
            .map_err(|error| format!("no connection arrived: {error}"))?;
        let input = OwnedFd::from(stream);
        let output = input
            .try_clone()
            .map_err(|error| format!("the connection cannot be shared: {error}"))?;
        let status = Command::new(Self::PROGRAM)
            .args(["mcp", Self::FOLDER])
            .env_clear()
            .env("RUSTERPRET_CACHE", Self::CACHE)
            .env("RUSTERPRET_SESSION", "1")
            .env("HOME", Self::FOLDER)
            .env("TMPDIR", Self::SCRATCH)
            .current_dir(Self::FOLDER)
            .uid(Self::VISITOR)
            .gid(Self::VISITOR)
            .stdin(Stdio::from(input))
            .stdout(Stdio::from(output))
            .stderr(Stdio::null())
            .status()
            .map_err(|error| format!("{} cannot be started: {error}", Self::PROGRAM))?;
        match status.success() {
            true => Ok(()),
            false => Err(format!("the session ended with {status}")),
        }
    }

    fn run() -> ExitCode {
        if let Err(reason) = Self::mounted().and_then(|()| Self::served()) {
            eprintln!("rusterpret-guest: {reason}");
        }
        let Err(error) = reboot(RebootMode::RB_AUTOBOOT);
        eprintln!("rusterpret-guest: the machine cannot be ended: {error}");
        ExitCode::FAILURE
    }
}

fn main() -> ExitCode {
    Guest::run()
}
