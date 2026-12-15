use anyhow::{bail, Result};

pub fn run_as_service() -> Result<()> {
    bail!(
        "Windows service mode is only available on Windows. \
         On this platform run: centre-runtime run"
    )
}

pub fn install_service() -> Result<()> {
    println!(
        "install: Windows-only. On macOS/Linux keep Runtime as a foreground \
         or launchd/systemd unit that is independent of Centre Manager."
    );
    println!("See centre/docs/phase-10-runtime.md for service packaging notes.");
    Ok(())
}

pub fn uninstall_service() -> Result<()> {
    println!("uninstall: Windows-only (no service registered on this platform).");
    Ok(())
}

pub fn start_service() -> Result<()> {
    println!("start: Windows-only. On this platform use `centre-runtime run`.");
    Ok(())
}

pub fn service_status() -> Result<()> {
    println!("status: not a Windows service host; use `centre-runtime run` and GET /v1/ready");
    Ok(())
}
