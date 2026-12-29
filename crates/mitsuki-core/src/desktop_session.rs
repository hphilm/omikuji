use crate::shell_args;
use anyhow::{Context, Result, bail};
use std::process::Command;

const SWITCH_COMMANDS: [&str; 3] = [
    "steamos-session-select desktop",
    "/usr/lib/os-session-select desktop",
    "steamosctl switch-to-desktop",
];

pub fn detect_switch_command() -> Option<&'static str> {
    SWITCH_COMMANDS.into_iter().find(|command| {
        command
            .split_whitespace()
            .next()
            .is_some_and(|program| which::which(program).is_ok())
    })
}

pub fn run_switch_command(command: &str) -> Result<()> {
    let args = shell_args::split(command);
    let (program, args) = args.split_first().context("empty command")?;
    tracing::info!("switching to desktop: {command}");
    let output = Command::new(program)
        .args(args)
        .output()
        .with_context(|| format!("couldn't run {program}"))?;
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    match stderr.trim() {
        "" => bail!("{program}: {}", output.status),
        reason => bail!("{program}: {reason}"),
    }
}
