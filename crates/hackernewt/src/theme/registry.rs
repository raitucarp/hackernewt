//! Every theme the app knows: the built-ins shipped in the binary, then the
//! user's `*.json` files from the themes folder (reloadable at runtime).

use std::path::{Path, PathBuf};

use gpui_kit::{App, Global, SharedString};

use super::palette::Palette;
use super::spec::ThemeFile;

pub const DEFAULT_DARK: &str = "Ember Night";
pub const DEFAULT_LIGHT: &str = "Ember Day";

const BUILT_IN: [&str; 9] = [
    include_str!("../../assets/themes/ember-night.json"),
    include_str!("../../assets/themes/midnight-lagoon.json"),
    include_str!("../../assets/themes/aurora.json"),
    include_str!("../../assets/themes/graphite.json"),
    include_str!("../../assets/themes/crimson-dusk.json"),
    include_str!("../../assets/themes/ember-day.json"),
    include_str!("../../assets/themes/paper.json"),
    include_str!("../../assets/themes/glacier.json"),
    include_str!("../../assets/themes/lavender-mist.json"),
];

#[derive(Debug, Clone)]
pub struct ThemeEntry {
    pub name: SharedString,
    pub palette: Palette,
    /// Loaded from the user's folder rather than shipped.
    pub user: bool,
}

pub struct ThemeRegistry {
    pub themes: Vec<ThemeEntry>,
    pub folder: PathBuf,
    /// Files or tokens that could not be loaded, shown in settings.
    pub problems: Vec<String>,
}

impl Global for ThemeRegistry {}

impl ThemeRegistry {
    pub fn global(cx: &App) -> &Self {
        cx.global::<Self>()
    }

    pub fn load(folder: PathBuf) -> Self {
        let mut registry = Self { themes: Vec::new(), folder, problems: Vec::new() };
        for json in BUILT_IN {
            match ThemeFile::parse(json) {
                Ok(file) => registry.add(file, false),
                Err(err) => registry.problems.push(format!("built-in theme: {err}")),
            }
        }
        let folder = registry.folder.clone();
        for path in json_files(&folder) {
            let parsed = std::fs::read_to_string(&path).map_err(|err| err.to_string()).and_then(|json| ThemeFile::parse(&json).map_err(|err| err.to_string()));
            match parsed {
                Ok(file) => registry.add(file, true),
                Err(err) => registry.problems.push(format!("{}: {err}", file_name(&path))),
            }
        }
        registry
    }

    fn add(&mut self, file: ThemeFile, user: bool) {
        if self.get(&file.name).is_some() {
            self.problems.push(format!("{}: a theme with this name already exists", file.name));
            return;
        }
        let (palette, problems) = file.palette();
        self.problems.extend(problems);
        self.themes.push(ThemeEntry { name: file.name.into(), palette, user });
    }

    pub fn get(&self, name: &str) -> Option<&ThemeEntry> {
        self.themes.iter().find(|theme| theme.name == name)
    }

    /// `name` if it exists, else the default for the requested appearance.
    pub fn resolve(&self, name: Option<&str>, dark: bool) -> &ThemeEntry {
        let fallback = if dark { DEFAULT_DARK } else { DEFAULT_LIGHT };
        name.and_then(|name| self.get(name)).or_else(|| self.get(fallback)).or_else(|| self.themes.first()).expect("built-in themes are always present")
    }

    /// Write a full template of `palette` into the folder; returns its path.
    pub fn export(&self, name: &str, palette: &Palette) -> std::io::Result<PathBuf> {
        std::fs::create_dir_all(&self.folder)?;
        let slug: String = name.chars().map(|c| if c.is_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
        let path = self.folder.join(format!("{slug}.json"));
        let json = serde_json::to_string_pretty(&ThemeFile::template(name, palette)).map_err(std::io::Error::other)?;
        std::fs::write(&path, json + "\n")?;
        Ok(path)
    }
}

fn json_files(folder: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("json")))
        .collect();
    files.sort();
    files
}

fn file_name(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_ins_load_cleanly() {
        let registry = ThemeRegistry::load(PathBuf::from("does-not-exist"));
        assert_eq!(registry.themes.len(), BUILT_IN.len());
        assert!(registry.problems.is_empty(), "{:?}", registry.problems);
        assert!(registry.resolve(Some("Paper"), true).name == "Paper");
        assert!(registry.resolve(Some("missing"), false).name == DEFAULT_LIGHT);
    }
}
