use crate::api::demo_songs;
use crate::models::{ApiMode, Song, SongQuality, SpectrumMode, UserProfile};
use crate::theme::ThemeMode;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedState {
    #[serde(default)]
    pub theme: ThemeMode,
    #[serde(default = "default_light_cover_theme")]
    pub light_cover_theme: bool,
    #[serde(default = "default_volume")]
    pub volume: f32,
    #[serde(default)]
    pub quality: SongQuality,
    #[serde(default)]
    pub api_mode: ApiMode,
    #[serde(default = "default_api_url")]
    pub api_base_url: String,
    #[serde(default = "generate_device_id")]
    pub device_id: String,
    #[serde(default)]
    pub spectrum_mode: SpectrumMode,
    #[serde(default)]
    pub user_profile: Option<UserProfile>,
    #[serde(default)]
    pub cookie: String,
    #[serde(default = "default_liked_ids")]
    pub liked_ids: Vec<i64>,
    #[serde(default)]
    pub liked_songs: Vec<Song>,
    #[serde(default = "default_history")]
    pub history: Vec<Song>,
    #[serde(default)]
    pub desktop_lyrics_enabled: bool,
    #[serde(default)]
    pub desktop_lyrics_locked: bool,
    #[serde(default = "default_desktop_lyrics_font_size")]
    pub desktop_lyrics_font_size: f32,
    #[serde(default)]
    pub desktop_lyrics_scheme: u8,
    #[serde(default)]
    pub desktop_lyrics_backdrop: bool,
    #[serde(default)]
    pub desktop_lyrics_origin: Option<(f32, f32)>,
}

fn default_light_cover_theme() -> bool {
    true
}

fn default_volume() -> f32 {
    0.25
}

fn default_desktop_lyrics_font_size() -> f32 {
    27.0
}

fn default_api_url() -> String {
    "http://localhost:3000".to_string()
}

fn default_liked_ids() -> Vec<i64> {
    vec![1330348068]
}

fn default_history() -> Vec<Song> {
    demo_songs()
}

fn generate_device_id() -> String {
    let mut bytes = [0u8; 16];
    for b in &mut bytes {
        *b = rand::random();
    }
    hex::encode(bytes)
}

impl Default for PersistedState {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Dark,
            light_cover_theme: default_light_cover_theme(),
            volume: default_volume(),
            quality: SongQuality::Lossless,
            api_mode: ApiMode::Builtin,
            api_base_url: default_api_url(),
            device_id: generate_device_id(),
            spectrum_mode: SpectrumMode::Bars,
            user_profile: None,
            cookie: String::new(),
            liked_ids: default_liked_ids(),
            liked_songs: Vec::new(),
            history: default_history(),
            desktop_lyrics_enabled: false,
            desktop_lyrics_locked: false,
            desktop_lyrics_font_size: default_desktop_lyrics_font_size(),
            desktop_lyrics_scheme: 0,
            desktop_lyrics_backdrop: false,
            desktop_lyrics_origin: None,
        }
    }
}

fn state_path() -> PathBuf {
    if let Some(proj) = ProjectDirs::from("com", "netease", "cloudmusic-gpui") {
        let dir = proj.config_dir();
        let _ = fs::create_dir_all(dir);
        return dir.join("state.json");
    }
    PathBuf::from("cloudmusic-gpui-state.json")
}

pub fn load_state() -> PersistedState {
    let path = state_path();
    if let Ok(content) = fs::read_to_string(&path) {
        if let Ok(mut parsed) = serde_json::from_str::<PersistedState>(&content) {
            parsed.volume = parsed.volume.clamp(0.0, 1.0);
            parsed.desktop_lyrics_font_size = parsed.desktop_lyrics_font_size.clamp(18.0, 38.0);
            parsed.desktop_lyrics_scheme %= 4;
            if parsed.device_id.is_empty() {
                parsed.device_id = generate_device_id();
            }
            if parsed.history.is_empty() {
                parsed.history = demo_songs();
            }
            return parsed;
        }
    }
    let state = PersistedState::default();
    save_state(&state);
    state
}

pub fn save_state(state: &PersistedState) {
    let path = state_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(state) {
        let _ = fs::write(path, json);
    }
}

pub fn liked_id_set(ids: &[i64]) -> HashSet<i64> {
    ids.iter().copied().collect()
}
