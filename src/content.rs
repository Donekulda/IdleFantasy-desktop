//! Game content from the SDK: the embedded base pack plus the player's mod packs (ADR 0011 in the SDK).
//!
//! Mods live in `mods/` next to the working directory (override with `IDLE_FANTASY_MODS`). Each mod is a
//! content pack: a folder with a `content.index.toml` and its data under `data/<namespace>/<table>/`. Only the
//! mods listed in `mods/load_order.txt` are loaded, one folder name per line, in that order; the later pack
//! wins. File access lives here because the SDK is IO-free: the client hands it a [`ContentSource`] per pack.

use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use bevy::prelude::*;
use sdk::content::{ContentSource, Layer, SourceError};
use sdk::{Content, ValidationReport};

/// Environment variable naming the mods directory (default `mods`).
pub const MODS_ENV: &str = "IDLE_FANTASY_MODS";
/// The file in the mods directory that lists the enabled mods in load order.
pub const LOAD_ORDER: &str = "load_order.txt";

/// Content lives for the whole process, so screens can borrow its strings as `&'static str`.
static CONTENT: OnceLock<Content> = OnceLock::new();

/// The loaded content, its validation report and what happened while loading it.
#[derive(Resource)]
pub struct GameContent {
    pub content: &'static Content,
    pub report: ValidationReport,
    /// Startup messages for the event log: the layers loaded, problems, the fallback to the base.
    pub notices: Vec<String>,
}

pub struct ContentPlugin;

impl Plugin for ContentPlugin {
    fn build(&self, app: &mut App) {
        let dir = std::env::var_os(MODS_ENV)
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("mods"));
        app.insert_resource(load(&dir));
    }
}

/// Loads the base and the enabled mods from `mods_dir`. A mod set that fails to load (bad JSON, an
/// unknown file, ...) is dropped as a whole and the base is used alone, so a broken mod never stops the
/// game from starting.
pub fn load(mods_dir: &Path) -> GameContent {
    let (content, mut notices) = match load_with_mods(mods_dir) {
        Ok(loaded) => loaded,
        Err(message) => {
            error!("{message}");
            let base = Content::embedded().expect("the embedded base content loads");
            (base, vec![format!("Mods disabled: {message}")])
        }
    };
    let content = CONTENT.get_or_init(|| content);
    let report = content.validate();
    notices.insert(
        0,
        format!(
            "Content v{}: {} | {} errors, {} warnings",
            base_version(content),
            pack_ids(content, " + "),
            report.errors.len(),
            report.warnings.len()
        ),
    );
    for issue in report.errors.iter().chain(&report.warnings) {
        warn!("content: {issue}");
    }
    info!("{}", notices[0]);
    GameContent {
        content,
        report,
        notices,
    }
}

fn load_with_mods(mods_dir: &Path) -> Result<(Content, Vec<String>), String> {
    let mut notices = Vec::new();
    let names = match std::fs::read_to_string(mods_dir.join(LOAD_ORDER)) {
        Ok(text) => parse_load_order(&text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => {
            return Err(format!(
                "cannot read {}: {e}",
                mods_dir.join(LOAD_ORDER).display()
            ));
        }
    };
    let mut sources = Vec::new();
    for name in &names {
        let root = mods_dir.join(name);
        if root.is_dir() {
            sources.push((name.as_str(), ModDir(root)));
        } else {
            notices.push(format!(
                "Mod `{name}` is listed but {} is missing",
                root.display()
            ));
        }
    }
    let layers: Vec<Layer> = sources
        .iter()
        .map(|(name, source)| Layer::new(name, source))
        .collect();
    let content = Content::embedded_with(&layers).map_err(|e| e.to_string())?;
    Ok((content, notices))
}

/// Mod names from `load_order.txt`: one per line, blank lines and `#` comments skipped.
pub fn parse_load_order(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

/// A mod directory on disk.
pub struct ModDir(pub PathBuf);

impl ContentSource for ModDir {
    fn read(&self, path: &str) -> Result<Cow<'static, str>, SourceError> {
        std::fs::read_to_string(self.0.join(path))
            .map(Cow::Owned)
            .map_err(|e| match e.kind() {
                std::io::ErrorKind::NotFound => SourceError::Missing,
                _ => SourceError::Io(e.to_string()),
            })
    }

    fn files(&self) -> Result<Vec<String>, SourceError> {
        let mut files = Vec::new();
        walk(&self.0, "", &mut files).map_err(|e| SourceError::Io(e.to_string()))?;
        files.sort();
        Ok(files)
    }
}

fn walk(dir: &Path, prefix: &str, out: &mut Vec<String>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let rel = format!("{prefix}{name}");
        if entry.file_type()?.is_dir() {
            walk(&entry.path(), &format!("{rel}/"), out)?;
        } else {
            out.push(rel);
        }
    }
    Ok(())
}

/// The version of the base pack (the first one loaded), or `?` when no pack was loaded.
pub fn base_version(content: &Content) -> &str {
    content.packs().first().map_or("?", |p| p.version.as_str())
}

/// The ids of the loaded packs in load order, base first, joined by `sep`.
pub fn pack_ids(content: &Content, sep: &str) -> String {
    let ids: Vec<&str> = content.packs().iter().map(|p| p.id.as_str()).collect();
    ids.join(sep)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("idle-fantasy-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn load_order_skips_blanks_and_comments() {
        assert_eq!(
            parse_load_order("# enabled\nfirst\n\n  second  \n"),
            ["first", "second"]
        );
    }

    #[test]
    fn mod_dir_lists_files_recursively() {
        let dir = scratch("walk");
        std::fs::create_dir_all(dir.join("dungeons")).unwrap();
        std::fs::write(dir.join("ores.json"), "{}").unwrap();
        std::fs::write(dir.join("dungeons/x.json"), "null").unwrap();
        assert_eq!(
            ModDir(dir.clone()).files().unwrap(),
            ["dungeons/x.json", "ores.json"]
        );
        assert_eq!(ModDir(dir).read("nope.json"), Err(SourceError::Missing));
    }

    /// Writes the pack index of a mod named `id` under `dir/id`.
    fn mod_pack(dir: &Path, id: &str) {
        std::fs::create_dir_all(dir.join(id)).unwrap();
        std::fs::write(
            dir.join(id).join("content.index.toml"),
            format!("id = \"{id}\"\nname = \"{id}\"\nversion = \"0.1.0\"\nkind = \"mod\"\nformat = {{ min = 1, max = 1 }}\n"),
        )
        .unwrap();
    }

    #[test]
    fn listed_mod_overrides_the_base() {
        let dir = scratch("override");
        mod_pack(&dir, "cheap_copper");
        std::fs::create_dir_all(dir.join("cheap_copper/data/example/ores")).unwrap();
        std::fs::write(dir.join(LOAD_ORDER), "cheap_copper\nnot_there\n").unwrap();
        std::fs::write(
            dir.join("cheap_copper/data/example/ores/ores.json"),
            r#"{ "copper_ore": { "display_name": "Copper Ore", "level_required": 5,
                 "xp_per_ore": 99, "time_per_ore": 1 } }"#,
        )
        .unwrap();
        let (content, notices) = load_with_mods(&dir).unwrap();
        assert_eq!(content.ores["copper_ore"].xp_per_ore, 99);
        assert_eq!(content.packs().len(), 2);
        assert!(notices[0].contains("not_there"));
        assert!(content.validate().is_ok());
    }

    #[test]
    fn broken_mod_is_reported_with_its_layer() {
        let dir = scratch("broken");
        mod_pack(&dir, "bad");
        std::fs::create_dir_all(dir.join("bad/data/bad/unknown_table")).unwrap();
        std::fs::write(dir.join(LOAD_ORDER), "bad").unwrap();
        std::fs::write(dir.join("bad/data/bad/unknown_table/x.json"), "{}").unwrap();
        let message = load_with_mods(&dir).unwrap_err();
        assert!(
            message.contains("bad") && message.contains("unknown_table"),
            "{message}"
        );
    }
}
