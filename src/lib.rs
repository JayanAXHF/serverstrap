use std::{
    fs::{self, OpenOptions},
    process::{Command, Stdio},
};

use anyhow::{Context as _, Result};
use clap::Parser;
use inquire::Text;
use tracing::{info, instrument, level_filters::LevelFilter};
use tracing_subscriber::{
    EnvFilter, Layer,
    fmt::{self},
    layer::SubscriberExt,
    util::SubscriberInitExt,
};

use crate::server_properties::find_replace_kv_pair;

mod cli;
mod fabric;
mod script;
mod server_properties;

pub fn entrypoint() -> Result<()> {
    human_panic::setup_panic!();
    tracing_subscriber::registry()
        .with(
            fmt::layer()
                .with_ansi(true)
                .with_target(true)
                .with_line_number(true)
                .with_filter(EnvFilter::from_default_env().add_directive(LevelFilter::INFO.into())),
        )
        .try_init()?;

    run().inspect_err(|e| {
        tracing::error!(error = ?e, "serverstrap failed");
    })
}

#[instrument]
fn run() -> Result<()> {
    let cli = cli::Cli::parse();

    let server_path = prompt_if_none(cli.server_path, "Enter server path (default .)", Some("."))?;
    fs::create_dir_all(&server_path).with_context(|| {
        format!(
            "failed to create server directory '{}'",
            server_path.display()
        )
    })?;
    let server_path = fs::canonicalize(&server_path).with_context(|| {
        format!(
            "failed to canonicalize server directory '{}'",
            server_path.display()
        )
    })?;

    let jar_file = fabric::initialize_server_jar(&server_path)?;
    let mut cmd = Command::new("java");
    let mut cmd = cmd.current_dir(&server_path).arg("-jar").arg(&jar_file);
    if !cli.verbose {
        cmd = cmd.stdout(Stdio::null());
        cmd = cmd.stderr(Stdio::null());
        info!("Downloading minecraft server. This may take a few minutes.")
    }
    cmd.spawn()
        .context("failed to spawn java process")?
        .wait()
        .context("java process wait failed")?;
    let eula_path = &server_path.join("eula.txt");
    let mut eula_file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(eula_path)
        .with_context(|| {
            format!(
                "failed to open eula.txt at '{}' - did the server jar run successfully?",
                eula_path.display()
            )
        })?;

    info!("Note that you hereby agree to Minecraft's EULA");
    find_replace_kv_pair("eula", "true", &mut eula_file)
        .context("failed to set eula=true in eula.txt")?;

    let properties_path = server_path.join("server.properties");
    server_properties::bootstrap_server_properties(&properties_path).with_context(|| {
        format!(
            "failed to bootstrap server.properties at '{}'",
            properties_path.display()
        )
    })?;

    let java_cmd = prompt_if_none(
        cli.java_cmd,
        "Enter java cmd (defaults to `java`)",
        Some("java"),
    )?;
    script::build_start_script(&server_path, &java_cmd, &jar_file)
        .with_context(|| format!("failed to write start.sh in '{}'", server_path.display()))?;
    info!(
        "NOTE: you need to run the `start.sh` script with root, because some of the the java args need root to function properly."
    );
    Ok(())
}

fn prompt_if_none<T: From<String>>(
    v: Option<T>,
    message: &str,
    default: Option<&str>,
) -> Result<T> {
    match v {
        Some(x) => Ok(x),
        None => {
            let mut prompt = Text::new(message);
            if let Some(default) = default {
                prompt = prompt.with_default(default);
            }
            let prompt = prompt.prompt()?;
            Ok(T::from(prompt))
        }
    }
}
