//! System font loading for the four data-font choices. Microsoft fonts
//! are never bundled (licence); they are loaded from the OS font folder
//! at runtime, with a metric-similar open fallback when absent.

use egui::{FontData, FontDefinitions, FontFamily};
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontChoice {
    CourierNew,
    SegoeUi,
    Georgia,
    Consolas,
}

impl FontChoice {
    pub const ALL: [FontChoice; 4] = [
        FontChoice::CourierNew,
        FontChoice::SegoeUi,
        FontChoice::Georgia,
        FontChoice::Consolas,
    ];
    pub fn name(self) -> &'static str {
        match self {
            FontChoice::CourierNew => "Courier New",
            FontChoice::SegoeUi => "Segoe UI",
            FontChoice::Georgia => "Georgia",
            FontChoice::Consolas => "Consolas",
        }
    }
    pub fn from_name(name: &str) -> FontChoice {
        FontChoice::ALL
            .into_iter()
            .find(|f| f.name() == name)
            .unwrap_or(FontChoice::Consolas)
    }
    /// (exact filenames, fallback filenames)
    fn candidates(self) -> (&'static [&'static str], &'static [&'static str]) {
        match self {
            FontChoice::CourierNew => (
                &["cour.ttf", "Courier New.ttf"],
                &["LiberationMono-Regular.ttf", "DejaVuSansMono.ttf"],
            ),
            FontChoice::SegoeUi => (
                &["segoeui.ttf", "Segoe UI.ttf"],
                &[
                    "LiberationSans-Regular.ttf",
                    "DejaVuSans.ttf",
                    "NotoSans-Regular.ttf",
                ],
            ),
            FontChoice::Georgia => (
                &["georgia.ttf", "Georgia.ttf"],
                &["LiberationSerif-Regular.ttf", "DejaVuSerif.ttf"],
            ),
            FontChoice::Consolas => (
                &["consola.ttf", "Consolas.ttf"],
                &["LiberationMono-Regular.ttf", "DejaVuSansMono.ttf"],
            ),
        }
    }
    fn default_family(self) -> FontFamily {
        match self {
            FontChoice::SegoeUi | FontChoice::Georgia => FontFamily::Proportional,
            _ => FontFamily::Monospace,
        }
    }
}

fn font_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(windir) = std::env::var("WINDIR") {
        dirs.push(PathBuf::from(windir).join("Fonts"));
    }
    dirs.push(PathBuf::from(r"C:\Windows\Fonts"));
    for base in [
        "/usr/share/fonts",
        "/usr/local/share/fonts",
        "/Library/Fonts",
        "/System/Library/Fonts",
    ] {
        dirs.push(PathBuf::from(base));
    }
    if let Ok(home) = std::env::var("HOME") {
        dirs.push(PathBuf::from(&home).join(".fonts"));
        dirs.push(PathBuf::from(&home).join(".local/share/fonts"));
        dirs.push(PathBuf::from(&home).join("Library/Fonts"));
    }
    dirs
}

fn find_font_file(file_name: &str) -> Option<PathBuf> {
    // Search recursively but bounded (font dirs can be large).
    fn search(dir: &std::path::Path, name: &str, depth: usize) -> Option<PathBuf> {
        if depth == 0 {
            return None;
        }
        let direct = dir.join(name);
        if direct.is_file() {
            return Some(direct);
        }
        let entries = std::fs::read_dir(dir).ok()?;
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if let Some(found) = search(&path, name, depth - 1) {
                    return Some(found);
                }
            }
        }
        None
    }
    for dir in font_dirs() {
        if let Some(found) = search(&dir, file_name, 3) {
            return Some(found);
        }
    }
    None
}

/// Which choices loaded exactly vs. via fallback (for menu tooltips).
#[derive(Debug, Clone, Copy, Default)]
pub struct FontAvailability {
    pub exact: [bool; 4],
    pub fallback: [bool; 4],
}

impl FontAvailability {
    pub fn note(&self, choice: FontChoice) -> Option<&'static str> {
        let idx = FontChoice::ALL.iter().position(|f| *f == choice)?;
        if self.exact[idx] {
            None
        } else if self.fallback[idx] {
            Some("system font not found, using a similar fallback")
        } else {
            Some("system font not found, using the built-in font")
        }
    }
}

pub fn install_fonts(ctx: &egui::Context) -> FontAvailability {
    let mut defs = FontDefinitions::default();
    let mut availability = FontAvailability::default();
    for (idx, choice) in FontChoice::ALL.into_iter().enumerate() {
        let (exact_names, fallback_names) = choice.candidates();
        let mut loaded: Option<(String, Vec<u8>, bool)> = None;
        for name in exact_names {
            if let Some(path) = find_font_file(name) {
                if let Ok(bytes) = std::fs::read(&path) {
                    loaded = Some((format!("data-{}", choice.name()), bytes, true));
                    break;
                }
            }
        }
        if loaded.is_none() {
            for name in fallback_names {
                if let Some(path) = find_font_file(name) {
                    if let Ok(bytes) = std::fs::read(&path) {
                        loaded = Some((format!("data-{}", choice.name()), bytes, false));
                        break;
                    }
                }
            }
        }
        let family = FontFamily::Name(choice.name().into());
        match loaded {
            Some((font_name, bytes, is_exact)) => {
                availability.exact[idx] = is_exact;
                availability.fallback[idx] = !is_exact;
                defs.font_data
                    .insert(font_name.clone(), Arc::new(FontData::from_owned(bytes)));
                let mut chain = vec![font_name];
                if let Some(defaults) = defs.families.get(&choice.default_family()) {
                    chain.extend(defaults.iter().cloned());
                }
                defs.families.insert(family, chain);
            }
            None => {
                let defaults = defs
                    .families
                    .get(&choice.default_family())
                    .cloned()
                    .unwrap_or_default();
                defs.families.insert(family, defaults);
            }
        }
    }
    ctx.set_fonts(defs);
    availability
}
