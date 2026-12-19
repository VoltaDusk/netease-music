use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Artist {
    pub id: i64,
    pub name: String,
    #[serde(default)]
    pub pic_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Album {
    pub id: i64,
    pub name: String,
    #[serde(default)]
    pub pic_url: String,
    #[serde(default)]
    pub size: u32,
    #[serde(default)]
    pub publish_time: i64,
    #[serde(default)]
    pub company: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub album_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Song {
    pub id: i64,
    pub name: String,
    #[serde(default)]
    pub ar: Vec<Artist>,
    #[serde(default)]
    pub al: Album,
    /// Duration in milliseconds
    #[serde(default)]
    pub dt: u64,
}

impl Song {
    pub fn artist_names(&self) -> String {
        if self.ar.is_empty() {
            "未知艺人".to_string()
        } else {
            self.ar
                .iter()
                .map(|a| a.name.as_str())
                .collect::<Vec<_>>()
                .join(" / ")
        }
    }

    pub fn duration_secs(&self) -> f64 {
        self.dt as f64 / 1000.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Creator {
    pub user_id: i64,
    pub nickname: String,
    pub avatar_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Playlist {
    pub id: i64,
    pub name: String,
    #[serde(default)]
    pub cover_img_url: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub play_count: u64,
    #[serde(default)]
    pub track_count: u32,
    #[serde(default)]
    pub creator: Option<Creator>,
    #[serde(default)]
    pub tracks: Option<Vec<Song>>,
    #[serde(default)]
    pub is_album: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LyricLine {
    pub time: f64,
    pub text: String,
    pub translation: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PlayMode {
    #[default]
    Sequence,
    Loop,
    Shuffle,
}

impl PlayMode {
    pub fn next(self) -> Self {
        match self {
            PlayMode::Sequence => PlayMode::Loop,
            PlayMode::Loop => PlayMode::Shuffle,
            PlayMode::Shuffle => PlayMode::Sequence,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            PlayMode::Sequence => "顺序播放",
            PlayMode::Loop => "单曲循环",
            PlayMode::Shuffle => "随机播放",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavView {
    Discover,
    Toplist,
    XiaoMa,
    Search,
    PlaylistDetail,
    Liked,
    History,
}

impl NavView {
    pub fn title(self, is_album: bool) -> &'static str {
        match self {
            NavView::Discover => "发现音乐",
            NavView::Toplist => "排行榜",
            NavView::XiaoMa => "小马喜欢",
            NavView::Search => "搜索",
            NavView::PlaylistDetail => {
                if is_album {
                    "专辑详情"
                } else {
                    "歌单详情"
                }
            }
            NavView::Liked => "我喜欢的音乐",
            NavView::History => "最近播放",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SongQuality {
    Standard,
    Higher,
    Exhigh,
    #[default]
    Lossless,
    Hires,
    Jymaster,
}

impl SongQuality {
    pub fn as_str(self) -> &'static str {
        match self {
            SongQuality::Standard => "standard",
            SongQuality::Higher => "higher",
            SongQuality::Exhigh => "exhigh",
            SongQuality::Lossless => "lossless",
            SongQuality::Hires => "hires",
            SongQuality::Jymaster => "jymaster",
        }
    }

    pub fn from_api_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "standard" => SongQuality::Standard,
            "higher" => SongQuality::Higher,
            "exhigh" => SongQuality::Exhigh,
            "lossless" => SongQuality::Lossless,
            "hires" => SongQuality::Hires,
            "jymaster" => SongQuality::Jymaster,
            _ => SongQuality::Lossless,
        }
    }

    pub fn badge(self) -> &'static str {
        match self {
            SongQuality::Jymaster => "MASTER",
            SongQuality::Hires => "HI-RES",
            SongQuality::Lossless => "LOSSLESS",
            SongQuality::Exhigh => "320K",
            SongQuality::Higher => "192K",
            SongQuality::Standard => "128K",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            SongQuality::Jymaster => "超清母带",
            SongQuality::Hires => "Hi-Res 音质",
            SongQuality::Lossless => "无损音质",
            SongQuality::Exhigh => "极高音质",
            SongQuality::Higher => "较高音质",
            SongQuality::Standard => "标准音质",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            SongQuality::Standard => "标准 (128K)",
            SongQuality::Higher => "较高 (192K)",
            SongQuality::Exhigh => "极高 (320K)",
            SongQuality::Lossless => "无损 (SQ)",
            SongQuality::Hires => "Hi-Res",
            SongQuality::Jymaster => "超清母带",
        }
    }

    pub fn sub(self) -> &'static str {
        match self {
            SongQuality::Jymaster => "Master 24bit/192kHz",
            SongQuality::Hires => "FLAC 24bit/96kHz",
            SongQuality::Lossless => "FLAC 16bit/44.1kHz",
            SongQuality::Exhigh => "MP3 320kbps",
            SongQuality::Higher => "MP3 192kbps",
            SongQuality::Standard => "MP3 128kbps",
        }
    }

    pub fn all_settings_order() -> [Self; 6] {
        [
            SongQuality::Standard,
            SongQuality::Higher,
            SongQuality::Exhigh,
            SongQuality::Lossless,
            SongQuality::Hires,
            SongQuality::Jymaster,
        ]
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct QualityOption {
    pub level: SongQuality,
    pub label: &'static str,
    pub badge: &'static str,
    pub sub: &'static str,
    pub available: bool,
}

impl QualityOption {
    pub fn defaults() -> Vec<Self> {
        vec![
            Self {
                level: SongQuality::Jymaster,
                label: SongQuality::Jymaster.label(),
                badge: SongQuality::Jymaster.badge(),
                sub: SongQuality::Jymaster.sub(),
                available: false,
            },
            Self {
                level: SongQuality::Hires,
                label: SongQuality::Hires.label(),
                badge: SongQuality::Hires.badge(),
                sub: SongQuality::Hires.sub(),
                available: true,
            },
            Self {
                level: SongQuality::Lossless,
                label: SongQuality::Lossless.label(),
                badge: SongQuality::Lossless.badge(),
                sub: SongQuality::Lossless.sub(),
                available: true,
            },
            Self {
                level: SongQuality::Exhigh,
                label: SongQuality::Exhigh.label(),
                badge: SongQuality::Exhigh.badge(),
                sub: SongQuality::Exhigh.sub(),
                available: true,
            },
            Self {
                level: SongQuality::Higher,
                label: SongQuality::Higher.label(),
                badge: SongQuality::Higher.badge(),
                sub: SongQuality::Higher.sub(),
                available: true,
            },
            Self {
                level: SongQuality::Standard,
                label: SongQuality::Standard.label(),
                badge: SongQuality::Standard.badge(),
                sub: SongQuality::Standard.sub(),
                available: true,
            },
        ]
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, Default)]
pub struct CommentUser {
    pub user_id: i64,
    pub nickname: String,
    pub avatar_url: String,
    pub vip_type: i64,
}

#[derive(Debug, Clone, Default)]
pub struct CommentReply {
    pub user: CommentUser,
    pub content: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Default)]
pub struct SongComment {
    pub id: i64,
    pub content: String,
    pub time: i64,
    pub time_str: String,
    pub liked_count: i64,
    pub liked: bool,
    pub user: CommentUser,
    pub be_replied: Vec<CommentReply>,
    pub ip_location: String,
}

#[derive(Debug, Clone, Default)]
pub struct CommentsData {
    pub total: usize,
    pub hot_comments: Vec<SongComment>,
    pub comments: Vec<SongComment>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfile {
    pub user_id: i64,
    pub nickname: String,
    pub avatar_url: String,
    #[serde(default)]
    pub signature: Option<String>,
    #[serde(default)]
    pub vip_type: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct HotSearchItem {
    pub search_word: String,
    pub score: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ApiMode {
    #[default]
    Builtin,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SpectrumMode {
    #[default]
    Bars,
    Wave,
    Mirror,
}

impl SpectrumMode {
    pub fn next(self) -> Self {
        match self {
            SpectrumMode::Bars => SpectrumMode::Wave,
            SpectrumMode::Wave => SpectrumMode::Mirror,
            SpectrumMode::Mirror => SpectrumMode::Bars,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            SpectrumMode::Bars => "频谱柱",
            SpectrumMode::Wave => "声波",
            SpectrumMode::Mirror => "对称",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastType {
    Info,
    Success,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VinylTab {
    Lyrics,
    Comments,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommentFilter {
    All,
    Hot,
    Latest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum XiaoMaFilter {
    All,
    Album,
    Live,
    Single,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchTab {
    Songs,
    Playlists,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginTab {
    Qr,
    Cookie,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QrStatus {
    Loading,
    Waiting,
    Scanned,
    Success,
    Expired,
    Error,
}

pub fn format_time_secs(seconds: f64) -> String {
    if !seconds.is_finite() || seconds < 0.0 {
        return "00:00".to_string();
    }
    let total = seconds.floor() as u64;
    let m = total / 60;
    let s = total % 60;
    format!("{:02}:{:02}", m, s)
}

pub fn format_duration_ms(ms: u64) -> String {
    format_time_secs(ms as f64 / 1000.0)
}

pub fn format_play_count(count: u64) -> String {
    if count >= 100_000_000 {
        format!("{:.1}亿", count as f64 / 100_000_000.0)
    } else if count >= 10_000 {
        format!("{}万", count / 10_000)
    } else {
        count.to_string()
    }
}

pub fn format_count_short(count: usize) -> String {
    if count == 0 {
        return String::new();
    }
    if count >= 10_000 {
        format!("{:.1}w", count as f64 / 10_000.0)
    } else if count >= 1_000 {
        "999+".to_string()
    } else {
        count.to_string()
    }
}

pub fn format_comment_likes(count: i64) -> String {
    if count <= 0 {
        return "0".to_string();
    }
    if count >= 10_000 {
        format!("{:.1}w", count as f64 / 10_000.0)
    } else {
        count.to_string()
    }
}
