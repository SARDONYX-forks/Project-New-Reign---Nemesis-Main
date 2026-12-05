//! Mods installed in `<engine_dir>/mods/<mod code>/info.ini`.

use std::path::Path;

use crate::config::ModEntry;

#[derive(Debug, Clone)]
pub struct ModInfo {
    /// Lowercase directory name. Passed to the engine with `-m`.
    pub code: String,
    pub name: String,
    pub author: String,
    pub site: String,
    pub checked: bool,
}

fn parse_info(code: String, text: &str) -> ModInfo {
    let mut info = ModInfo {
        name: code.clone(),
        code,
        author: String::new(),
        site: String::new(),
        checked: true,
    };

    for line in text.lines() {
        let Some((key, value)) = line.trim().split_once('=') else {
            continue;
        };
        let value = value.trim().to_owned();

        match key.trim() {
            "name" => info.name = value,
            "author" => info.author = value,
            "site" => info.site = value,
            _ => {}
        }
    }

    info
}

/// Scan the installed mods and order them by `saved_order`.
/// Mods that are not in `saved_order` are appended (active) in name order.
pub fn scan(mods_dir: &Path, saved_order: &[ModEntry]) -> Vec<ModInfo> {
    let Ok(entries) = std::fs::read_dir(mods_dir) else {
        return Vec::new();
    };

    let mut found: Vec<ModInfo> = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| {
            let text = std::fs::read(entry.path().join("info.ini")).ok()?;
            let code = entry.file_name().to_string_lossy().to_lowercase();
            Some(parse_info(code, &String::from_utf8_lossy(&text)))
        })
        .collect();

    found.sort_by_key(|a| a.name.to_lowercase());

    let mut ordered = Vec::with_capacity(found.len());

    for entry in saved_order {
        if let Some(index) = found.iter().position(|info| info.code == entry.code) {
            let mut info = found.remove(index);
            info.checked = entry.checked;
            ordered.push(info);
        }
    }

    ordered.extend(found);
    ordered
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_info_ini() {
        let info = parse_info(
            "nemesis".into(),
            "name=Nemesis PCEA\nauthor=Shikyo\r\nsite = https://example.com\nauto=foo",
        );
        assert_eq!(info.name, "Nemesis PCEA");
        assert_eq!(info.author, "Shikyo");
        assert_eq!(info.site, "https://example.com");
    }
}
