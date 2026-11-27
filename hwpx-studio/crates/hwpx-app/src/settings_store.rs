use std::fs;
use std::path::PathBuf;

use crate::fonts::SkinTheme;

#[derive(Debug, Clone)]
pub struct PersistedSettings {
    pub default_font: String,
    pub auto_correct_enabled: bool,
    pub skin: String,
    pub show_rulers: bool,
    pub show_vertical_ruler: bool,
    pub show_para_marks: bool,
    pub recent_files: Vec<String>,
    pub user_snippets: Vec<(String, String)>,
}

impl Default for PersistedSettings {
    fn default() -> Self {
        Self {
            default_font: "함초롬바탕".to_string(),
            auto_correct_enabled: true,
            skin: "default".to_string(),
            show_rulers: true,
            show_vertical_ruler: true,
            show_para_marks: true,
            recent_files: Vec::new(),
            user_snippets: Vec::new(),
        }
    }
}

impl PersistedSettings {
    pub fn skin_theme(&self) -> SkinTheme {
        match self.skin.as_str() {
            "pastel" => SkinTheme::Pastel,
            "dark" => SkinTheme::Dark,
            _ => SkinTheme::Default,
        }
    }

    pub fn set_skin_theme(&mut self, theme: SkinTheme) {
        self.skin = match theme {
            SkinTheme::Default => "default".to_string(),
            SkinTheme::Pastel => "pastel".to_string(),
            SkinTheme::Dark => "dark".to_string(),
        };
    }

    pub fn push_recent(&mut self, path: &str) {
        let p = path.trim();
        if p.is_empty() {
            return;
        }
        self.recent_files.retain(|x| !x.eq_ignore_ascii_case(p));
        self.recent_files.insert(0, p.to_string());
        self.recent_files.truncate(10);
    }

    pub fn serialize(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!("default_font={}\n", self.default_font));
        out.push_str(&format!("auto_correct={}\n", self.auto_correct_enabled));
        out.push_str(&format!("skin={}\n", self.skin));
        out.push_str(&format!("show_rulers={}\n", self.show_rulers));
        out.push_str(&format!("show_vertical_ruler={}\n", self.show_vertical_ruler));
        out.push_str(&format!("show_para_marks={}\n", self.show_para_marks));
        for r in &self.recent_files {
            out.push_str(&format!("recent={r}\n"));
        }
        for (k, v) in &self.user_snippets {
            let esc = v.replace('\n', "\\n");
            out.push_str(&format!("snippet={k}\t{esc}\n"));
        }
        out
    }

    pub fn deserialize(raw: &str) -> Self {
        let mut s = Self::default();
        for line in raw.lines() {
            if let Some((k, v)) = line.split_once('=') {
                let v = v.trim();
                match k.trim() {
                    "default_font" if !v.is_empty() => s.default_font = v.to_string(),
                    "auto_correct" => s.auto_correct_enabled = v == "true",
                    "skin" => s.skin = v.to_string(),
                    "show_rulers" => s.show_rulers = v == "true",
                    "show_vertical_ruler" => s.show_vertical_ruler = v == "true",
                    "show_para_marks" => s.show_para_marks = v == "true",
                    "recent" if !v.is_empty() => s.recent_files.push(v.to_string()),
                    "snippet" => {
                        if let Some((sk, sv)) = v.split_once('\t') {
                            if !sk.trim().is_empty() {
                                s.user_snippets.push((sk.trim().to_string(), sv.replace("\\n", "\n")));
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        s.recent_files.truncate(10);
        s
    }
}

fn settings_path() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME"))
        .or_else(|| std::env::var_os("HOME"))?;
    Some(PathBuf::from(base).join("YachaeHangul").join("settings.ini"))
}

pub fn load_settings() -> PersistedSettings {
    let Some(path) = settings_path() else {
        return PersistedSettings::default();
    };
    fs::read_to_string(path)
        .map(|s| PersistedSettings::deserialize(&s))
        .unwrap_or_default()
}

pub fn save_settings(settings: &PersistedSettings) {
    let Some(path) = settings_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, settings.serialize());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_roundtrip_and_recent_cap() {
        let mut s = PersistedSettings::default();
        s.default_font = "함초롬돋움".to_string();
        s.set_skin_theme(SkinTheme::Dark);
        for i in 0..12 {
            s.push_recent(&format!("C:/docs/file_{i}.hwpx"));
        }
        assert_eq!(s.recent_files.len(), 10);
        let parsed = PersistedSettings::deserialize(&s.serialize());
        assert_eq!(parsed.default_font, "함초롬돋움");
        assert_eq!(parsed.skin_theme(), SkinTheme::Dark);
        assert_eq!(parsed.recent_files[0], "C:/docs/file_11.hwpx");
    }
}
