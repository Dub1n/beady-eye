//! Bounded foreground subprocesses. Only the owned child is signalled.

use anyhow::{bail, Context, Result};
use std::{
    env,
    io::{self, Read},
    os::{
        fd::OwnedFd,
        unix::{fs::PermissionsExt, net::UnixStream},
    },
    path::PathBuf,
    process::{Child, Command, ExitStatus, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};

pub(super) fn executable(name: &str) -> Result<PathBuf> {
    let path = env::var_os("PATH").context("PATH is not set")?;
    env::split_paths(&path)
        .filter(|p| p.is_absolute())
        .map(|p| p.join(name))
        .find(|p| {
            p.metadata()
                .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        })
        .with_context(|| format!("{name} is not available on absolute PATH entries"))?
        .canonicalize()
        .with_context(|| format!("resolve executable {name}"))
}

pub(super) fn isolated_env(command: &mut Command) {
    command.env_clear();
    for name in [
        "HOME",
        "XDG_CONFIG_HOME",
        "USER",
        "LOGNAME",
        "LANG",
        "LC_ALL",
        "TMPDIR",
        "SSL_CERT_FILE",
        "SSL_CERT_DIR",
    ] {
        if let Some(value) = env::var_os(name) {
            command.env(name, value);
        }
    }
    let paths = env::var_os("PATH").unwrap_or_default();
    let absolute = env::split_paths(&paths).filter(|path| path.is_absolute());
    match env::join_paths(absolute) {
        Ok(path) if !path.is_empty() => command.env("PATH", path),
        Ok(_) | Err(_) => command.env("PATH", "/usr/bin:/bin"),
    };
}

pub(super) struct Live {
    child: Child,
    stdout: UnixStream,
    stderr: UnixStream,
    reaped: bool,
}

#[derive(Debug)]
pub(super) enum End {
    Exited(ExitStatus),
    TimedOut,
    Stopped,
    OutputLimit,
}

pub(super) struct Output {
    pub end: End,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

impl Output {
    pub(super) fn checked(self) -> Result<Vec<u8>> {
        match self.end {
            End::Exited(status) if status.success() => Ok(self.stdout),
            _ => bail!(
                "tracker command did not complete successfully: {:?}",
                self.end
            ),
        }
    }
}

impl Live {
    pub(super) fn start(command: &mut Command) -> io::Result<Self> {
        let pipe = || -> io::Result<(UnixStream, Stdio)> {
            let (read, write) = UnixStream::pair()?;
            read.set_nonblocking(true)?;
            Ok((read, Stdio::from(OwnedFd::from(write))))
        };
        let (stdout, out) = pipe()?;
        let (stderr, err) = pipe()?;
        let child = command
            .stdin(Stdio::null())
            .stdout(out)
            .stderr(err)
            .spawn()?;
        Ok(Self {
            child,
            stdout,
            stderr,
            reaped: false,
        })
    }

    pub(super) fn wait(
        mut self,
        budget: Duration,
        limit: usize,
        stop: &AtomicBool,
    ) -> io::Result<Output> {
        let deadline = Instant::now() + budget;
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let end = loop {
            let interrupted = if stop.load(Ordering::Relaxed) {
                Some(End::Stopped)
            } else if Instant::now() >= deadline {
                Some(End::TimedOut)
            } else if drain(&mut self.stdout, &mut stdout, limit)?
                || drain(&mut self.stderr, &mut stderr, limit)?
            {
                Some(End::OutputLimit)
            } else {
                None
            };
            if let Some(end) = interrupted {
                self.terminate()?;
                break end;
            }
            if let Some(status) = self.child.try_wait()? {
                self.reaped = true;
                break if drain(&mut self.stdout, &mut stdout, limit)?
                    || drain(&mut self.stderr, &mut stderr, limit)?
                {
                    End::OutputLimit
                } else {
                    End::Exited(status)
                };
            }
            thread::sleep(Duration::from_millis(25));
        };
        Ok(Output {
            end,
            stdout,
            stderr,
        })
    }

    fn terminate(&mut self) -> io::Result<()> {
        if !self.reaped {
            if self.child.try_wait()?.is_none() {
                if let Err(error) = self.child.kill() {
                    if self.child.try_wait()?.is_none() {
                        return Err(error);
                    }
                }
                self.child.wait()?;
            }
            self.reaped = true;
        }
        Ok(())
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        if let Err(error) = self.terminate() {
            eprintln!("BDI_MILESTONE: could not confirm owned child stopped: {error}");
        }
    }
}

fn drain(stream: &mut UnixStream, out: &mut Vec<u8>, limit: usize) -> io::Result<bool> {
    let mut buffer = [0_u8; 8192];
    loop {
        match stream.read(&mut buffer) {
            Ok(0) => return Ok(false),
            Ok(n) => {
                let take = n.min(limit - out.len());
                out.extend_from_slice(&buffer[..take]);
                if n > take {
                    return Ok(true);
                }
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Ok(false),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oversize_child_output_is_truncated_and_not_reported_as_a_normal_exit() {
        let mut cmd = Command::new("/bin/sh");
        cmd.args(["-c", "printf 0123456789"]);
        let output = Live::start(&mut cmd)
            .unwrap()
            .wait(Duration::from_secs(3), 6, &AtomicBool::new(false))
            .unwrap();
        assert!(matches!(output.end, End::OutputLimit));
        assert_eq!(output.stdout, b"012345");
    }

    #[test]
    fn an_owned_child_is_stopped_without_waiting_for_its_natural_exit() {
        let mut cmd = Command::new("/bin/sh");
        cmd.args(["-c", "while :; do :; done"]);
        let output = Live::start(&mut cmd)
            .unwrap()
            .wait(Duration::from_secs(3), 6, &AtomicBool::new(true))
            .unwrap();
        assert!(matches!(output.end, End::Stopped));
    }
}
