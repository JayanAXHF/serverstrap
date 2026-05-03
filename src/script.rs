use std::{
    fs::{self, File},
    io::Write,
    os::unix::fs::PermissionsExt,
    path::Path,
};

use anyhow::Result;

const SCRIPT: &str = include_str!("../etc/start.sh");

struct ScriptConfig<'a> {
    java_cmd: &'a str,
    jarpath: &'a Path,
}

impl<'a> ScriptConfig<'a> {
    fn new(java_cmd: &'a str, jarpath: &'a Path) -> Self {
        Self { java_cmd, jarpath }
    }

    fn build(&self) -> String {
        SCRIPT
            .replace("|java|", self.java_cmd)
            .replace("|jarpath|", &self.jarpath.display().to_string())
    }
}

pub fn build_start_script(parent: &Path, java_cmd: &str, jarpath: &Path) -> Result<()> {
    let script_path = parent.join("start.sh");
    let mut file = File::create(&script_path)?;
    let mut perms = fs::metadata(&script_path)?.permissions();
    perms.set_mode(0o755);
    let cfg = ScriptConfig::new(java_cmd, jarpath);
    file.write_all(cfg.build().as_bytes())?;
    Ok(())
}
