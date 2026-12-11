//! Coordinated graceful shutdown / self-restart for Centre Runtime.

use std::sync::Arc;

use tokio::sync::watch;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShutdownKind {
    #[default]
    None,
    Exit,
    Restart,
}

#[derive(Clone)]
pub struct ShutdownController {
    tx: Arc<watch::Sender<ShutdownKind>>,
    rx: watch::Receiver<ShutdownKind>,
}

impl ShutdownController {
    pub fn new() -> Self {
        let (tx, rx) = watch::channel(ShutdownKind::None);
        Self {
            tx: Arc::new(tx),
            rx,
        }
    }

    pub fn request_restart(&self) {
        let _ = self.tx.send(ShutdownKind::Restart);
    }

    pub fn request_exit(&self) {
        let _ = self.tx.send(ShutdownKind::Exit);
    }

    pub fn subscribe(&self) -> watch::Receiver<ShutdownKind> {
        self.rx.clone()
    }

    pub fn kind(&self) -> ShutdownKind {
        *self.rx.borrow()
    }
}

/// Re-launch this process with the same argv after the listener has closed.
pub fn spawn_replacement_process() -> anyhow::Result<()> {
    let exe = std::env::current_exe()?;
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let cwd = std::env::current_dir().ok();

    let mut cmd = std::process::Command::new(&exe);
    cmd.args(&args);
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x00000200;
        const DETACHED_PROCESS: u32 = 0x00000008;
        cmd.creation_flags(CREATE_NEW_PROCESS_GROUP | DETACHED_PROCESS);
    }

    let child = cmd.spawn()?;
    tracing::info!(
        pid = child.id(),
        exe = %exe.display(),
        "spawned replacement Runtime process"
    );
    Ok(())
}
