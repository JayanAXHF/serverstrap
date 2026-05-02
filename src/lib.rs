use std::{fs::File, path::PathBuf, process::Command};

use anyhow::Result;
use inquire::Text;
use tracing::info;

use crate::server_properties::find_replace_kv_pair;

mod fabric;
mod script;
mod server_properties;

pub fn entrypoint() -> Result<()> {
    human_panic::setup_panic!();

    let server_name = Text::new("What is the name of your server?").prompt()?;
    std::fs::create_dir_all(&server_name)?;
    let server_path = PathBuf::from(server_name);
    let jar_file = fabric::initialize_server_jar(&server_path)?;
    Command::new("java")
        .arg("-jar")
        .arg(&jar_file)
        .spawn()
        .unwrap()
        .wait()
        .unwrap();
    let eula_path = &server_path.join("eula.txt");
    let mut eula_file = File::open(eula_path)?;
    info!("Note that you hereby agree to Minecraft's EULA");
    find_replace_kv_pair("eula", "true", &mut eula_file)?;

    Command::new("java")
        .arg("-jar")
        .arg(&jar_file)
        .spawn()
        .unwrap()
        .wait()
        .unwrap();
    let properties_path = server_path.join("server.properties");
    server_properties::bootstrap_server_properties(&properties_path)?;
    Ok(())
}
