use std::{
    fs::{self, File},
    io::Write,
    os::unix::fs::PermissionsExt,
    path::Path,
};

use anyhow::{Context, Result};
use tracing::instrument;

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

#[instrument(fields(parent = %parent.display(), jarpath = %jarpath.display()))]
pub fn build_start_script(parent: &Path, java_cmd: &str, jarpath: &Path) -> Result<()> {
    let script_path = parent.join("start.sh");
    let jar_filename = jarpath
        .file_name()
        .context("jar path must have a filename")?
        .to_string_lossy();
    let cfg = ScriptConfig::new(java_cmd, Path::new(jar_filename.as_ref()));

    let mut file = File::create(&script_path)
        .with_context(|| format!("failed to create start.sh at '{}'", script_path.display()))?;
    file.write_all(cfg.build().as_bytes())
        .with_context(|| format!("failed to write content to '{}'", script_path.display()))?;
    drop(file);

    let mut perms = fs::metadata(&script_path)
        .with_context(|| format!("failed to read metadata for '{}'", script_path.display()))?
        .permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&script_path, perms).with_context(|| {
        format!(
            "failed to set executable permissions on '{}'",
            script_path.display()
        )
    })?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::{fs, os::unix::fs::PermissionsExt};

    #[test]
    fn build_start_script_is_executable_and_uses_relative_jar_filename() {
        let dir = tempfile::tempdir().unwrap();
        let jarpath = dir.path().join("server.jar");

        build_start_script(dir.path(), "java", &jarpath).unwrap();

        let script_path = dir.path().join("start.sh");
        let script = fs::read_to_string(&script_path).unwrap();
        let mode = fs::metadata(&script_path).unwrap().permissions().mode() & 0o777;

        assert_eq!(mode, 0o755);
        assert!(script.contains("-jar server.jar nogui"));
        assert!(!script.contains(&jarpath.display().to_string()));
    }
}
