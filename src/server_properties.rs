use anyhow::Result;
use inquire::Text;
use macros::UniformIter;
use regex::Regex;
use std::{borrow::Cow, fs::File, io, path::Path};
use tracing::warn;

pub fn bootstrap_server_properties(p: &Path) -> Result<()> {
    let mut handler = PropertiesHandler::new(p)?;
    let properties = inquire_values()?;
    flush_properties(&mut handler, properties)
}

#[derive(UniformIter, Default)]
struct EditableProperties {
    gamemode: String,
    #[field_iter(rename = "server-port")]
    server_port: u32,
    #[field_iter(rename = "level-seed")]
    level_seed: u64,
    #[field_iter(rename = "enforce-security-profile")]
    cracked: bool,
}

pub(crate) fn find_replace_kv_pair<V: AsRef<str>, F: io::Read + io::Write>(
    key: &str,
    value: V,
    buf: &mut F,
) -> Result<()> {
    let mut str_buf = String::new();
    buf.read_to_string(&mut str_buf)?;
    let regex = Regex::new(&format!("{key}=(.*)")).unwrap();
    let replaced = regex.replace(&str_buf, format!("{key}={}", value.as_ref()));
    if let Cow::Borrowed(_) = replaced {
        warn!(?key, "key not found");
    }
    buf.write_all(str_buf.as_bytes())?;
    Ok(())
}

#[derive(Debug)]
struct PropertiesHandler {
    handle: File,
}

impl PropertiesHandler {
    pub fn new(p: &Path) -> Result<Self> {
        let f = File::open(p)?;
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
        handler.change_property(key, &value)?
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    #[test]
    fn replace() {
        let mut content = "port=25565".to_string().as_bytes().to_vec();
        let mut haystack = Cursor::new(&mut content);
        find_replace_kv_pair("port", "25566", &mut haystack).unwrap();
        assert_eq!(
            String::from_utf8(haystack.into_inner().to_vec()),
            Ok(String::from("port=25566"))
        );
    }
}
