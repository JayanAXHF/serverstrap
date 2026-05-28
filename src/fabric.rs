use std::{
    path::{Path, PathBuf},
    sync::OnceLock,
};

use anyhow::{Context as _, Result};
use const_format::concatcp;
use derive_more::Display;
use inquire::Select;
use reqwest::{blocking::Client, header::CONTENT_DISPOSITION};
use serde::{Deserialize, Serialize};
use tracing::instrument;

const BASE_URL: &str = "https://meta.fabricmc.net/v2/versions/";
static CLIENT: OnceLock<Client> = OnceLock::new();

#[instrument(fields(parent = %parent.display()))]
pub fn initialize_server_jar(parent: &Path) -> Result<PathBuf> {
    let (version, loader, installer) = inquire_fabric_details()?;
    let url = build_jar_url(version, loader, installer);
    download_server_jar(parent, &url)
}

#[derive(Serialize, Deserialize, Display)]
#[display("{version}")]
struct GameVersion {
    version: String,
    stable: bool,
}

#[derive(Serialize, Deserialize, Display)]
#[display("{version}")]
struct Loader {
    separator: String,
    build: usize,
    maven: String,
    version: String,
    stable: bool,
}

#[derive(Serialize, Deserialize, Display)]
#[display("{version}")]
struct Installer {
    url: String,
    maven: String,
    version: String,
    stable: bool,
}

#[instrument]
fn get_installer_data() -> Result<Vec<Installer>> {
    let url = concatcp!(BASE_URL, "installer");
    let req = client()
        .get(url)
        .send()
        .with_context(|| format!("HTTP GET failed for '{url}'"))?
        .text()
        .context("failed to read HTTP response body")?;

    let data: Vec<Installer> = serde_json::from_str(&req)?;
    Ok(data)
}

#[instrument]
fn get_loader_data() -> Result<Vec<Loader>> {
    let url = concatcp!(BASE_URL, "loader");
    let req = client()
        .get(url)
        .send()
        .with_context(|| format!("HTTP GET failed for '{url}'"))?
        .text()
        .context("failed to read HTTP response body")?;

    let data: Vec<Loader> = serde_json::from_str(&req)?;
    Ok(data)
}

#[instrument]
fn get_version_data() -> Result<Vec<GameVersion>> {
    let url = concatcp!(BASE_URL, "game");
    let req = client()
        .get(url)
        .send()
        .with_context(|| format!("HTTP GET failed for '{url}'"))?
        .text()
        .context("failed to read HTTP response body")?;

    let data: Vec<GameVersion> = serde_json::from_str(&req)?;
    Ok(data)
}

#[instrument(
    skip(version, loader, installer),
    fields(
        game_version = %version.version,
        loader_version = %loader.version,
        installer_version = %installer.version,
    )
)]
fn build_jar_url(version: GameVersion, loader: Loader, installer: Installer) -> String {
    let version = version.version;
    let loader = loader.version;
    let installer = installer.version;

    format!(
        "{BASE_URL}loader/{}/{}/{}/server/jar",
        version, loader, installer
    )
}

fn inquire_fabric_details() -> Result<(GameVersion, Loader, Installer)> {
    let loaders = get_loader_data()?;
    let game_versions = get_version_data()?;
    let installers = get_installer_data()?;

    let loader = Select::new("Choose Fabric Loader Version", loaders).prompt()?;
    let version = Select::new("Choose Game Version", game_versions).prompt()?;
    let installer = Select::new("Choose Fabric Installer Version", installers).prompt()?;

    Ok((version, loader, installer))
}

fn filename_from_cd(cd: &str) -> Option<String> {
    // very basic parser
    for part in cd.split(';') {
        let part = part.trim();
        if let Some(name) = part.strip_prefix("filename=") {
            return Some(name.trim_matches('"').to_string());
        }
    }
    None
}

#[instrument(fields(parent = %parent.display(), url = %url))]
fn download_server_jar(parent: &Path, url: &str) -> Result<PathBuf> {
    let res = client()
        .get(url)
        .send()
        .with_context(|| format!("failed to download jar from '{url}'"))?;
    let filename = res
        .headers()
        .get(CONTENT_DISPOSITION)
        .and_then(|v| v.to_str().ok())
        .and_then(filename_from_cd)
        .unwrap_or_else(|| "server.jar".to_string());
    let bytes = res
        .bytes()
        .context("failed to read jar bytes from HTTP response")?;
    let jarpath = parent.join(filename);
    std::fs::write(&jarpath, &bytes)
        .with_context(|| format!("failed to write jar to '{}'", jarpath.display()))?;
    Ok(jarpath)
}

fn client<'a>() -> &'a Client {
    CLIENT.get_or_init(Client::new)
}
