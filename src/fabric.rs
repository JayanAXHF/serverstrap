use std::{
    path::{Path, PathBuf},
    sync::OnceLock,
};

use anyhow::Result;
use const_format::concatcp;
use derive_more::Display;
use inquire::Select;
use reqwest::{blocking::Client, header::CONTENT_DISPOSITION};
use serde::{Deserialize, Serialize};
use url::Url;

const BASE_URL: &str = "https://meta.fabricmc.net/v2/versions/";
static CLIENT: OnceLock<Client> = OnceLock::new();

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

fn get_installer_data() -> Result<Vec<Installer>> {
    let url = concatcp!(BASE_URL, "installer");
    let req = client().get(url).send()?.text()?;

    let data: Vec<Installer> = serde_json::from_str(&req)?;
    Ok(data)
}

fn get_loader_data() -> Result<Vec<Loader>> {
    let url = concatcp!(BASE_URL, "loader");
    let req = client().get(url).send()?.text()?;

    let data: Vec<Loader> = serde_json::from_str(&req)?;
    Ok(data)
}

fn get_version_data() -> Result<Vec<GameVersion>> {
    let url = concatcp!(BASE_URL, "game");
    let req = client().get(url).send()?.text()?;

    let data: Vec<GameVersion> = serde_json::from_str(&req)?;
    Ok(data)
}

fn build_jar_url(
    GameVersion { version, stable: _ }: GameVersion,
    Loader {
        separator: _,
        build: _,
        maven: _,
        version: loader,
        stable: _,
    }: Loader,
    Installer {
        url: _,
        maven: _,
        version: installer,
        stable: _,
    }: Installer,
) -> String {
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

    return Ok((version, loader, installer));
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

fn filename_from_url(url: &str) -> Option<String> {
    let parsed = Url::parse(url).ok()?;
    parsed
        .path_segments()?
        .last()
        .map(|s| s.to_string())
        .filter(|s| !s.is_empty())
}

fn download_server_jar(parent: &Path, url: &str) -> Result<PathBuf> {
    let res = client().get(url).send()?;
    let filename = res
        .headers()
        .get(CONTENT_DISPOSITION)
        .and_then(|v| v.to_str().ok())
        .and_then(filename_from_cd)
        .or_else(|| filename_from_url(url))
        .unwrap_or_else(|| "server.jar".to_string());
    let bytes = res.bytes()?;
    let jarpath = parent.join(filename);
    std::fs::write(&jarpath, bytes)?;
    Ok(jarpath)
}

fn client<'a>() -> &'a Client {
    CLIENT.get_or_init(|| Client::new())
}
