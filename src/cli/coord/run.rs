//! Own the lifecycle of a bounded, foreground inspection.

use super::{
    graph::Disposition,
    parse,
    plan::{Preview, Source},
    read_file,
    settings::Guard,
    MAX_INPUT,
};
use anyhow::{ensure, Context, Result};
use std::{
    fs::DirBuilder,
    os::unix::fs::DirBuilderExt,
    path::{Path, PathBuf},
    process::ExitCode,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};

mod journal;
mod worker;

pub(super) use journal::read_status;
use journal::{Attempt, Phase, State, Status};

struct Run {
    dir: PathBuf,
    preview: Preview,
    shape: String,
    worker: worker::Runtime,
    stop: Arc<AtomicBool>,
    status: Status,
}

pub(super) fn activate(plan: &Path, dir: &Path) -> Result<ExitCode> {
    let expected: Preview = parse(&read_file(plan, MAX_INPUT)?, "parse coordinator preview")?;
    ensure!(
        expected.fingerprint()? == expected.digest,
        "preview digest does not match its contents"
    );
    let root = expected.tree_root()?.clone();
    ensure!(
        matches!(expected.source, Source::LocalEmbedded { .. }),
        "only a project-local embedded preview can activate"
    );
    ensure!(
        expected.settings.guard == Guard::Unguarded,
        "strict guards are not available: activation refused"
    );
    let model = expected
        .settings
        .model
        .as_ref()
        .context("set an exact provider/model when planning")?;
    let worker = worker::Runtime::load(model)?;
    let stop = Arc::new(AtomicBool::new(false));
    let _signals = Signals::register(&stop)?;
    let (live, shape) = Preview::observe(expected.input.clone(), &stop)?;
    ensure!(
        live.digest == expected.digest,
        "preview is stale: tracker, graph, readiness or settings changed"
    );
    let _reservation = reserve_project_path(&live.input.project)?;
    let parent = dir
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let dir = parent
        .canonicalize()?
        .join(dir.file_name().context("name a fresh run directory")?);
    ensure!(
        !dir.starts_with(&live.input.project),
        "run directory must be outside the project"
    );
    DirBuilder::new()
        .mode(0o700)
        .create(&dir)
        .context("reserve a fresh private run directory")?;
    let status = Status {
        schema: 1,
        plan_digest: expected.digest,
        project: live.input.project.clone(),
        root: root.into(),
        phase: Phase::Active,
        reason: None,
        attempts: Vec::new(),
        nodes: Vec::new(),
    };
    let mut run = Run {
        dir,
        stop,
        preview: live,
        shape,
        worker,
        status,
    };
    run.status.nodes = std::mem::take(&mut run.preview.nodes);
    run.status.persist(&run.dir)?;
    let phase = match run.schedule() {
        Ok(phase) => phase,
        Err(error) if run.stop.load(Ordering::Relaxed) => {
            run.status.reason = Some(format!("{error:#}"));
            Phase::Stopped
        }
        Err(error) => {
            run.status.reason = Some(format!("{error:#}"));
            Phase::Failed
        }
    };
    let exit = match &phase {
        Phase::Quiescent | Phase::AttemptLimit
            if run
                .status
                .attempts
                .iter()
                .all(|attempt| matches!(attempt.state, State::Exited)) =>
        {
            ExitCode::SUCCESS
        }
        Phase::Stopped => ExitCode::from(130),
        Phase::Active | Phase::Quiescent | Phase::AttemptLimit | Phase::Stale | Phase::Failed => {
            ExitCode::FAILURE
        }
    };
    run.status.phase = phase;
    run.status.persist(&run.dir)?;
    super::document(&run.status)?;
    Ok(exit)
}

impl Run {
    fn schedule(&mut self) -> Result<Phase> {
        let mut idle = None;
        loop {
            if self.stop.load(Ordering::Relaxed) {
                return Ok(Phase::Stopped);
            }
            if self.status.attempts.len() >= usize::from(self.preview.settings.max_attempts) {
                // Sample at least once after the last outcome; don't imply
                // that the plan's old tracker view describes acceptance now.
                return Ok(if self.refresh()? {
                    Phase::AttemptLimit
                } else {
                    Phase::Stale
                });
            }
            if !self.refresh()? {
                return Ok(Phase::Stale);
            }
            let next = self
                .status
                .nodes
                .iter()
                .filter(|node| {
                    matches!(node.disposition, Disposition::Ready)
                        && self.preview.settings.permits(&node.id)
                        && !self
                            .status
                            .attempts
                            .iter()
                            .any(|attempt| attempt.bead == node.id)
                })
                .min_by_key(|node| (node.priority, &node.id))
                .map(|node| node.id.clone());
            if let Some(bead) = next {
                if self.stop.load(Ordering::Relaxed) {
                    return Ok(Phase::Stopped);
                }
                self.start(bead)?;
                if self.stop.load(Ordering::Relaxed) {
                    return Ok(Phase::Stopped);
                }
                if self.preview.settings.orchestrates()
                    && !matches!(self.latest()?.state, State::Exited)
                {
                    self.status.reason =
                        Some("worker did not complete successfully; no more admissions".into());
                    return Ok(Phase::Failed);
                }
                idle = None;
            } else {
                let deadline = *idle.get_or_insert_with(|| {
                    Instant::now() + Duration::from_secs(self.preview.settings.idle_seconds.into())
                });
                if Instant::now() >= deadline {
                    return Ok(Phase::Quiescent);
                }
                self.status.persist(&self.dir)?;
                thread::sleep(
                    Duration::from_millis(250)
                        .min(deadline.saturating_duration_since(Instant::now())),
                );
            }
        }
    }

    fn refresh(&mut self) -> Result<bool> {
        let (fresh, shape) = Preview::observe(self.preview.input.clone(), &self.stop)?;
        if self.preview.source != fresh.source
            || self.preview.settings != fresh.settings
            || self.shape != shape
        {
            self.status.reason = Some(
                "project tracker, graph structure or effective settings changed; replan".into(),
            );
            return Ok(false);
        }
        self.status.nodes = fresh.nodes;
        Ok(true)
    }

    fn start(&mut self, bead: String) -> Result<()> {
        self.status.attempts.push(Attempt {
            bead: bead.clone(),
            state: State::Reserved,
            exit_code: None,
            native_terminal: false,
        });
        self.status.persist(&self.dir)?;
        let ordinal = self.status.attempts.len();
        let output = worker::Streams::open(&self.dir, ordinal)?;
        if self.stop.load(Ordering::Relaxed) {
            self.latest()?.state = State::Stopped;
            return self.status.persist(&self.dir);
        }
        let child = match self.worker.start(&self.preview, &bead) {
            Ok(child) => child,
            Err(error) => {
                self.latest()?.state = State::Failed;
                return Err(error);
            }
        };
        self.latest()?.state = State::Running;
        self.status.persist(&self.dir)?;
        eprintln!("BDI_MILESTONE: started inspection {ordinal} (headless, no worker tools)");
        let outcome = child.wait(
            Duration::from_secs(self.preview.settings.worker_seconds.into()),
            512 * 1024,
            &self.stop,
        )?;
        let attempt = self.latest()?;
        attempt.record(&outcome);
        output.write(outcome)?;
        self.status.persist(&self.dir)?;
        eprintln!("BDI_MILESTONE: recorded inspection {ordinal} outcome; not acceptance");
        Ok(())
    }

    fn latest(&mut self) -> Result<&mut Attempt> {
        self.status
            .attempts
            .last_mut()
            .context("missing reserved attempt")
    }
}

struct Signals(Vec<signal_hook::SigId>);

impl Signals {
    fn register(stop: &Arc<AtomicBool>) -> Result<Self> {
        let mut signals = Self(Vec::new());
        for signal in [signal_hook::consts::SIGINT, signal_hook::consts::SIGTERM] {
            signals
                .0
                .push(signal_hook::flag::register(signal, stop.clone())?);
        }
        Ok(signals)
    }
}

impl Drop for Signals {
    fn drop(&mut self) {
        for key in self.0.drain(..) {
            signal_hook::low_level::unregister(key);
        }
    }
}

#[cfg(target_os = "linux")]
pub(super) fn reserve_project_path(project: &Path) -> Result<std::os::unix::net::UnixListener> {
    use std::os::{
        linux::net::SocketAddrExt,
        unix::net::{SocketAddr, UnixListener},
    };
    let name = format!("bdi-coord.v1.{}", super::digest(&project)?);
    UnixListener::bind_addr(&SocketAddr::from_abstract_name(name.as_bytes())?)
        .context("reserve the project; another coordinator may already be active")
}

#[cfg(not(target_os = "linux"))]
pub(super) fn reserve_project_path(_project: &Path) -> Result<()> {
    anyhow::bail!("foreground activation currently requires Linux project reservations")
}
