use crate::models::{
    Album, ApiMode, Artist, CommentReply, CommentUser, CommentsData, Creator, HotSearchItem,
    LyricLine, Playlist, QualityOption, Song, SongComment, SongQuality, UserProfile,
};
use aes::cipher::{BlockEncryptMut, KeyInit, block_padding::Pkcs7};
use chrono::{DateTime, Local};
use md5::{Digest, Md5};
use regex::Regex;
use reqwest::Client;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::{
    Arc, Mutex, OnceLock,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const EAPI_BASE: &str = "https://interfacepc.music.163.com";
const EAPI_KEY: &[u8; 16] = b"e82ckenh8dichen8";
pub const DEMO_COOKIE_TOKEN: &str = "DEMO_MUSIC_U_COOKIE_TOKEN";
pub const DEFAULT_AVATAR_URL: &str =
    "https://p1.music.126.net/6y-UleORITEDbvrOLV0Q8A==/5639395138885805.jpg?param=120y120";

type Aes128EcbEnc = ecb::Encryptor<aes::Aes128>;

#[derive(Debug, Clone)]
pub enum AccountStatus {
    Active(UserProfile),
    Expired,
    NetworkError,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiActionOutcome {
    Ok,
    AuthExpired,
    Failed,
}

fn is_real_auth_cookie(cookie: &str) -> bool {
    let trimmed = cookie.trim();
    !trimmed.is_empty() && trimmed != DEMO_COOKIE_TOKEN
}

fn is_auth_expired_code(v: &Value) -> bool {
    matches!(v["code"].as_i64(), Some(301 | 302 | 20001))
}

#[derive(Clone)]
pub struct SongUrlResult {
    pub url: String,
    pub br: u64,
    pub level: SongQuality,
    pub ext: String,
}

#[derive(Clone)]
struct CachedSongUrl {
    result: SongUrlResult,
    expires_at: Instant,
}

pub struct QrCheckResult {
    pub code: i64,
    pub message: String,
    pub cookie: String,
}

#[derive(Clone)]
pub struct ApiClient {
    http: Client,
    stream_http: Client,
    config: Arc<Mutex<ApiConfig>>,
    nmtid: Arc<Mutex<String>>,
    wnmcid: Arc<String>,
    song_url_cache: Arc<Mutex<HashMap<String, CachedSongUrl>>>,
    lyric_cache: Arc<Mutex<HashMap<i64, Vec<LyricLine>>>>,
    qualities_cache: Arc<Mutex<HashMap<i64, Vec<QualityOption>>>>,
    auth_expired: Arc<AtomicBool>,
    auth_suspect: Arc<AtomicBool>,
}

struct ApiConfig {
    mode: ApiMode,
    base_url: String,
    device_id: String,
    cookie: String,
}

impl ApiClient {
    pub fn new(mode: ApiMode, base_url: String, device_id: String, cookie: String) -> Self {
        let http = Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(12))
            .tcp_nodelay(true)
            .pool_idle_timeout(Duration::from_secs(60))
            .pool_max_idle_per_host(8)
            .build()
            .unwrap_or_else(|_| Client::new());

        // Dedicated streaming client: fast connect + per-chunk read timeout, no total download cap
        let stream_http = Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .read_timeout(Duration::from_secs(15))
            .tcp_nodelay(true)
            .pool_idle_timeout(Duration::from_secs(90))
            .pool_max_idle_per_host(8)
            .build()
            .unwrap_or_else(|_| Client::new());

        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let wnmcid = format!("ncmgui.{}.01.0", now_ms);

        Self {
            http,
            stream_http,
            config: Arc::new(Mutex::new(ApiConfig {
                mode,
                base_url: base_url.trim_end_matches('/').to_string(),
                device_id,
                cookie,
            })),
            nmtid: Arc::new(Mutex::new(String::new())),
            wnmcid: Arc::new(wnmcid),
            song_url_cache: Arc::new(Mutex::new(HashMap::new())),
            lyric_cache: Arc::new(Mutex::new(HashMap::new())),
            qualities_cache: Arc::new(Mutex::new(HashMap::new())),
            auth_expired: Arc::new(AtomicBool::new(false)),
            auth_suspect: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn http(&self) -> &Client {
        &self.http
    }

    pub fn stream_http(&self) -> &Client {
        &self.stream_http
    }

    pub fn set_mode(&self, mode: ApiMode) {
        if let Ok(mut cfg) = self.config.lock() {
            cfg.mode = mode;
        }
    }

    pub fn set_base_url(&self, url: &str) {
        if let Ok(mut cfg) = self.config.lock() {
            cfg.base_url = url.trim().trim_end_matches('/').to_string();
        }
    }

    pub fn set_cookie(&self, cookie: &str) {
        if let Ok(mut cfg) = self.config.lock() {
            cfg.cookie = cookie.to_string();
        }
        self.auth_expired.store(false, Ordering::SeqCst);
        self.auth_suspect.store(false, Ordering::SeqCst);
    }

    pub fn take_auth_expired(&self) -> bool {
        self.auth_expired.swap(false, Ordering::SeqCst)
    }

    pub fn take_auth_suspect(&self) -> bool {
        self.auth_suspect.swap(false, Ordering::SeqCst)
    }

    pub fn clear_song_url_cache(&self) {
        if let Ok(mut c) = self.song_url_cache.lock() {
            c.clear();
        }
    }

    fn snapshot_cfg(&self) -> (ApiMode, String, String, String) {
        let cfg = self.config.lock().unwrap();
        (
            cfg.mode,
            cfg.base_url.clone(),
            cfg.device_id.clone(),
            cfg.cookie.clone(),
        )
    }

    async fn request(
        &self,
        uri: &str,
        data: Value,
        custom_cookie: Option<&str>,
    ) -> anyhow::Result<(Value, Vec<String>)> {
        let (mode, base_url, _, _) = self.snapshot_cfg();
        if mode == ApiMode::Custom {
            if let Some(ep) = map_eapi_to_custom_endpoint(uri, &data) {
                if let Ok(val) = self.custom_request(&base_url, &ep, custom_cookie).await {
                    return Ok((val, Vec::new()));
                }
            }
        }
        self.native_eapi_request(uri, data, custom_cookie).await
    }

    async fn native_eapi_request(
        &self,
        uri: &str,
        data: Value,
        custom_cookie: Option<&str>,
    ) -> anyhow::Result<(Value, Vec<String>)> {
        let (_, _, device_id, saved_cookie) = self.snapshot_cfg();
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let buildver = (now_ms / 1000).to_string();

        let active_cookie = custom_cookie.unwrap_or(&saved_cookie);
        let parsed_ck = parse_cookie_kv(active_cookie);
        let csrf = parsed_ck.get("__csrf").cloned().unwrap_or_default();
        let cached_nmtid = self.nmtid.lock().map(|s| s.clone()).unwrap_or_default();
        let effective_nmtid = parsed_ck
            .get("NMTID")
            .cloned()
            .filter(|s| !s.is_empty())
            .unwrap_or(cached_nmtid);

        // Synced with NeteaseCloudMusicApiEnhanced/api-enhanced v4.42.0 PC EAPI spec
        let osver = "Microsoft-Windows-10-Professional-build-19045-64bit";
        let appver = "3.1.17.204416";
        let mut header_map = serde_json::Map::new();
        header_map.insert("osver".into(), Value::String(osver.into()));
        header_map.insert("deviceId".into(), Value::String(device_id.clone()));
        header_map.insert("os".into(), Value::String("pc".into()));
        header_map.insert("appver".into(), Value::String(appver.into()));
        header_map.insert("versioncode".into(), Value::String("140".into()));
        header_map.insert("mobilename".into(), Value::String(String::new()));
        header_map.insert("buildver".into(), Value::String(buildver));
        header_map.insert("resolution".into(), Value::String("1920x1080".into()));
        header_map.insert("__csrf".into(), Value::String(csrf));
        header_map.insert("channel".into(), Value::String("netease".into()));
        header_map.insert(
            "requestId".into(),
            Value::String(format!("{}_{:04}", now_ms, (now_ms % 1000))),
        );
        if let Some(mu) = parsed_ck.get("MUSIC_U").filter(|s| !s.is_empty()) {
            header_map.insert("MUSIC_U".into(), Value::String(mu.clone()));
        }
        if let Some(ma) = parsed_ck.get("MUSIC_A").filter(|s| !s.is_empty()) {
            header_map.insert("MUSIC_A".into(), Value::String(ma.clone()));
        }
        if !effective_nmtid.is_empty() {
            header_map.insert("NMTID".into(), Value::String(effective_nmtid.clone()));
        }

        let mut cookie_header = format!(
            "os=pc; appver={}; osver={}; deviceId={}; channel=netease; WEVNSM=1.0.0; WNMCID={}; __remember_me=true",
            appver, osver, device_id, self.wnmcid
        );
        if !effective_nmtid.is_empty() && !parsed_ck.contains_key("NMTID") {
            cookie_header.push_str(&format!("; NMTID={}", effective_nmtid));
        }
        if !active_cookie.is_empty() {
            cookie_header.push_str("; ");
            cookie_header.push_str(active_cookie);
        }

        let mut payload = match data {
            Value::Object(map) => map,
            _ => serde_json::Map::new(),
        };
        payload.entry("e_r".to_string()).or_insert(Value::Bool(false));
        payload.insert("header".to_string(), Value::Object(header_map));
        let payload_val = Value::Object(payload);

        let encrypted = eapi_encrypt(uri, &payload_val);
        let body_str = format!("params={}", urlencoding::encode(&encrypted));
        let sub = uri.strip_prefix("/api/").unwrap_or(uri);
        let full_url = format!("{}/eapi/{}", EAPI_BASE, sub);

        let resp = self
            .http
            .post(&full_url)
            .header(
                "User-Agent",
                "Mozilla/5.0 (Windows NT 10.0; WOW64) AppleWebKit/537.36 (KHTML, like Gecko) Safari/537.36 Chrome/91.0.4472.164 NeteaseMusicDesktop/3.1.29.205117",
            )
            .header("Content-Type", "application/x-www-form-urlencoded")
            .header("Cookie", cookie_header)
            .header("Referer", "https://music.163.com/")
            .body(body_str)
            .send()
            .await?;

        let mut cookies = Vec::new();
        for val in resp.headers().get_all(reqwest::header::SET_COOKIE) {
            if let Ok(s) = val.to_str() {
                // Capture server-issued NMTID so we don't trigger repeated NMTID re-issue branch
                if let Some(kv) = s.split(';').next() {
                    if let Some(nmtid_val) = kv.strip_prefix("NMTID=").filter(|v| !v.is_empty()) {
                        if let Ok(mut slot) = self.nmtid.lock() {
                            *slot = nmtid_val.to_string();
                        }
                    }
                }
                cookies.push(s.to_string());
            }
        }

        let text = resp.text().await?;
        let parsed: Value = serde_json::from_str(&text)?;
        if custom_cookie.is_none()
            && is_real_auth_cookie(&saved_cookie)
            && !uri.starts_with("/api/login/")
            && uri != "/api/logout"
            && is_auth_expired_code(&parsed)
        {
            self.auth_expired.store(true, Ordering::SeqCst);
        }
        Ok((parsed, cookies))
    }

    async fn direct_get(&self, url: &str) -> anyhow::Result<Value> {
        let resp = self
            .http
            .get(url)
            .header(
                "User-Agent",
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36",
            )
            .header("Referer", "https://music.163.com/")
            .send()
            .await?;
        let text = resp.text().await?;
        Ok(serde_json::from_str(&text)?)
    }

    async fn custom_request(
        &self,
        base_url: &str,
        endpoint: &str,
        custom_cookie: Option<&str>,
    ) -> anyhow::Result<Value> {
        let (_, _, _, saved_cookie) = self.snapshot_cfg();
        let cookie = custom_cookie.unwrap_or(&saved_cookie);
        let url = format!("{}/{}", base_url, endpoint.trim_start_matches('/'));
        let mut req = self.http.get(&url);
        // api-enhanced v4.42.0 supports reading Cookie directly from HTTP headers
        if !cookie.is_empty() {
            req = req.header("Cookie", cookie);
        }
        let resp = req.send().await?;
        let status = resp.status();
        let is_auth_http = matches!(status.as_u16(), 301 | 401);
        if !status.is_success() && !is_auth_http {
            // Still inspect JSON body in case api-enhanced wrapped code 301 in HTTP 400/403
            if let Ok(text) = resp.text().await {
                if let Ok(val) = serde_json::from_str::<Value>(&text) {
                    if is_auth_expired_code(&val) {
                        if custom_cookie.is_none()
                            && is_real_auth_cookie(&saved_cookie)
                            && !endpoint.starts_with("/login/")
                            && !endpoint.starts_with("/logout")
                        {
                            self.auth_expired.store(true, Ordering::SeqCst);
                        }
                        return Ok(val);
                    }
                }
            }
            anyhow::bail!("HTTP {}", status);
        }
        let val: Value = resp.json().await?;
        if custom_cookie.is_none()
            && is_real_auth_cookie(&saved_cookie)
            && !endpoint.starts_with("/login/")
            && !endpoint.starts_with("/logout")
            && (is_auth_http || is_auth_expired_code(&val))
        {
            self.auth_expired.store(true, Ordering::SeqCst);
        }
        Ok(val)
    }

    pub async fn check_connection(&self) -> (bool, u64) {
        let start = Instant::now();
        let (mode, base_url, _, _) = self.snapshot_cfg();
        let ok = if mode == ApiMode::Custom {
            self.http
                .get(format!("{}/banner?type=0", base_url))
                .timeout(Duration::from_secs(3))
                .send()
                .await
                .map(|r| r.status().is_success())
                .unwrap_or(false)
        } else {
            self.native_eapi_request("/api/v2/banner/get", json!({ "clientType": "pc" }), None)
                .await
                .map(|(v, _)| v["code"].as_i64() == Some(200) || v["banners"].is_array())
                .unwrap_or(false)
        };
        (ok, start.elapsed().as_millis() as u64)
    }

    pub async fn get_personalized_playlists(&self, limit: usize) -> Vec<Playlist> {
        if let Ok((res, _)) = self
            .request("/api/personalized/playlist", json!({ "limit": limit }), None)
            .await
        {
            if let Some(arr) = res["result"].as_array() {
                let items: Vec<Playlist> = arr
                    .iter()
                    .map(|item| Playlist {
                        id: item["id"].as_i64().unwrap_or(0),
                        name: item["name"].as_str().unwrap_or("推荐歌单").to_string(),
                        cover_img_url: normalize_cover_url(
                            item["picUrl"]
                                .as_str()
                                .or_else(|| item["coverImgUrl"].as_str())
                                .unwrap_or(""),
                            240,
                        ),
                        description: item["copywriter"]
                            .as_str()
                            .or_else(|| item["description"].as_str())
                            .map(|s| s.to_string()),
                        play_count: json_to_u64(&item["playCount"]),
                        track_count: json_to_u64(&item["trackCount"]) as u32,
                        creator: None,
                        tracks: None,
                        is_album: false,
                    })
                    .collect();
                if !items.is_empty() {
                    return items;
                }
            }
        }
        fallback_playlists()
    }

    pub async fn get_personalized_newsongs(&self, limit: usize) -> Vec<Song> {
        if let Ok((res, _)) = self
            .request("/api/personalized/newsong", json!({ "limit": limit }), None)
            .await
        {
            if let Some(arr) = res["result"].as_array() {
                let songs: Vec<Song> = arr
                    .iter()
                    .map(|item| {
                        if item["song"].is_object() {
                            format_song(&item["song"])
                        } else {
                            format_song(item)
                        }
                    })
                    .collect();
                if !songs.is_empty() {
                    return songs;
                }
            }
        }
        demo_songs()
    }

    pub async fn get_toplist(&self) -> Vec<Playlist> {
        if let Ok((res, _)) = self.request("/api/toplist", json!({}), None).await {
            if let Some(arr) = res["list"].as_array() {
                let list: Vec<Playlist> = arr
                    .iter()
                    .map(|item| Playlist {
                        id: item["id"].as_i64().unwrap_or(0),
                        name: item["name"].as_str().unwrap_or("排行榜").to_string(),
                        cover_img_url: normalize_cover_url(
                            item["coverImgUrl"].as_str().unwrap_or(""),
                            240,
                        ),
                        description: item["description"].as_str().map(|s| s.to_string()),
                        play_count: json_to_u64(&item["playCount"]),
                        track_count: json_to_u64(&item["trackCount"]) as u32,
                        creator: None,
                        tracks: None,
                        is_album: false,
                    })
                    .collect();
                if !list.is_empty() {
                    return list;
                }
            }
        }
        vec![
            Playlist {
                id: 19723756,
                name: "飙升榜".into(),
                play_count: 888888,
                track_count: 100,
                ..Default::default()
            },
            Playlist {
                id: 3779629,
                name: "新歌榜".into(),
                play_count: 999999,
                track_count: 100,
                ..Default::default()
            },
            Playlist {
                id: 3778678,
                name: "热歌榜".into(),
                play_count: 1200000,
                track_count: 100,
                ..Default::default()
            },
            Playlist {
                id: 2884035,
                name: "原创榜".into(),
                play_count: 666666,
                track_count: 100,
                ..Default::default()
            },
        ]
    }

    pub async fn get_playlist_detail(&self, id: i64, limit: usize) -> (Playlist, Vec<Song>) {
        if let Ok((res, _)) = self
            .request(
                "/api/v6/playlist/detail",
                json!({ "id": id, "n": limit, "s": 8 }),
                None,
            )
            .await
        {
            if let Some(p) = res["playlist"].as_object() {
                let tracks: Vec<Song> = p
                    .get("tracks")
                    .and_then(|v| v.as_array())
                    .map(|arr| arr.iter().map(format_song).collect())
                    .unwrap_or_default();

                let creator = p.get("creator").and_then(|c| c.as_object()).map(|c| Creator {
                    user_id: c.get("userId").and_then(|v| v.as_i64()).unwrap_or(0),
                    nickname: c
                        .get("nickname")
                        .and_then(|v| v.as_str())
                        .unwrap_or("云音乐达人")
                        .to_string(),
                    avatar_url: normalize_cover_url(
                        c.get("avatarUrl")
                            .and_then(|v| v.as_str())
                            .unwrap_or(DEFAULT_AVATAR_URL),
                        80,
                    ),
                });

                let playlist = Playlist {
                    id: p.get("id").and_then(|v| v.as_i64()).unwrap_or(id),
                    name: p
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("精选歌单")
                        .to_string(),
                    cover_img_url: normalize_cover_url(
                        p.get("coverImgUrl").and_then(|v| v.as_str()).unwrap_or(""),
                        300,
                    ),
                    description: p
                        .get("description")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                    play_count: p.get("playCount").map(json_to_u64).unwrap_or(0),
                    track_count: p
                        .get("trackCount")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(tracks.len() as u64) as u32,
                    creator,
                    tracks: None,
                    is_album: false,
                };
                return (playlist, tracks);
            }
        }

        let songs = demo_songs();
        (
            Playlist {
                id,
                name: "精选音乐专辑".into(),
                description: Some("精选好歌慢节奏播放".into()),
                play_count: 1_000_000,
                track_count: songs.len() as u32,
                ..Default::default()
            },
            songs,
        )
    }

    pub async fn get_song_url(&self, id: i64, level: SongQuality) -> SongUrlResult {
        let cache_key = format!("{}_{}", id, level.as_str());
        if let Ok(cache) = self.song_url_cache.lock() {
            if let Some(entry) = cache.get(&cache_key) {
                if entry.expires_at > Instant::now() {
                    return entry.result.clone();
                }
            }
        }

        let (_, _, _, saved_cookie) = self.snapshot_cfg();
        let has_real_cookie = is_real_auth_cookie(&saved_cookie);

        if let Ok((res, _)) = self
            .request(
                "/api/song/enhance/player/url/v1",
                json!({
                    "ids": format!("[{}]", id),
                    "level": level.as_str(),
                    "encodeType": "flac"
                }),
                None,
            )
            .await
        {
            if let Some(item) = res["data"].as_array().and_then(|a| a.first()) {
                let is_free_trial = !item["freeTrialInfo"].is_null();
                if has_real_cookie && (is_free_trial || item["url"].as_str().unwrap_or("").is_empty())
                {
                    // NetEase often silently downgrades expired cookies to guest trial/null URL instead of 301
                    self.auth_suspect.store(true, Ordering::SeqCst);
                }
                if let Some(url) = item["url"].as_str().filter(|u| !u.is_empty()) {
                    let actual_level = item["level"]
                        .as_str()
                        .map(SongQuality::from_api_str)
                        .unwrap_or(level);
                    let ext = item["type"]
                        .as_str()
                        .map(|s| s.trim().to_ascii_lowercase())
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| {
                            let path_part = url.split('?').next().unwrap_or(url);
                            path_part
                                .rsplit('.')
                                .next()
                                .filter(|e| e.len() <= 5)
                                .unwrap_or("")
                                .to_ascii_lowercase()
                        });
                    let result = SongUrlResult {
                        url: url.to_string(),
                        br: item["br"].as_u64().unwrap_or(0),
                        level: actual_level,
                        ext,
                    };
                    if let Ok(mut cache) = self.song_url_cache.lock() {
                        if cache.len() > 200 {
                            cache.clear();
                        }
                        cache.insert(
                            cache_key,
                            CachedSongUrl {
                                result: result.clone(),
                                expires_at: Instant::now() + Duration::from_secs(20 * 60),
                            },
                        );
                    }
                    return result;
                }
            }
        }

        SongUrlResult {
            url: format!("https://music.163.com/song/media/outer/url?id={}.mp3", id),
            br: 128_000,
            level,
            ext: "mp3".to_string(),
        }
    }

    pub async fn get_song_qualities(&self, song_id: i64) -> Vec<QualityOption> {
        if let Ok(cache) = self.qualities_cache.lock() {
            if let Some(q) = cache.get(&song_id) {
                return q.clone();
            }
        }

        if let Ok((res, _)) = self
            .request(
                "/api/v3/song/detail",
                json!({ "c": format!("[{{\"id\":{}}}]", song_id) }),
                None,
            )
            .await
        {
            if let Some(song) = res["songs"].as_array().and_then(|a| a.first()) {
                let maxbr = res["privileges"]
                    .as_array()
                    .and_then(|a| a.first())
                    .and_then(|p| p["maxbr"].as_u64())
                    .unwrap_or(0);

                let opts = vec![
                    QualityOption {
                        level: SongQuality::Jymaster,
                        label: SongQuality::Jymaster.label(),
                        badge: SongQuality::Jymaster.badge(),
                        sub: SongQuality::Jymaster.sub(),
                        available: !song["jm"].is_null() || maxbr > 1_800_000,
                    },
                    QualityOption {
                        level: SongQuality::Hires,
                        label: SongQuality::Hires.label(),
                        badge: SongQuality::Hires.badge(),
                        sub: SongQuality::Hires.sub(),
                        available: !song["hr"].is_null() || maxbr >= 1_800_000,
                    },
                    QualityOption {
                        level: SongQuality::Lossless,
                        label: SongQuality::Lossless.label(),
                        badge: SongQuality::Lossless.badge(),
                        sub: SongQuality::Lossless.sub(),
                        available: !song["sq"].is_null() || maxbr >= 999_000,
                    },
                    QualityOption {
                        level: SongQuality::Exhigh,
                        label: SongQuality::Exhigh.label(),
                        badge: SongQuality::Exhigh.badge(),
                        sub: SongQuality::Exhigh.sub(),
                        available: !song["h"].is_null() || maxbr >= 320_000,
                    },
                    QualityOption {
                        level: SongQuality::Higher,
                        label: SongQuality::Higher.label(),
                        badge: SongQuality::Higher.badge(),
                        sub: SongQuality::Higher.sub(),
                        available: !song["m"].is_null() || maxbr >= 192_000,
                    },
                    QualityOption {
                        level: SongQuality::Standard,
                        label: SongQuality::Standard.label(),
                        badge: SongQuality::Standard.badge(),
                        sub: SongQuality::Standard.sub(),
                        available: true,
                    },
                ];

                if let Ok(mut cache) = self.qualities_cache.lock() {
                    if cache.len() > 200 {
                        cache.clear();
                    }
                    cache.insert(song_id, opts.clone());
                }
                return opts;
            }
        }

        QualityOption::defaults()
    }

    pub async fn get_lyric(&self, id: i64) -> Vec<LyricLine> {
        if let Ok(cache) = self.lyric_cache.lock() {
            if let Some(lrc) = cache.get(&id) {
                return lrc.clone();
            }
        }

        if let Ok((res, _)) = self
            .request("/api/song/lyric", json!({ "id": id, "lv": -1, "tv": -1 }), None)
            .await
        {
            if let Some(lrc_str) = res["lrc"]["lyric"].as_str() {
                let tlrc_str = res["tlyric"]["lyric"].as_str().unwrap_or("");
                let parsed = parse_lyrics(lrc_str, tlrc_str);
                if !parsed.is_empty() {
                    if let Ok(mut cache) = self.lyric_cache.lock() {
                        if cache.len() > 200 {
                            cache.clear();
                        }
                        cache.insert(id, parsed.clone());
                    }
                    return parsed;
                }
            }
        }

        vec![
            LyricLine {
                time: 0.0,
                text: "正在伴随旋律起伏...".into(),
                translation: None,
            },
            LyricLine {
                time: 5.0,
                text: "（纯音乐，请静心欣赏）".into(),
                translation: None,
            },
        ]
    }

    pub async fn search_songs(&self, keywords: &str, limit: usize) -> Vec<Song> {
        if let Ok((res, _)) = self
            .request(
                "/api/cloudsearch/pc",
                json!({ "s": keywords, "type": 1, "limit": limit, "offset": 0 }),
                None,
            )
            .await
        {
            if let Some(arr) = res["result"]["songs"].as_array() {
                return arr.iter().map(format_song).collect();
            }
        }
        let kw = keywords.to_lowercase();
        let filtered: Vec<Song> = demo_songs()
            .into_iter()
            .filter(|s| {
                s.name.to_lowercase().contains(&kw)
                    || s.ar.iter().any(|a| a.name.to_lowercase().contains(&kw))
            })
            .collect();
        if filtered.is_empty() {
            demo_songs()
        } else {
            filtered
        }
    }

    pub async fn search_playlists(&self, keywords: &str, limit: usize) -> Vec<Playlist> {
        if let Ok((res, _)) = self
            .request(
                "/api/cloudsearch/pc",
                json!({ "s": keywords, "type": 1000, "limit": limit, "offset": 0 }),
                None,
            )
            .await
        {
            if let Some(arr) = res["result"]["playlists"].as_array() {
                return arr
                    .iter()
                    .map(|p| Playlist {
                        id: p["id"].as_i64().unwrap_or(0),
                        name: p["name"].as_str().unwrap_or("歌单").to_string(),
                        cover_img_url: normalize_cover_url(
                            p["coverImgUrl"]
                                .as_str()
                                .or_else(|| p["picUrl"].as_str())
                                .unwrap_or(""),
                            240,
                        ),
                        play_count: json_to_u64(&p["playCount"]),
                        track_count: p["trackCount"].as_u64().unwrap_or(0) as u32,
                        description: p["description"].as_str().map(|s| s.to_string()),
                        creator: None,
                        tracks: None,
                        is_album: false,
                    })
                    .collect();
            }
        }
        Vec::new()
    }

    pub async fn get_hot_search(&self) -> Vec<HotSearchItem> {
        if let Ok((res, _)) = self.request("/api/hotsearchlist/get", json!({}), None).await {
            if let Some(arr) = res["data"].as_array() {
                let items: Vec<HotSearchItem> = arr
                    .iter()
                    .filter_map(|item| {
                        let word = item["searchWord"].as_str()?.to_string();
                        Some(HotSearchItem {
                            search_word: word,
                            score: item["score"].as_i64().unwrap_or(0),
                        })
                    })
                    .collect();
                if !items.is_empty() {
                    return items;
                }
            }
        }
        vec![
            HotSearchItem { search_word: "周杰伦".into(), score: 99999 },
            HotSearchItem { search_word: "起风了".into(), score: 87654 },
            HotSearchItem { search_word: "陈奕迅".into(), score: 76543 },
            HotSearchItem { search_word: "林俊杰".into(), score: 65432 },
            HotSearchItem { search_word: "张杰".into(), score: 54321 },
            HotSearchItem { search_word: "纯音乐".into(), score: 43210 },
        ]
    }

    pub async fn get_qr_key(&self) -> anyhow::Result<String> {
        let (res, _) = self
            .request("/api/login/qrcode/unikey", json!({ "type": 3 }), None)
            .await?;
        let key = res["unikey"]
            .as_str()
            .or_else(|| res["data"]["unikey"].as_str())
            .unwrap_or("")
            .to_string();
        if key.is_empty() {
            anyhow::bail!("未能获取到授权 Key");
        }
        Ok(key)
    }

    pub async fn check_qr_status(&self, key: &str) -> QrCheckResult {
        if let Ok((res, set_cookies)) = self
            .request(
                "/api/login/qrcode/client/login",
                json!({ "type": 3, "key": key }),
                None,
            )
            .await
        {
            let code = res["code"].as_i64().unwrap_or(801);
            let mut cookie = res["cookie"].as_str().unwrap_or("").to_string();
            if !set_cookies.is_empty() {
                let extracted: Vec<&str> = set_cookies
                    .iter()
                    .filter_map(|c| c.split(';').next())
                    .filter(|c| c.contains('='))
                    .collect();
                if !extracted.is_empty() {
                    let joined = extracted.join("; ");
                    if cookie.is_empty() {
                        cookie = joined;
                    } else {
                        cookie = format!("{}; {}", cookie, joined);
                    }
                }
            }
            let message = res["message"]
                .as_str()
                .map(|s| s.to_string())
                .unwrap_or_else(|| match code {
                    800 => "二维码已失效，点击刷新".into(),
                    802 => "扫描成功，请在手机上点击确认".into(),
                    803 => "授权成功".into(),
                    _ => "请使用网易云音乐 APP 扫码登录".into(),
                });
            return QrCheckResult {
                code,
                message,
                cookie,
            };
        }
        QrCheckResult {
            code: 801,
            message: "等待扫码...".into(),
            cookie: String::new(),
        }
    }

    pub async fn get_user_account_status(&self, cookie: Option<&str>) -> AccountStatus {
        let Ok((res, _)) = self
            .request("/api/nuser/account/get", json!({}), cookie)
            .await
        else {
            return AccountStatus::NetworkError;
        };

        if is_auth_expired_code(&res) {
            return AccountStatus::Expired;
        }

        let code = res["code"].as_i64().unwrap_or(200);
        if code >= 500 || code == -460 || code == -462 {
            return AccountStatus::NetworkError;
        }

        let profile = res.get("profile").filter(|v| v.is_object());
        let account = res.get("account").filter(|v| v.is_object());
        let is_anon = account
            .and_then(|a| a["anonimousUser"].as_bool())
            .unwrap_or(false)
            || account.and_then(|a| a["status"].as_i64()) == Some(-10);

        if is_anon || profile.is_none() {
            return AccountStatus::Expired;
        }

        let user_id = profile
            .and_then(|p| p["userId"].as_i64())
            .or_else(|| account.and_then(|a| a["id"].as_i64()))
            .unwrap_or(0);
        if user_id <= 0 {
            return AccountStatus::Expired;
        }

        let nickname = profile
            .and_then(|p| p["nickname"].as_str())
            .or_else(|| account.and_then(|a| a["userName"].as_str()))
            .unwrap_or("云音乐用户")
            .to_string();
        let avatar_url = normalize_cover_url(
            profile
                .and_then(|p| p["avatarUrl"].as_str())
                .unwrap_or(DEFAULT_AVATAR_URL),
            120,
        );
        AccountStatus::Active(UserProfile {
            user_id,
            nickname,
            avatar_url,
            signature: profile
                .and_then(|p| p["signature"].as_str())
                .map(|s| s.to_string()),
            vip_type: profile.and_then(|p| p["vipType"].as_i64()),
        })
    }


    pub async fn get_user_playlists(&self, uid: i64) -> Vec<Playlist> {
        if let Ok((res, _)) = self
            .request(
                "/api/user/playlist",
                json!({ "uid": uid, "limit": 30, "offset": 0 }),
                None,
            )
            .await
        {
            if let Some(arr) = res["playlist"].as_array() {
                return arr
                    .iter()
                    .map(|p| Playlist {
                        id: p["id"].as_i64().unwrap_or(0),
                        name: p["name"].as_str().unwrap_or("歌单").to_string(),
                        cover_img_url: normalize_cover_url(
                            p["coverImgUrl"].as_str().unwrap_or(""),
                            240,
                        ),
                        play_count: json_to_u64(&p["playCount"]),
                        track_count: p["trackCount"].as_u64().unwrap_or(0) as u32,
                        description: p["description"].as_str().map(|s| s.to_string()),
                        creator: None,
                        tracks: None,
                        is_album: false,
                    })
                    .collect();
            }
        }
        Vec::new()
    }

    pub async fn get_user_likelist(&self, uid: i64) -> Vec<i64> {
        if let Ok((res, _)) = self
            .request("/api/song/like/get", json!({ "uid": uid }), None)
            .await
        {
            if let Some(arr) = res["ids"].as_array() {
                return arr.iter().filter_map(|v| v.as_i64()).collect();
            }
        }
        Vec::new()
    }

    pub async fn get_user_liked_songs(&self, uid: i64) -> Vec<Song> {
        let playlists = self.get_user_playlists(uid).await;
        if let Some(liked_pl) = playlists
            .iter()
            .find(|p| p.name.contains("喜欢的音乐"))
            .or_else(|| playlists.first())
        {
            let (_, tracks) = self.get_playlist_detail(liked_pl.id, 1000).await;
            return tracks;
        }
        Vec::new()
    }

    pub async fn like_song(&self, id: i64, like: bool) -> ApiActionOutcome {
        match self
            .request(
                "/api/radio/like",
                json!({
                    "alg": "itembased",
                    "trackId": id,
                    "like": like,
                    "time": "3"
                }),
                None,
            )
            .await
        {
            Ok((v, _)) if v["code"].as_i64() == Some(200) => ApiActionOutcome::Ok,
            Ok((v, _)) if is_auth_expired_code(&v) => ApiActionOutcome::AuthExpired,
            _ => ApiActionOutcome::Failed,
        }
    }

    pub async fn logout(&self) {
        let _ = self.request("/api/logout", json!({}), None).await;
    }

    pub async fn get_artist_albums(&self, artist_id: i64, limit: usize) -> Vec<Album> {
        let mut remote: Vec<Album> = Vec::new();
        let url = format!(
            "https://music.163.com/api/artist/albums/{}?limit={}&offset=0",
            artist_id, limit
        );

        if let Ok(res) = self.direct_get(&url).await {
            if let Some(arr) = res["hotAlbums"].as_array() {
                remote = arr.iter().map(parse_album_item).collect();
            }
        }

        if remote.is_empty() {
            if let Ok((res, _)) = self
                .request(
                    &format!("/api/artist/albums/{}", artist_id),
                    json!({ "limit": limit, "offset": 0, "total": true }),
                    None,
                )
                .await
            {
                if let Some(arr) = res["hotAlbums"].as_array() {
                    remote = arr.iter().map(parse_album_item).collect();
                }
            }
        }

        let clean_remote: Vec<Album> = remote
            .into_iter()
            .filter(|a| {
                let n = a.name.to_lowercase();
                if n.contains("(伴奏)") || n.contains("（伴奏）") {
                    return false;
                }
                if (n.contains("原声") || n.contains("电视剧") || n.contains("电影原声"))
                    && a.size > 6
                    && !n.contains("张杰")
                {
                    return false;
                }
                true
            })
            .collect();

        let mut result = Vec::new();
        let mut seen = HashSet::new();
        for classic in zhangjie_classic_albums() {
            seen.insert(classic.id);
            result.push(classic);
        }
        for item in clean_remote {
            if seen.insert(item.id) {
                result.push(item);
            }
        }
        result
    }

    pub async fn get_album_detail(&self, album_id: i64) -> (Playlist, Vec<Song>) {
        let url = format!("https://music.163.com/api/v1/album/{}", album_id);
        let parsed = match self.direct_get(&url).await {
            Ok(v) if v["album"].is_object() => Some(v),
            _ => self
                .request(&format!("/api/v1/album/{}", album_id), json!({}), None)
                .await
                .ok()
                .map(|(v, _)| v)
                .filter(|v| v["album"].is_object()),
        };

        if let Some(res) = parsed {
            let al = &res["album"];
            let al_id = al["id"].as_i64().unwrap_or(album_id);
            let al_name = al["name"].as_str().unwrap_or("张杰经典专辑").to_string();
            let al_pic = normalize_cover_url(al["picUrl"].as_str().unwrap_or(""), 300);

            let tracks: Vec<Song> = res["songs"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .map(|s| {
                            let mut song = format_song(s);
                            if song.al.id == 0 {
                                song.al.id = al_id;
                                song.al.name = al_name.clone();
                            }
                            if song.al.pic_url.is_empty() {
                                song.al.pic_url = al_pic.clone();
                            }
                            if song.ar.is_empty() {
                                song.ar.push(Artist {
                                    id: 6472,
                                    name: "张杰".into(),
                                    pic_url: None,
                                });
                            }
                            song
                        })
                        .collect()
                })
                .unwrap_or_default();

            let desc = al["description"]
                .as_str()
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
                .unwrap_or_else(|| {
                    let company = al["company"].as_str().unwrap_or("天娱/行星文化");
                    format!("唱片公司：{} · 共 {} 首歌曲", company, tracks.len())
                });

            let playlist = Playlist {
                id: al_id,
                name: al_name,
                cover_img_url: al_pic,
                description: Some(desc),
                play_count: json_to_u64(&al["playCount"]),
                track_count: tracks.len() as u32,
                creator: Some(Creator {
                    user_id: al["artist"]["id"].as_i64().unwrap_or(6472),
                    nickname: al["artist"]["name"].as_str().unwrap_or("张杰").to_string(),
                    avatar_url: normalize_cover_url(
                        al["artist"]["picUrl"]
                            .as_str()
                            .unwrap_or(DEFAULT_AVATAR_URL),
                        80,
                    ),
                }),
                tracks: Some(tracks.clone()),
                is_album: true,
            };
            return (playlist, tracks);
        }

        let matched = zhangjie_classic_albums()
            .into_iter()
            .find(|a| a.id == album_id);
        let songs = zhangjie_core_songs();
        (
            Playlist {
                id: album_id,
                name: matched
                    .as_ref()
                    .map(|a| a.name.clone())
                    .unwrap_or_else(|| "张杰经典专辑".into()),
                cover_img_url: matched
                    .map(|a| a.pic_url)
                    .unwrap_or_default(),
                description: Some("张杰音乐专辑典藏 · 华语流行天籁之音".into()),
                play_count: 999_999,
                track_count: songs.len() as u32,
                creator: Some(Creator {
                    user_id: 6472,
                    nickname: "张杰".into(),
                    avatar_url: DEFAULT_AVATAR_URL.into(),
                }),
                tracks: Some(songs.clone()),
                is_album: true,
            },
            songs,
        )
    }

    pub async fn get_song_comments(&self, song_id: i64, limit: usize, offset: usize) -> CommentsData {
        let url = format!(
            "https://music.163.com/api/v1/resource/comments/R_SO_4_{}?limit={}&offset={}",
            song_id, limit, offset
        );
        let parsed = match self.direct_get(&url).await {
            Ok(v) if v["code"].as_i64() == Some(200) => Some(v),
            _ => self
                .request(
                    &format!("/api/v1/resource/comments/R_SO_4_{}", song_id),
                    json!({ "limit": limit, "offset": offset }),
                    None,
                )
                .await
                .ok()
                .map(|(v, _)| v),
        };

        if let Some(res) = parsed {
            let hot: Vec<SongComment> = res["hotComments"]
                .as_array()
                .map(|a| a.iter().map(format_comment).collect())
                .unwrap_or_default();
            let comments: Vec<SongComment> = res["comments"]
                .as_array()
                .map(|a| a.iter().map(format_comment).collect())
                .unwrap_or_default();
            if !hot.is_empty() || !comments.is_empty() || res["total"].is_u64() {
                let total = res["total"]
                    .as_u64()
                    .map(|t| t as usize)
                    .unwrap_or(hot.len() + comments.len());
                return CommentsData {
                    total,
                    hot_comments: hot,
                    comments,
                };
            }
        }

        let demo = demo_comments();
        CommentsData {
            total: demo.len(),
            hot_comments: demo,
            comments: Vec::new(),
        }
    }

    pub async fn like_comment(&self, song_id: i64, comment_id: i64, like: bool) -> ApiActionOutcome {
        match self
            .request(
                "/api/v1/comment/like",
                json!({
                    "id": song_id,
                    "cid": comment_id,
                    "t": if like { 1 } else { 0 },
                    "type": 0
                }),
                None,
            )
            .await
        {
            Ok((v, _)) if v["code"].as_i64() == Some(200) => ApiActionOutcome::Ok,
            Ok((v, _)) if is_auth_expired_code(&v) => ApiActionOutcome::AuthExpired,
            _ => ApiActionOutcome::Failed,
        }
    }
}

fn json_to_u64(v: &Value) -> u64 {
    v.as_u64()
        .or_else(|| v.as_f64().filter(|f| *f >= 0.0).map(|f| f as u64))
        .unwrap_or(0)
}

fn parse_cookie_kv(cookie_str: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for part in cookie_str.split(';') {
        let trimmed = part.trim();
        if let Some((k, v)) = trimmed.split_once('=') {
            let key = k.trim();
            let val = v.trim();
            if !key.is_empty() {
                map.insert(key.to_string(), val.to_string());
            }
        }
    }
    map
}

/// Maps internal NetEase EAPI paths + payloads to `NeteaseCloudMusicApiEnhanced/api-enhanced` v4.42.0 REST routes.
fn map_eapi_to_custom_endpoint(uri: &str, data: &Value) -> Option<String> {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    match uri {
        "/api/personalized/playlist" => {
            let limit = data["limit"].as_u64().unwrap_or(12);
            Some(format!("/personalized?limit={}", limit))
        }
        "/api/personalized/newsong" => {
            let limit = data["limit"].as_u64().unwrap_or(10);
            Some(format!("/personalized/newsong?limit={}", limit))
        }
        "/api/toplist" => Some("/toplist".to_string()),
        "/api/v6/playlist/detail" => {
            let id = data["id"].as_i64()?;
            Some(format!("/playlist/detail?id={}&s=8", id))
        }
        "/api/song/enhance/player/url/v1" => {
            let id_str = data["ids"]
                .as_str()
                .map(|s| s.trim_matches(&['[', ']'][..]).to_string())
                .or_else(|| {
                    data["ids"]
                        .as_array()
                        .and_then(|a| a.first())
                        .and_then(|v| v.as_i64())
                        .map(|n| n.to_string())
                })?;
            let level = data["level"].as_str().unwrap_or("exhigh");
            Some(format!(
                "/song/url/v1?id={}&level={}&encodeType=flac",
                id_str, level
            ))
        }
        "/api/v3/song/detail" => {
            let c = data["c"].as_str()?;
            // Extract numeric ID from `[{"id":12345}]`
            let digits: String = c.chars().filter(|ch| ch.is_ascii_digit()).collect();
            if digits.is_empty() {
                None
            } else {
                Some(format!("/song/detail?ids={}", digits))
            }
        }
        "/api/song/lyric" => {
            let id = data["id"].as_i64()?;
            Some(format!("/lyric?id={}", id))
        }
        "/api/cloudsearch/pc" => {
            let kw = urlencoding::encode(data["s"].as_str().unwrap_or(""));
            let ty = data["type"].as_u64().unwrap_or(1);
            let limit = data["limit"].as_u64().unwrap_or(30);
            let offset = data["offset"].as_u64().unwrap_or(0);
            Some(format!(
                "/cloudsearch?keywords={}&type={}&limit={}&offset={}",
                kw, ty, limit, offset
            ))
        }
        "/api/hotsearchlist/get" => Some("/search/hot/detail".to_string()),
        "/api/login/qrcode/unikey" => Some(format!("/login/qr/key?timestamp={}", ts)),
        "/api/login/qrcode/client/login" => {
            let key = urlencoding::encode(data["key"].as_str()?);
            Some(format!("/login/qr/check?key={}&timestamp={}", key, ts))
        }
        "/api/nuser/account/get" => Some(format!("/user/account?timestamp={}", ts)),
        "/api/user/playlist" => {
            let uid = data["uid"].as_i64()?;
            let limit = data["limit"].as_u64().unwrap_or(30);
            let offset = data["offset"].as_u64().unwrap_or(0);
            Some(format!(
                "/user/playlist?uid={}&limit={}&offset={}",
                uid, limit, offset
            ))
        }
        "/api/song/like/get" => {
            let uid = data["uid"].as_i64()?;
            Some(format!("/likelist?uid={}&timestamp={}", uid, ts))
        }
        "/api/radio/like" => {
            let id = data["trackId"].as_i64()?;
            let like = data["like"].as_bool().unwrap_or(true);
            Some(format!("/like?id={}&like={}&timestamp={}", id, like, ts))
        }
        "/api/v1/comment/like" => {
            let id = data["id"].as_i64()?;
            let cid = data["cid"].as_i64()?;
            let t = data["t"].as_i64().unwrap_or(1);
            let ty = data["type"].as_i64().unwrap_or(0);
            Some(format!(
                "/comment/like?id={}&cid={}&t={}&type={}&timestamp={}",
                id, cid, t, ty, ts
            ))
        }
        "/api/logout" => Some(format!("/logout?timestamp={}", ts)),
        other => {
            if let Some(artist_id) = other.strip_prefix("/api/artist/albums/") {
                let limit = data["limit"].as_u64().unwrap_or(50);
                Some(format!("/artist/album?id={}&limit={}", artist_id, limit))
            } else if let Some(album_id) = other.strip_prefix("/api/v1/album/") {
                Some(format!("/album?id={}", album_id))
            } else if let Some(song_id) = other.strip_prefix("/api/v1/resource/comments/R_SO_4_") {
                let limit = data["limit"].as_u64().unwrap_or(30);
                let offset = data["offset"].as_u64().unwrap_or(0);
                Some(format!(
                    "/comment/music?id={}&limit={}&offset={}",
                    song_id, limit, offset
                ))
            } else {
                None
            }
        }
    }
}

pub fn eapi_encrypt(url: &str, data: &Value) -> String {
    let text = serde_json::to_string(data).unwrap_or_else(|_| "{}".to_string());
    let message = format!("nobody{}use{}md5forencrypt", url, text);
    let mut hasher = Md5::new();
    hasher.update(message.as_bytes());
    let digest = hex::encode(hasher.finalize());
    let raw = format!("{}-36cd479b6b5-{}-36cd479b6b5-{}", url, text, digest);
    let raw_bytes = raw.as_bytes();

    let mut buf = vec![0u8; raw_bytes.len() + 16];
    buf[..raw_bytes.len()].copy_from_slice(raw_bytes);
    let ct = Aes128EcbEnc::new(EAPI_KEY.into())
        .encrypt_padded_mut::<Pkcs7>(&mut buf, raw_bytes.len())
        .expect("AES ECB encrypt failed");
    hex::encode_upper(ct)
}

pub fn normalize_cover_url(raw: &str, size: u32) -> String {
    if raw.is_empty() {
        return String::new();
    }
    let mut url = raw.replace("http://", "https://");
    if !url.contains("?param=") && url.contains("music.126.net") {
        url.push_str(&format!("?param={}y{}", size, size));
    }
    url
}

fn parse_album_item(a: &Value) -> Album {
    Album {
        id: a["id"].as_i64().unwrap_or(0),
        name: a["name"].as_str().unwrap_or("未知专辑").to_string(),
        pic_url: normalize_cover_url(a["picUrl"].as_str().unwrap_or(""), 240),
        size: a["size"].as_u64().unwrap_or(0) as u32,
        publish_time: a["publishTime"].as_i64().unwrap_or(0),
        company: a["company"].as_str().unwrap_or("").to_string(),
        description: a["description"].as_str().unwrap_or("").to_string(),
        album_type: a["type"]
            .as_str()
            .or_else(|| a["subType"].as_str())
            .unwrap_or("专辑")
            .to_string(),
    }
}

fn format_song(raw: &Value) -> Song {
    let pic_raw = raw["al"]["picUrl"]
        .as_str()
        .or_else(|| raw["album"]["picUrl"].as_str())
        .or_else(|| raw["picUrl"].as_str())
        .unwrap_or("");
    let pic_url = normalize_cover_url(pic_raw, 240);

    let artists = raw["ar"]
        .as_array()
        .or_else(|| raw["artists"].as_array())
        .map(|arr| {
            arr.iter()
                .map(|a| Artist {
                    id: a["id"].as_i64().unwrap_or(0),
                    name: a["name"].as_str().unwrap_or("未知艺人").to_string(),
                    pic_url: None,
                })
                .collect()
        })
        .unwrap_or_default();

    Song {
        id: raw["id"].as_i64().unwrap_or(0),
        name: raw["name"].as_str().unwrap_or("未知歌曲").to_string(),
        ar: artists,
        al: Album {
            id: raw["al"]["id"]
                .as_i64()
                .or_else(|| raw["album"]["id"].as_i64())
                .unwrap_or(0),
            name: raw["al"]["name"]
                .as_str()
                .or_else(|| raw["album"]["name"].as_str())
                .unwrap_or("未知专辑")
                .to_string(),
            pic_url,
            ..Default::default()
        },
        dt: raw["dt"]
            .as_u64()
            .or_else(|| raw["duration"].as_u64())
            .unwrap_or(210_000),
    }
}

fn format_comment(c: &Value) -> SongComment {
    let avatar = normalize_cover_url(
        c["user"]["avatarUrl"]
            .as_str()
            .unwrap_or(DEFAULT_AVATAR_URL),
        80,
    );
    let time_ms = c["time"].as_i64().unwrap_or(0);
    let time_str = c["timeStr"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(|| {
            DateTime::from_timestamp_millis(time_ms)
                .map(|dt| dt.with_timezone(&Local).format("%Y-%m-%d").to_string())
                .unwrap_or_else(|| "刚刚".to_string())
        });

    let be_replied = c["beReplied"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|r| {
                    let content = r["content"].as_str()?.to_string();
                    Some(CommentReply {
                        user: CommentUser {
                            user_id: r["user"]["userId"].as_i64().unwrap_or(0),
                            nickname: r["user"]["nickname"]
                                .as_str()
                                .unwrap_or("云友")
                                .to_string(),
                            avatar_url: normalize_cover_url(
                                r["user"]["avatarUrl"]
                                    .as_str()
                                    .unwrap_or(DEFAULT_AVATAR_URL),
                                60,
                            ),
                            vip_type: 0,
                        },
                        content,
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    SongComment {
        id: c["commentId"]
            .as_i64()
            .or_else(|| c["id"].as_i64())
            .unwrap_or(0),
        content: c["content"].as_str().unwrap_or("").to_string(),
        time: time_ms,
        time_str,
        liked_count: c["likedCount"].as_i64().unwrap_or(0),
        liked: c["liked"].as_bool().unwrap_or(false),
        user: CommentUser {
            user_id: c["user"]["userId"].as_i64().unwrap_or(0),
            nickname: c["user"]["nickname"]
                .as_str()
                .unwrap_or("云音乐听友")
                .to_string(),
            avatar_url: avatar,
            vip_type: c["user"]["vipType"].as_i64().unwrap_or(0),
        },
        be_replied,
        ip_location: c["ipLocation"]["location"]
            .as_str()
            .unwrap_or("")
            .to_string(),
    }
}

pub fn parse_lyrics(lrc_str: &str, tlrc_str: &str) -> Vec<LyricLine> {
    if lrc_str.is_empty() {
        return Vec::new();
    }
    static TIME_RE: OnceLock<Regex> = OnceLock::new();
    let re = TIME_RE
        .get_or_init(|| Regex::new(r"\[(\d{1,3}):(\d{2})(?:\.(\d{1,3}))?\]").unwrap());

    let extract_ts = |line: &str| -> (Vec<i64>, String) {
        let mut ts_list = Vec::new();
        for cap in re.captures_iter(line) {
            let min: i64 = cap[1].parse().unwrap_or(0);
            let sec: i64 = cap[2].parse().unwrap_or(0);
            let ms: i64 = cap
                .get(3)
                .map(|m| {
                    let s = m.as_str();
                    let padded = format!("{:0<3}", s);
                    padded[..3].parse().unwrap_or(0)
                })
                .unwrap_or(0);
            let tenths = ((min * 60 + sec) * 1000 + ms + 50) / 100;
            ts_list.push(tenths);
        }
        let text = re.replace_all(line, "").trim().to_string();
        (ts_list, text)
    };

    let mut trans_map: HashMap<i64, String> = HashMap::new();
    if !tlrc_str.is_empty() {
        for line in tlrc_str.lines() {
            let (ts_list, text) = extract_ts(line);
            if !text.is_empty() {
                for ts in ts_list {
                    trans_map.insert(ts, text.clone());
                }
            }
        }
    }

    let mut result = Vec::new();
    for line in lrc_str.lines() {
        let (ts_list, text) = extract_ts(line);
        if !text.is_empty() {
            for ts in ts_list {
                let translation = trans_map
                    .get(&ts)
                    .or_else(|| trans_map.get(&(ts + 1)))
                    .or_else(|| trans_map.get(&(ts - 1)))
                    .cloned();
                result.push(LyricLine {
                    time: ts as f64 / 10.0,
                    text: text.clone(),
                    translation,
                });
            }
        }
    }
    result.sort_by(|a, b| a.time.total_cmp(&b.time));
    result
}

pub fn demo_songs() -> Vec<Song> {
    vec![
        Song {
            id: 1330348068,
            name: "起风了".into(),
            ar: vec![Artist { id: 12085562, name: "买辣椒也用券".into(), pic_url: None }],
            al: Album {
                id: 74715426,
                name: "起风了".into(),
                pic_url: "https://p2.music.126.net/diGAyEmpymX8G7JcnElncQ==/109951163699673355.jpg?param=200y200".into(),
                ..Default::default()
            },
            dt: 325_851,
        },
        Song {
            id: 186016,
            name: "晴天".into(),
            ar: vec![Artist { id: 6452, name: "周杰伦".into(), pic_url: None }],
            al: Album {
                id: 18896,
                name: "叶惠美".into(),
                pic_url: "https://p2.music.126.net/ZGffiDQZrGj5s_hnR1CNbg==/109951165566379710.jpg?param=200y200".into(),
                ..Default::default()
            },
            dt: 269_000,
        },
        Song {
            id: 1901371647,
            name: "孤勇者".into(),
            ar: vec![Artist { id: 2116, name: "陈奕迅".into(), pic_url: None }],
            al: Album {
                id: 137142551,
                name: "孤勇者".into(),
                pic_url: "https://p2.music.126.net/HXfXIIBCk5w96MiY1Wdsqw==/109951171836610847.jpg?param=200y200".into(),
                ..Default::default()
            },
            dt: 256_000,
        },
        Song {
            id: 347230,
            name: "海阔天空".into(),
            ar: vec![Artist { id: 11127, name: "Beyond".into(), pic_url: None }],
            al: Album {
                id: 34209,
                name: "海阔天空".into(),
                pic_url: "https://p1.music.126.net/iAwVf8ag_45csIUuh1wSZg==/109951168912558470.jpg?param=200y200".into(),
                ..Default::default()
            },
            dt: 324_000,
        },
    ]
}

fn fallback_playlists() -> Vec<Playlist> {
    vec![
        Playlist {
            id: 24381616,
            name: "「轻音乐」静谧流光·阅读与专注伴侣".into(),
            cover_img_url: "https://p1.music.126.net/diGAyEmpymX8G7JcnElncQ==/109951163699673355.jpg?param=240y240".into(),
            play_count: 1_250_000,
            track_count: 45,
            description: Some("慢节律的声音，陪你在繁杂日常中找回呼吸的节奏。".into()),
            ..Default::default()
        },
        Playlist {
            id: 19723756,
            name: "华语经典回顾：那一曲刻在青春里的回音".into(),
            cover_img_url: "https://p1.music.126.net/ZGffiDQZrGj5s_hnR1CNbg==/109951165566379710.jpg?param=240y240".into(),
            play_count: 3_680_000,
            track_count: 60,
            description: Some("周杰伦、陈奕迅、Beyond与经典老歌合辑。".into()),
            ..Default::default()
        },
    ]
}

pub fn zhangjie_classic_albums() -> Vec<Album> {
    vec![
        Album {
            id: 19298,
            name: "这，就是爱".into(),
            pic_url: "https://p1.music.126.net/Aqkw0xu6gS3Z9E_BhDy9Mg==/109951173981887486.jpg?param=240y240".into(),
            size: 35,
            publish_time: 1290355200000,
            company: "天娱传媒".into(),
            album_type: "录音室专辑".into(),
            ..Default::default()
        },
        Album {
            id: 19318,
            name: "明天过后".into(),
            pic_url: "https://p2.music.126.net/2sgebzI7I7UW7GATOOOfgw==/109951173981889406.jpg?param=240y240".into(),
            size: 10,
            publish_time: 1221408000000,
            company: "天娱传媒".into(),
            album_type: "录音室专辑".into(),
            ..Default::default()
        },
        Album {
            id: 73876792,
            name: "未·LIVE".into(),
            pic_url: "https://p2.music.126.net/KS0TddHKX8c3atG3CkmdUw==/109951166264542938.jpg?param=240y240".into(),
            size: 11,
            publish_time: 1543334400000,
            company: "行星文化Planet Culture".into(),
            album_type: "录音室专辑".into(),
            ..Default::default()
        },
        Album {
            id: 19322,
            name: "最美的太阳".into(),
            pic_url: "https://p2.music.126.net/2sgebzI7I7UW7GATOOOfgw==/109951173981889406.jpg?param=240y240".into(),
            size: 4,
            publish_time: 1198425600000,
            company: "天娱传媒".into(),
            album_type: "经典EP".into(),
            ..Default::default()
        },
        Album {
            id: 2643348,
            name: "爱，不解释".into(),
            pic_url: "https://p1.music.126.net/rCxrfi6icEMTDsCuKSblDA==/109951173982196016.jpg?param=240y240".into(),
            size: 9,
            publish_time: 1387468800007,
            company: "天娱传媒".into(),
            album_type: "录音室专辑".into(),
            ..Default::default()
        },
        Album {
            id: 19315,
            name: "穿越三部曲".into(),
            pic_url: "https://p2.music.126.net/B8DGifXOR2rWhYy292hhQg==/109951168894618221.jpg?param=240y240".into(),
            size: 14,
            publish_time: 1257091200007,
            company: "天娱传媒".into(),
            album_type: "录音室专辑".into(),
            ..Default::default()
        },
        Album {
            id: 131506388,
            name: "值得更好的".into(),
            pic_url: "https://p2.music.126.net/KS0TddHKX8c3atG3CkmdUw==/109951166264542938.jpg?param=240y240".into(),
            size: 10,
            publish_time: 1635177600000,
            company: "行星文化Planet Culture".into(),
            album_type: "录音室专辑".into(),
            ..Default::default()
        },
        Album {
            id: 92927312,
            name: "听！我们的歌".into(),
            pic_url: "https://p2.music.126.net/Y_9l-ydJzV693ev8bGo-nA==/109951165164760011.jpg?param=240y240".into(),
            size: 13,
            publish_time: 1595433600000,
            company: "行星文化Planet Culture".into(),
            album_type: "重唱精选集".into(),
            ..Default::default()
        },
        Album {
            id: 2643077,
            name: "One Chance 新歌+精选".into(),
            pic_url: "https://p2.music.126.net/XopvRBOkxM4ev0jFO0z6mw==/109951173981896742.jpg?param=240y240".into(),
            size: 23,
            publish_time: 1348848000007,
            company: "天娱传媒".into(),
            album_type: "精选集".into(),
            ..Default::default()
        },
        Album {
            id: 3275171,
            name: "拾 (十周年纪念大碟)".into(),
            pic_url: "https://p1.music.126.net/rCxrfi6icEMTDsCuKSblDA==/109951173982196016.jpg?param=240y240".into(),
            size: 14,
            publish_time: 1428508800000,
            company: "天娱传媒".into(),
            album_type: "录音室专辑".into(),
            ..Default::default()
        },
        Album {
            id: 94232990,
            name: "2019张杰未·LIVE巡回演唱会北京鸟巢站+上海站LIVE专辑".into(),
            pic_url: "https://p1.music.126.net/Uc2nXib0ql8FOvW2UGgq3Q==/109951166524231115.jpg?param=240y240".into(),
            size: 54,
            publish_time: 1634313600000,
            company: "行星文化Planet Culture".into(),
            album_type: "现场专辑".into(),
            ..Default::default()
        },
        Album {
            id: 75136958,
            name: "2018未·LIVE巡回演唱会鸟巢站LIVE专辑".into(),
            pic_url: "https://p1.music.126.net/Uc2nXib0ql8FOvW2UGgq3Q==/109951166524231115.jpg?param=240y240".into(),
            size: 29,
            publish_time: 1551628800000,
            company: "行星文化Planet Culture".into(),
            album_type: "现场专辑".into(),
            ..Default::default()
        },
        Album {
            id: 156843258,
            name: "外南街1982".into(),
            pic_url: "https://p1.music.126.net/Aqkw0xu6gS3Z9E_BhDy9Mg==/109951173981887486.jpg?param=240y240".into(),
            size: 9,
            publish_time: 1673884800000,
            company: "行星文化".into(),
            album_type: "录音室专辑".into(),
            ..Default::default()
        },
        Album {
            id: 190109820,
            name: "要得".into(),
            pic_url: "https://p2.music.126.net/KS0TddHKX8c3atG3CkmdUw==/109951166264542938.jpg?param=240y240".into(),
            size: 10,
            publish_time: 1713456000000,
            company: "行星文化".into(),
            album_type: "录音室专辑".into(),
            ..Default::default()
        },
        Album {
            id: 19290,
            name: "逆战".into(),
            pic_url: "https://p2.music.126.net/2IRQok06RyjTQOvPev3JtA==/18497084115905211.jpg?param=240y240".into(),
            size: 2,
            publish_time: 1332259200000,
            company: "天娱传媒".into(),
            album_type: "经典单曲".into(),
            ..Default::default()
        },
    ]
}

pub fn zhangjie_core_songs() -> Vec<Song> {
    let ar = || vec![Artist { id: 6472, name: "张杰".into(), pic_url: None }];
    vec![
        Song {
            id: 191060,
            name: "这，就是爱".into(),
            ar: ar(),
            al: Album {
                id: 19298,
                name: "这，就是爱".into(),
                pic_url: "https://p1.music.126.net/Aqkw0xu6gS3Z9E_BhDy9Mg==/109951173981887486.jpg?param=240y240".into(),
                ..Default::default()
            },
            dt: 294_556,
        },
        Song {
            id: 191248,
            name: "明天过后".into(),
            ar: ar(),
            al: Album {
                id: 19318,
                name: "明天过后".into(),
                pic_url: "https://p2.music.126.net/2sgebzI7I7UW7GATOOOfgw==/109951173981889406.jpg?param=240y240".into(),
                ..Default::default()
            },
            dt: 237_133,
        },
        Song {
            id: 1465225544,
            name: "天下".into(),
            ar: ar(),
            al: Album {
                id: 92927312,
                name: "听！我们的歌".into(),
                pic_url: "https://p2.music.126.net/Y_9l-ydJzV693ev8bGo-nA==/109951165164760011.jpg?param=240y240".into(),
                ..Default::default()
            },
            dt: 221_492,
        },
        Song {
            id: 1465225532,
            name: "逆战".into(),
            ar: ar(),
            al: Album {
                id: 92927312,
                name: "听！我们的歌".into(),
                pic_url: "https://p2.music.126.net/Y_9l-ydJzV693ev8bGo-nA==/109951165164760011.jpg?param=240y240".into(),
                ..Default::default()
            },
            dt: 230_158,
        },
        Song {
            id: 28059417,
            name: "他不懂".into(),
            ar: ar(),
            al: Album {
                id: 2643348,
                name: "爱，不解释".into(),
                pic_url: "https://p1.music.126.net/rCxrfi6icEMTDsCuKSblDA==/109951173982196016.jpg?param=240y240".into(),
                ..Default::default()
            },
            dt: 232_213,
        },
        Song {
            id: 191278,
            name: "最美的太阳".into(),
            ar: ar(),
            al: Album {
                id: 19322,
                name: "最美的太阳".into(),
                pic_url: "https://p2.music.126.net/2sgebzI7I7UW7GATOOOfgw==/109951173981889406.jpg?param=240y240".into(),
                ..Default::default()
            },
            dt: 257_693,
        },
        Song {
            id: 191179,
            name: "看月亮爬上来".into(),
            ar: ar(),
            al: Album {
                id: 19315,
                name: "穿越三部曲".into(),
                pic_url: "https://p2.music.126.net/B8DGifXOR2rWhYy292hhQg==/109951168894618221.jpg?param=240y240".into(),
                ..Default::default()
            },
            dt: 198_413,
        },
        Song {
            id: 1465225523,
            name: "勿忘心安".into(),
            ar: ar(),
            al: Album {
                id: 92927312,
                name: "听！我们的歌".into(),
                pic_url: "https://p2.music.126.net/Y_9l-ydJzV693ev8bGo-nA==/109951165164760011.jpg?param=240y240".into(),
                ..Default::default()
            },
            dt: 256_393,
        },
        Song {
            id: 34179901,
            name: "剑心".into(),
            ar: ar(),
            al: Album {
                id: 3275171,
                name: "拾".into(),
                pic_url: "https://p1.music.126.net/rCxrfi6icEMTDsCuKSblDA==/109951173982196016.jpg?param=240y240".into(),
                ..Default::default()
            },
            dt: 249_281,
        },
        Song {
            id: 27588760,
            name: "北斗星的爱".into(),
            ar: ar(),
            al: Album {
                id: 2643077,
                name: "One Chance 新歌+精选".into(),
                pic_url: "https://p2.music.126.net/XopvRBOkxM4ev0jFO0z6mw==/109951173981896742.jpg?param=240y240".into(),
                ..Default::default()
            },
            dt: 287_560,
        },
    ]
}

pub fn demo_comments() -> Vec<SongComment> {
    vec![
        SongComment {
            id: 1,
            content: "喜欢一首歌，往往不是因为它的旋律有多么动听，而是因为在这首歌的歌词里，听到了自己的影子。".into(),
            time: 0,
            time_str: "3天前".into(),
            liked_count: 68234,
            liked: false,
            user: CommentUser {
                user_id: 10001,
                nickname: "晚风吹行舟".into(),
                avatar_url: DEFAULT_AVATAR_URL.into(),
                vip_type: 11,
            },
            be_replied: Vec::new(),
            ip_location: "浙江".into(),
        },
        SongComment {
            id: 2,
            content: "戴上耳机，调大音量，整个世界的喧嚣都与我无关，只有此刻真实的自己与旋律慢下来相逢。".into(),
            time: 0,
            time_str: "2周前".into(),
            liked_count: 42190,
            liked: false,
            user: CommentUser {
                user_id: 10002,
                nickname: "林深时见鹿".into(),
                avatar_url: DEFAULT_AVATAR_URL.into(),
                vip_type: 0,
            },
            be_replied: Vec::new(),
            ip_location: "四川".into(),
        },
        SongComment {
            id: 3,
            content: "总有一首歌，会让你想起一个人，一段时光，或者曾经那个毫不犹豫奔向梦想的自己。".into(),
            time: 0,
            time_str: "1个月前".into(),
            liked_count: 29510,
            liked: false,
            user: CommentUser {
                user_id: 10003,
                nickname: "云端听雨".into(),
                avatar_url: DEFAULT_AVATAR_URL.into(),
                vip_type: 0,
            },
            be_replied: Vec::new(),
            ip_location: "北京".into(),
        },
    ]
}
