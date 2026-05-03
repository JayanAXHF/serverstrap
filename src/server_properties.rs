use anyhow::Result;
use inquire::Text;
use macros::UniformIter;
use regex::Regex;
use std::{
    borrow::Cow,
    fs::{File, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
    path::Path,
};
use tracing::{info, warn};

pub fn bootstrap_server_properties(p: &Path) -> Result<()> {
    let mut handler = PropertiesHandler::new(p)?;
    let properties = inquire_values()?;
    flush_properties(&mut handler, properties)
}

#[derive(UniformIter, Default)]
#[allow(unused)]
struct EditableProperties {
    gamemode: String,
    #[field_iter(rename = "server-port")]
    server_port: u32,
    #[field_iter(rename = "level-seed")]
    level_seed: u64,
    #[field_iter(rename = "enforce-secure-profile")]
    only_online_players: bool,
}

pub fn find_replace_kv_pair(key: &str, value: &str, file: &mut File) -> Result<()> {
    let mut buf = String::new();
    file.seek(SeekFrom::Start(0))?;
    file.read_to_string(&mut buf)?;
    let regex = Regex::new(&format!(r"(?m)^{}=.*$", key)).unwrap();
    let replaced = regex.replace(&buf, format!(r"{}={value}", key));

    if let Cow::Borrowed(_) = replaced {
        let matches = regex.is_match(&buf);
        if !matches {
            warn!(regex = ?regex.to_string(), "No match found for");
        }
        warn!(?key, "key not found");
        return Ok(());
    }

    file.seek(SeekFrom::Start(0))?;
    file.write_all(replaced.as_bytes())?;
    file.set_len(replaced.len() as u64)?;

    Ok(())
}

#[derive(Debug)]
struct PropertiesHandler {
    handle: File,
}

impl PropertiesHandler {
    pub fn new(p: &Path) -> Result<Self> {
        let f = OpenOptions::new().read(true).write(true).open(p)?;
        Ok(PropertiesHandler { handle: f })
    }

    pub fn change_property(&mut self, key: &str, value: &str) -> Result<()> {
        find_replace_kv_pair(key, value, &mut self.handle)
    }
}

fn inquire_values() -> Result<EditablePropertiesMonomorph> {
    let mut properties = EditablePropertiesMonomorph::default();
    for (_, field) in EditableProperties::iter_only_fields() {
        let prompt = Text::new(&format!("Enter value for `{field}`")).prompt()?;
        EditableProperties::set_from_str(&mut properties, field, prompt)?;
    }
    Ok(properties)
}

fn flush_properties(
    handler: &mut PropertiesHandler,
    properties: EditablePropertiesMonomorph,
) -> Result<()> {
    for (key, _, value) in properties.iter_named_fields() {
        info!(?key, ?value);
        handler.change_property(key, &value)?
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::io::{Read, Seek, SeekFrom, Write};
    use tempfile::NamedTempFile;

    #[test]
    fn test_find_replace_kv_pair() {
        let mut file = NamedTempFile::new().unwrap();
        let file = file.as_file_mut();

        // write initial content
        write!(file, "port=25565").unwrap();
        file.flush().unwrap();

        // rewind before passing to function
        file.seek(SeekFrom::Start(0)).unwrap();

        find_replace_kv_pair("port", "25566", file).unwrap();

        // rewind again to read result
        file.seek(SeekFrom::Start(0)).unwrap();

        let mut result = String::new();
        file.read_to_string(&mut result).unwrap();

        assert_eq!(result, "port=25566");
    }
}
