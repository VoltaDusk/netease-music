use crate::api::{
    AccountStatus, ApiActionOutcome, ApiClient, DEMO_COOKIE_TOKEN, demo_songs, zhangjie_core_songs,
};
use crate::audio::{AudioEngine, SPECTRUM_BARS, StreamShared, build_streaming_decoder};
use crate::images::{
    ImageCache, build_qr_render_image, build_rotated_circular_cover, fetch_and_decode_image,
};
use crate::models::{
    Album, ApiMode, CommentFilter, CommentsData, HotSearchItem, LoginTab, LyricLine, NavView,
    PlayMode, Playlist, QrStatus, QualityOption, SearchTab, Song, SongQuality, SpectrumMode,
    ToastType, UserProfile, VinylTab, XiaoMaFilter,
};
use crate::storage::{PersistedState, liked_id_set, load_state, save_state};
use crate::theme::{Theme, ThemeMode};
use crate::ui::desktop_lyrics::{
    DESKTOP_LYRICS_HEIGHT, DESKTOP_LYRICS_WIDTH, DesktopLyricsSnapshot, DesktopLyricsView,
    configure_desktop_lyrics_native_window, desktop_lyrics_palette,
    set_desktop_lyrics_window_visible,
};
use crate::ui::text_input::{TextInput, TextInputEvent};
use gpui::{
    App, Bounds, Context, Entity, FocusHandle, Focusable, Hsla, ImageId, KeyDownEvent, Pixels,
    Render, RenderImage, ScrollHandle, Subscription, Window, WindowBackgroundAppearance,
    WindowBounds, WindowHandle, WindowKind, WindowOptions, div, point, prelude::*, px, rgba, size,
    svg,
};
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone)]
pub struct NavEntry {
    pub view: NavView,
    pub playlist: Option<Playlist>,
    pub search: String,
}

pub struct CloudMusicApp {
    // Core services
    pub rt: Arc<tokio::runtime::Runtime>,
    pub api: ApiClient,
    pub audio: Arc<AudioEngine>,
    pub images: ImageCache,
    pub persisted: PersistedState,

    // Theme & focus
    pub theme: Theme,
    pub light_cover_theme: bool,
    pub cover_dominant_color: Option<Hsla>,
    pub theme_from: Theme,
    pub theme_target: Theme,
    pub theme_transition_progress: f32,
    pub root_focus: FocusHandle,
    pub main_scroll: ScrollHandle,
    pub lyrics_scroll: ScrollHandle,
    pub comments_scroll: ScrollHandle,
    pub queue_scroll: ScrollHandle,
    pub _subscriptions: Vec<Subscription>,

    // Navigation
    pub current_view: NavView,
    pub selected_playlist: Option<Playlist>,
    pub search_keyword: String,
    pub nav_history: Vec<NavEntry>,
    pub history_index: usize,

    // Playback state
    pub current_song: Option<Song>,
    pub playlist: Vec<Song>,
    pub current_index: usize,
    pub is_playing: bool,
    pub is_loading_audio: bool,
    pub current_time: f64,
    pub duration: f64,
    pub volume: f32,
    pub last_non_zero_volume: f32,
    pub is_muted: bool,
    pub play_mode: PlayMode,
    pub quality: SongQuality,
    pub actual_quality: SongQuality,
    pub current_bitrate: u64,
    pub available_qualities: Vec<QualityOption>,
    pub audio_load_seq: u64,
    pub active_audio_file: Option<PathBuf>,
    pub active_audio_stream: Option<Arc<StreamShared>>,

    // Lyrics & Comments
    pub lyrics: Vec<LyricLine>,
    pub current_lyric_index: usize,
    pub lyric_scroll_y: f32,
    pub lyric_focus_progress: f32,
    pub lyrics_manual_scroll_until: Option<Instant>,
    pub comment_count: usize,
    pub comments_song_id: Option<i64>,
    pub current_comments: CommentsData,
    pub is_loading_comments: bool,
    pub is_loading_more_comments: bool,
    pub comments_offset: usize,
    pub comment_filter: CommentFilter,

    // Vinyl & Spectrum
    pub is_vinyl_open: bool,
    pub vinyl_tab: VinylTab,
    pub vinyl_angle_deg: f32,
    pub vinyl_cover_cache_key: Option<(ImageId, i32)>,
    pub vinyl_cover_rotated: Option<Arc<RenderImage>>,
    pub spectrum_mode: SpectrumMode,
    pub spectrum_bars: [f32; SPECTRUM_BARS],
    pub spectrum_peaks: [f32; SPECTRUM_BARS],

    // Library
    pub history: Vec<Song>,
    pub liked_ids: HashSet<i64>,
    pub liked_songs: Vec<Song>,
    pub is_syncing_liked: bool,

    // User & Auth
    pub user_profile: Option<UserProfile>,
    pub cookie: String,
    pub user_playlists: Vec<Playlist>,
    pub is_login_open: bool,
    pub login_tab: LoginTab,
    pub qr_key: String,
    pub qr_image: Option<Arc<RenderImage>>,
    pub qr_status: QrStatus,
    pub qr_status_text: String,
    pub qr_poll_seq: u64,
    pub cookie_input: Entity<TextInput>,
    pub is_verifying_cookie: bool,
    pub cookie_error: String,
    pub session_expired_notice: Option<String>,
    pub is_checking_session: bool,
    pub last_session_check: Instant,

    // Settings
    pub is_settings_open: bool,
    pub api_mode: ApiMode,
    pub api_url_input: Entity<TextInput>,
    pub test_status: &'static str, // "idle" | "testing" | "success" | "error"
    pub test_message: String,

    // Popovers & Drawers
    pub is_queue_open: bool,
    pub is_quality_menu_open: bool,
    pub is_volume_open: bool,
    pub is_hot_search_open: bool,
    pub is_account_menu_open: bool,

    // Desktop Lyrics Window
    pub is_desktop_lyrics_open: bool,
    pub desktop_lyrics_locked: bool,
    pub desktop_lyrics_font_size: f32,
    pub desktop_lyrics_scheme: u8,
    pub desktop_lyrics_backdrop: bool,
    pub desktop_lyrics_last_progress: f32,
    pub desktop_lyrics_window: Option<WindowHandle<DesktopLyricsView>>,
    pub desktop_lyrics_state: Arc<Mutex<DesktopLyricsSnapshot>>,

    // Interactive slider & popover trigger bounds & drag state
    pub progress_bounds: Rc<Cell<Bounds<Pixels>>>,
    pub is_dragging_progress: bool,
    pub drag_progress_ratio: f64,
    pub volume_bounds: Rc<Cell<Bounds<Pixels>>>,
    pub is_dragging_volume: bool,
    pub quality_btn_bounds: Rc<Cell<Bounds<Pixels>>>,
    pub volume_btn_bounds: Rc<Cell<Bounds<Pixels>>>,
    pub queue_btn_bounds: Rc<Cell<Bounds<Pixels>>>,
    pub sidebar_search_bounds: Rc<Cell<Bounds<Pixels>>>,
    pub account_btn_bounds: Rc<Cell<Bounds<Pixels>>>,

    // Sidebar / Search / XiaoMa inputs
    pub sidebar_search_input: Entity<TextInput>,
    pub search_page_input: Entity<TextInput>,
    pub xiaoma_filter_input: Entity<TextInput>,

    // View data: Discover
    pub discover_playlists: Vec<Playlist>,
    pub discover_newsongs: Vec<Song>,
    pub discover_toplists: Vec<Playlist>,
    pub discover_chart_tracks: HashMap<i64, Vec<Song>>,
    pub is_loading_discover: bool,
    pub hot_keywords: Vec<HotSearchItem>,

    // View data: Toplist
    pub all_toplists: Vec<Playlist>,
    pub is_loading_toplist: bool,

    // View data: XiaoMa (Zhang Jie)
    pub xiaoma_albums: Vec<Album>,
    pub is_loading_xiaoma: bool,
    pub xiaoma_filter: XiaoMaFilter,
    pub xiaoma_search_text: String,
    pub xiaoma_visible_limit: usize,

    // View data: Playlist detail
    pub detail_playlist: Option<Playlist>,
    pub detail_tracks: Vec<Song>,
    pub is_loading_detail: bool,
    pub detail_load_seq: u64,
    pub tracklist_visible_limit: usize,

    // View data: Search
    pub search_tab: SearchTab,
    pub search_songs: Vec<Song>,
    pub search_playlists: Vec<Playlist>,
    pub is_loading_search: bool,
    pub search_seq: u64,

    // Toast notification
    pub toast_message: String,
    pub toast_type: ToastType,
    pub toast_until: Option<Instant>,
}

impl Focusable for CloudMusicApp {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.root_focus.clone()
    }
}

impl CloudMusicApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Clean up any stale temporary audio spool files from prior runs
        if let Ok(entries) = std::fs::read_dir(std::env::temp_dir()) {
            for entry in entries.flatten() {
                if let Some(name) = entry.file_name().to_str() {
                    if name.starts_with("cloudmusic-gpui-track-") && name.ends_with(".audio") {
                        let _ = std::fs::remove_file(entry.path());
                    }
                }
            }
        }

        let persisted = load_state();
        let theme = Theme::from_mode(persisted.theme);

        let rt = Arc::new(
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .max_blocking_threads(8)
                .enable_all()
                .build()
                .expect("Failed to create tokio runtime"),
        );

        let api = ApiClient::new(
            persisted.api_mode,
            persisted.api_base_url.clone(),
            persisted.device_id.clone(),
            persisted.cookie.clone(),
        );

        let initial_vol = persisted.volume.clamp(0.0, 1.0);
        let audio = Arc::new(AudioEngine::new(initial_vol));

        let sidebar_search_input =
            cx.new(|cx| TextInput::new("搜索歌曲、艺人、歌单", true, 32.0, theme, cx));
        let search_page_input =
            cx.new(|cx| TextInput::new("搜索歌曲、艺人、专辑、歌单", true, 40.0, theme, cx));
        let xiaoma_filter_input =
            cx.new(|cx| TextInput::new("筛选专辑或年份...", true, 36.0, theme, cx));
        let cookie_input = cx.new(|cx| {
            TextInput::new("粘贴 MUSIC_U=... 或完整 Cookie 字符串", false, 40.0, theme, cx)
        });
        let api_url_val = persisted.api_base_url.clone();
        let api_url_input = cx.new(|cx| {
            let mut input = TextInput::new("http://localhost:3000", false, 36.0, theme, cx);
            input.set_value(api_url_val, cx);
            input
        });

        let mut subs = Vec::new();

        subs.push(cx.subscribe(
            &sidebar_search_input,
            |this, _entity, event: &TextInputEvent, cx| match event {
                TextInputEvent::Focus => {
                    this.is_quality_menu_open = false;
                    this.is_volume_open = false;
                    this.is_account_menu_open = false;
                    this.is_hot_search_open = true;
                    cx.notify();
                }
                TextInputEvent::Submit(val) => {
                    let kw = val.trim().to_string();
                    if !kw.is_empty() {
                        this.is_hot_search_open = false;
                        this.trigger_search(kw, cx);
                    }
                }
                TextInputEvent::Change(val) => {
                    if !val.trim().is_empty() && this.is_hot_search_open {
                        this.is_hot_search_open = false;
                        cx.notify();
                    }
                }
            },
        ));

        subs.push(cx.subscribe(
            &search_page_input,
            |this, _entity, event: &TextInputEvent, cx| match event {
                TextInputEvent::Focus => {
                    this.close_popovers();
                    cx.notify();
                }
                TextInputEvent::Submit(val) => {
                    let kw = val.trim().to_string();
                    if !kw.is_empty() {
                        this.execute_search(kw, cx);
                    }
                }
                TextInputEvent::Change(_) => {}
            },
        ));

        subs.push(cx.subscribe(
            &xiaoma_filter_input,
            |this, _entity, event: &TextInputEvent, cx| match event {
                TextInputEvent::Focus => {
                    this.close_popovers();
                    cx.notify();
                }
                TextInputEvent::Change(val) => {
                    this.xiaoma_search_text = val.clone();
                    cx.notify();
                }
                TextInputEvent::Submit(_) => {}
            },
        ));

        subs.push(cx.subscribe(
            &cookie_input,
            |this, _entity, event: &TextInputEvent, cx| match event {
                TextInputEvent::Focus => {
                    this.close_popovers();
                }
                TextInputEvent::Submit(_) => {
                    this.handle_cookie_login(cx);
                }
                TextInputEvent::Change(_) => {}
            },
        ));

        subs.push(cx.subscribe(
            &api_url_input,
            |this, _entity, event: &TextInputEvent, _cx| {
                if let TextInputEvent::Focus = event {
                    this.close_popovers();
                }
            },
        ));

        let root_focus = cx.focus_handle();
        root_focus.focus(window);

        let liked_ids = liked_id_set(&persisted.liked_ids);
        let liked_songs = persisted.liked_songs.clone();
        let history = persisted.history.clone();
        let user_profile = persisted.user_profile.clone();
        let cookie = persisted.cookie.clone();
        let quality = persisted.quality;
        let api_mode = persisted.api_mode;
        let spectrum_mode = persisted.spectrum_mode;
        let light_cover_theme = persisted.light_cover_theme;
        let restore_desktop_lyrics = persisted.desktop_lyrics_enabled;
        let desktop_lyrics_locked = persisted.desktop_lyrics_locked;
        let desktop_lyrics_font_size = persisted.desktop_lyrics_font_size;
        let desktop_lyrics_scheme = persisted.desktop_lyrics_scheme % 4;
        let desktop_lyrics_backdrop = persisted.desktop_lyrics_backdrop;
        let desktop_lyrics_state = Arc::new(Mutex::new(DesktopLyricsSnapshot {
            visible: false,
            locked: desktop_lyrics_locked,
            font_size: desktop_lyrics_font_size,
            scheme: desktop_lyrics_scheme,
            backdrop: desktop_lyrics_backdrop,
            accent: theme.accent,
            origin: persisted.desktop_lyrics_origin,
            ..Default::default()
        }));

        let mut app = Self {
            rt,
            api,
            audio,
            images: ImageCache::new(),
            persisted,
            theme,
            light_cover_theme,
            cover_dominant_color: None,
            theme_from: theme,
            theme_target: theme,
            theme_transition_progress: 1.0,
            root_focus,
            main_scroll: ScrollHandle::new(),
            lyrics_scroll: ScrollHandle::new(),
            comments_scroll: ScrollHandle::new(),
            queue_scroll: ScrollHandle::new(),
            _subscriptions: subs,
            current_view: NavView::Discover,
            selected_playlist: None,
            search_keyword: String::new(),
            nav_history: vec![NavEntry {
                view: NavView::Discover,
                playlist: None,
                search: String::new(),
            }],
            history_index: 0,
            current_song: None,
            playlist: demo_songs(),
            current_index: 0,
            is_playing: false,
            is_loading_audio: false,
            current_time: 0.0,
            duration: 0.0,
            volume: initial_vol,
            last_non_zero_volume: initial_vol.max(0.15),
            is_muted: initial_vol <= 0.0,
            play_mode: PlayMode::Sequence,
            quality,
            actual_quality: quality,
            current_bitrate: 0,
            available_qualities: QualityOption::defaults(),
            audio_load_seq: 0,
            active_audio_file: None,
            active_audio_stream: None,
            lyrics: Vec::new(),
            current_lyric_index: 0,
            lyric_scroll_y: 0.0,
            lyric_focus_progress: 1.0,
            lyrics_manual_scroll_until: None,
            comment_count: 0,
            comments_song_id: None,
            current_comments: CommentsData::default(),
            is_loading_comments: false,
            is_loading_more_comments: false,
            comments_offset: 30,
            comment_filter: CommentFilter::All,
            is_vinyl_open: false,
            vinyl_tab: VinylTab::Lyrics,
            vinyl_angle_deg: 0.0,
            vinyl_cover_cache_key: None,
            vinyl_cover_rotated: None,
            spectrum_mode,
            spectrum_bars: [0.0; SPECTRUM_BARS],
            spectrum_peaks: [0.0; SPECTRUM_BARS],
            history,
            liked_ids,
            liked_songs,
            is_syncing_liked: false,
            user_profile,
            cookie,
            user_playlists: Vec::new(),
            is_login_open: false,
            login_tab: LoginTab::Qr,
            qr_key: String::new(),
            qr_image: None,
            qr_status: QrStatus::Loading,
            qr_status_text: "正在生成登录二维码...".into(),
            qr_poll_seq: 0,
            cookie_input,
            is_verifying_cookie: false,
            cookie_error: String::new(),
            session_expired_notice: None,
            is_checking_session: false,
            last_session_check: Instant::now(),
            is_settings_open: false,
            api_mode,
            api_url_input,
            test_status: "idle",
            test_message: String::new(),
            is_queue_open: false,
            is_quality_menu_open: false,
            is_volume_open: false,
            is_hot_search_open: false,
            is_account_menu_open: false,
            is_desktop_lyrics_open: false,
            desktop_lyrics_locked,
            desktop_lyrics_font_size,
            desktop_lyrics_scheme,
            desktop_lyrics_backdrop,
            desktop_lyrics_last_progress: 0.0,
            desktop_lyrics_window: None,
            desktop_lyrics_state,
            progress_bounds: Rc::new(Cell::new(Bounds::default())),
            is_dragging_progress: false,
            drag_progress_ratio: 0.0,
            volume_bounds: Rc::new(Cell::new(Bounds::default())),
            is_dragging_volume: false,
            quality_btn_bounds: Rc::new(Cell::new(Bounds::default())),
            volume_btn_bounds: Rc::new(Cell::new(Bounds::default())),
            queue_btn_bounds: Rc::new(Cell::new(Bounds::default())),
            sidebar_search_bounds: Rc::new(Cell::new(Bounds::default())),
            account_btn_bounds: Rc::new(Cell::new(Bounds::default())),
            sidebar_search_input,
            search_page_input,
            xiaoma_filter_input,
            discover_playlists: Vec::new(),
            discover_newsongs: demo_songs(),
            discover_toplists: Vec::new(),
            discover_chart_tracks: HashMap::new(),
            is_loading_discover: true,
            hot_keywords: Vec::new(),
            all_toplists: Vec::new(),
            is_loading_toplist: false,
            xiaoma_albums: Vec::new(),
            is_loading_xiaoma: false,
            xiaoma_filter: XiaoMaFilter::All,
            xiaoma_search_text: String::new(),
            xiaoma_visible_limit: 40,
            detail_playlist: None,
            detail_tracks: Vec::new(),
            is_loading_detail: false,
            detail_load_seq: 0,
            tracklist_visible_limit: 60,
            search_tab: SearchTab::Songs,
            search_songs: Vec::new(),
            search_playlists: Vec::new(),
            is_loading_search: false,
            search_seq: 0,
            toast_message: String::new(),
            toast_type: ToastType::Info,
            toast_until: None,
        };

        app.load_initial_data(cx);
        app.start_playback_ticker(cx);
        if restore_desktop_lyrics {
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(80))
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if app.persisted.desktop_lyrics_enabled && !app.is_desktop_lyrics_open {
                        app.open_desktop_lyrics(cx);
                    }
                });
            })
            .detach();
        }
        app
    }

    pub fn persist(&mut self) {
        self.persisted.theme = self.theme.mode;
        self.persisted.light_cover_theme = self.light_cover_theme;
        self.persisted.volume = self.volume;
        self.persisted.quality = self.quality;
        self.persisted.api_mode = self.api_mode;
        self.persisted.spectrum_mode = self.spectrum_mode;
        self.persisted.user_profile = self.user_profile.clone();
        self.persisted.cookie = self.cookie.clone();
        self.persisted.liked_ids = self.liked_ids.iter().copied().collect();
        self.persisted.liked_songs = self.liked_songs.clone();
        self.persisted.history = self.history.clone();
        self.persisted.desktop_lyrics_enabled = self.is_desktop_lyrics_open;
        self.persisted.desktop_lyrics_locked = self.desktop_lyrics_locked;
        self.persisted.desktop_lyrics_font_size = self.desktop_lyrics_font_size;
        self.persisted.desktop_lyrics_scheme = self.desktop_lyrics_scheme;
        self.persisted.desktop_lyrics_backdrop = self.desktop_lyrics_backdrop;
        if let Ok(guard) = self.desktop_lyrics_state.lock() {
            if let Some(pos) = guard.origin {
                self.persisted.desktop_lyrics_origin = Some(pos);
            }
        }
        save_state(&self.persisted);
    }

    pub fn show_toast(&mut self, msg: impl Into<String>, kind: ToastType, duration_ms: u64, cx: &mut Context<Self>) {
        self.toast_message = msg.into();
        self.toast_type = kind;
        self.toast_until = Some(Instant::now() + Duration::from_millis(duration_ms));
        cx.notify();
    }

    pub fn image_for(&mut self, url: &str, cx: &mut Context<Self>) -> Arc<RenderImage> {
        if let Some(img) = self.images.get(url) {
            return img;
        }
        if self.images.should_fetch(url) {
            let http = self.api.http().clone();
            let sem = self.images.semaphore.clone();
            let rt = self.rt.clone();
            let url_owned = url.to_string();
            cx.spawn(async move |this, cx| {
                let (tx, rx) = tokio::sync::oneshot::channel();
                let u = url_owned.clone();
                rt.spawn(async move {
                    let img = fetch_and_decode_image(&http, sem, &u).await;
                    let _ = tx.send(img);
                });
                if let Ok(img) = rx.await {
                    let _ = this.update(cx, |app, cx| {
                        let fetched_url = url_owned.clone();
                        if app.images.insert(url_owned, img) {
                            let is_current_cover = app
                                .current_song
                                .as_ref()
                                .map(|s| s.al.pic_url.as_str() == fetched_url.as_str())
                                .unwrap_or(false);
                            if is_current_cover {
                                let dom = app.images.dominant_color(&fetched_url);
                                app.update_cover_dominant_color(dom, cx);
                            }
                            cx.notify();
                        }
                    });
                }
            })
            .detach();
        }
        self.images.fallback()
    }

    /// Returns a clockwise-rotated, anti-aliased circular cover image for the vinyl platter.
    /// Drops the previous rotated frame immediately from GPUI's DirectX atlas so VRAM stays bounded.
    pub fn vinyl_cover_image(
        &mut self,
        cover_url: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Arc<RenderImage> {
        let base = self.image_for(cover_url, cx);
        let quantized_angle = (self.vinyl_angle_deg * 2.0).round() as i32;
        let cache_key = (base.id, quantized_angle);

        if self.vinyl_cover_cache_key == Some(cache_key) {
            if let Some(cached) = &self.vinyl_cover_rotated {
                return cached.clone();
            }
        }

        if let Some(rotated) = build_rotated_circular_cover(&base, self.vinyl_angle_deg, 128) {
            if let Some(old) = self.vinyl_cover_rotated.replace(rotated.clone()) {
                let _ = window.drop_image(old);
            }
            self.vinyl_cover_cache_key = Some(cache_key);
            return rotated;
        }
        base
    }

    fn start_playback_ticker(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let mut last = Instant::now();
            loop {
                let sleep_ms = this
                    .read_with(cx, |app, _| {
                        if app.has_active_theme_transition() {
                            33
                        } else if app.is_vinyl_open && (app.is_playing || app.has_active_vinyl_animation()) {
                            50
                        } else if app.is_playing && app.is_desktop_lyrics_open {
                            75
                        } else if app.is_playing {
                            500
                        } else if app.toast_until.is_some() {
                            250
                        } else {
                            600
                        }
                    })
                    .unwrap_or(500);

                cx.background_executor()
                    .timer(Duration::from_millis(sleep_ms))
                    .await;

                let now = Instant::now();
                let dt_ms = now.duration_since(last).as_secs_f32() * 1000.0;
                last = now;

                let res = this.update(cx, |app, cx| {
                    let mut changed = false;

                    // Step smooth light-mode cover theme transition
                    if app.step_theme_transition(dt_ms, cx) {
                        changed = true;
                    }

                    // Expire toast
                    if let Some(until) = app.toast_until {
                        if Instant::now() >= until {
                            app.toast_message.clear();
                            app.toast_until = None;
                            changed = true;
                        }
                    }

                    // Monitor auth session expiration / account drop signals
                    if app.api.take_auth_expired() {
                        if app.user_profile.is_some() && !app.is_demo_account() {
                            app.handle_session_expired(
                                "登录状态已过期或账号已掉线，请重新登录",
                                cx,
                            );
                            changed = true;
                        }
                    } else {
                        let suspect = app.api.take_auth_suspect();
                        if app.user_profile.is_some()
                            && !app.is_demo_account()
                            && !app.is_checking_session
                        {
                            let elapsed = app.last_session_check.elapsed();
                            if (suspect && elapsed >= Duration::from_secs(15))
                                || elapsed >= Duration::from_secs(180)
                            {
                                app.verify_session_alive(false, cx);
                            }
                        }
                    }

                    // Update playback clock, vinyl angle, spectrum, lyric highlight, and auto-next
                    if app.is_playing {
                        if !app.is_dragging_progress {
                            let pos = app.audio.position_secs();
                            let prev_sec = app.current_time as u64;
                            let next_sec = pos as u64;
                            let min_delta = if app.is_vinyl_open || app.is_desktop_lyrics_open {
                                0.05
                            } else {
                                0.45
                            };
                            if (pos - app.current_time).abs() > min_delta || next_sec != prev_sec {
                                let prev_lyric_idx = app.current_lyric_index;
                                app.current_time = pos;
                                app.update_lyric_index(pos);
                                if app.is_desktop_lyrics_open {
                                    let prog = app.compute_desktop_lyric_progress(pos);
                                    if app.current_lyric_index != prev_lyric_idx
                                        || (prog - app.desktop_lyrics_last_progress).abs() >= 0.012
                                    {
                                        app.desktop_lyrics_last_progress = prog;
                                        app.notify_desktop_lyrics(cx);
                                    }
                                }
                                if app.is_vinyl_open || next_sec != prev_sec {
                                    changed = true;
                                }
                            }
                        }

                        if app.is_vinyl_open {
                            app.vinyl_angle_deg = (app.vinyl_angle_deg + dt_ms * 0.018) % 360.0;
                            let (bars, peaks) = app.audio.sample_spectrum(dt_ms);
                            app.spectrum_bars = bars;
                            app.spectrum_peaks = peaks;
                            let _ = app.step_lyric_animation(dt_ms);
                            changed = true;
                        }

                        if app.audio.has_finished() {
                            app.handle_track_ended(cx);
                            changed = true;
                        }
                    } else if app.is_vinyl_open {
                        // Decay spectrum bars smoothly to zero when paused, then stop redrawing
                        let has_energy = app.spectrum_bars.iter().any(|&v| v > 0.005);
                        if has_energy {
                            let (bars, peaks) = app.audio.sample_spectrum(dt_ms);
                            app.spectrum_bars = bars;
                            app.spectrum_peaks = peaks;
                            changed = true;
                        }
                        if app.step_lyric_animation(dt_ms) {
                            changed = true;
                        }
                    }

                    if changed {
                        cx.notify();
                    }
                });

                if res.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    fn load_initial_data(&mut self, cx: &mut Context<Self>) {
        // Load Discover data + Hot search
        let api = self.api.clone();
        let rt = self.rt.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            rt.spawn(async move {
                let (playlists, newsongs, toplists, hot) = tokio::join!(
                    api.get_personalized_playlists(8),
                    api.get_personalized_newsongs(8),
                    api.get_toplist(),
                    api.get_hot_search(),
                );
                let top4: Vec<Playlist> = toplists.iter().take(4).cloned().collect();
                let mut chart_tracks = HashMap::new();
                for chart in &top4 {
                    let (_, tracks) = api.get_playlist_detail(chart.id, 3).await;
                    chart_tracks.insert(chart.id, tracks.into_iter().take(3).collect());
                }
                let _ = tx.send((playlists, newsongs, top4, toplists, chart_tracks, hot));
            });

            if let Ok((playlists, newsongs, top4, all_toplists, chart_tracks, hot)) = rx.await {
                let _ = this.update(cx, |app, cx| {
                    app.discover_playlists = playlists;
                    app.discover_newsongs = newsongs;
                    app.discover_toplists = top4;
                    app.all_toplists = all_toplists;
                    app.discover_chart_tracks = chart_tracks;
                    app.hot_keywords = hot;
                    app.is_loading_discover = false;
                    cx.notify();
                });
            }
        })
        .detach();

        // Verify persisted login session & sync liked songs on startup
        if self.user_profile.is_some() {
            if self.is_demo_account() {
                // Demo account needs no cloud verification
            } else {
                self.verify_session_alive(true, cx);
            }
        }
    }

    fn apply_theme_to_inputs(&mut self, cx: &mut Context<Self>) {
        let t = self.theme;
        self.sidebar_search_input.update(cx, |i, cx| i.set_theme(t, cx));
        self.search_page_input.update(cx, |i, cx| i.set_theme(t, cx));
        self.xiaoma_filter_input.update(cx, |i, cx| i.set_theme(t, cx));
        self.cookie_input.update(cx, |i, cx| i.set_theme(t, cx));
        self.api_url_input.update(cx, |i, cx| i.set_theme(t, cx));
    }

    pub fn has_active_theme_transition(&self) -> bool {
        self.theme_transition_progress < 0.999
    }

    fn step_theme_transition(&mut self, dt_ms: f32, cx: &mut Context<Self>) -> bool {
        if !self.has_active_theme_transition() {
            return false;
        }
        let duration_ms = 360.0_f32;
        self.theme_transition_progress =
            (self.theme_transition_progress + dt_ms.clamp(1.0, 100.0) / duration_ms).min(1.0);
        let p = self.theme_transition_progress;
        let ease = 1.0 - (1.0 - p).powi(3);
        self.theme = Theme::lerp(self.theme_from, self.theme_target, ease);
        if p >= 1.0 {
            self.theme = self.theme_target;
            self.theme_from = self.theme_target;
            self.apply_theme_to_inputs(cx);
        }
        true
    }

    fn refresh_theme(&mut self, animate: bool, cx: &mut Context<Self>) {
        let target = Theme::for_mode(
            self.theme.mode,
            self.cover_dominant_color,
            self.light_cover_theme,
        );
        if animate && self.theme.mode == ThemeMode::Light && target.mode == ThemeMode::Light {
            self.theme_from = self.theme;
            self.theme_target = target;
            self.theme_transition_progress = 0.0;
        } else {
            self.theme = target;
            self.theme_from = target;
            self.theme_target = target;
            self.theme_transition_progress = 1.0;
            self.apply_theme_to_inputs(cx);
        }
        cx.notify();
    }

    fn update_cover_dominant_color(&mut self, color: Option<Hsla>, cx: &mut Context<Self>) {
        self.cover_dominant_color = color;
        if self.theme.mode == ThemeMode::Light && self.light_cover_theme {
            self.refresh_theme(true, cx);
        }
    }

    fn sync_cover_theme(&mut self, cx: &mut Context<Self>) {
        let cover_url = self
            .current_song
            .as_ref()
            .map(|s| s.al.pic_url.clone())
            .unwrap_or_default();
        if cover_url.is_empty() {
            self.update_cover_dominant_color(None, cx);
            return;
        }
        if let Some(dom) = self.images.dominant_color(&cover_url) {
            self.update_cover_dominant_color(Some(dom), cx);
        } else if self.images.get(&cover_url).is_some() {
            // Image is cached and was analyzed as monochrome/neutral
            self.update_cover_dominant_color(None, cx);
        } else {
            // Trigger cover fetch so theme adapts as soon as the cover arrives
            let _ = self.image_for(&cover_url, cx);
        }
    }

    pub fn set_light_cover_theme(&mut self, enabled: bool, cx: &mut Context<Self>) {
        if self.light_cover_theme == enabled {
            return;
        }
        self.light_cover_theme = enabled;
        self.persist();
        if self.theme.mode == ThemeMode::Light {
            if enabled {
                self.sync_cover_theme(cx);
            }
            self.refresh_theme(true, cx);
        } else {
            cx.notify();
        }
    }

    pub fn set_theme_mode(&mut self, mode: ThemeMode, cx: &mut Context<Self>) {
        self.theme.mode = mode;
        if mode == ThemeMode::Light && self.light_cover_theme {
            let cover_url = self
                .current_song
                .as_ref()
                .map(|s| s.al.pic_url.clone())
                .unwrap_or_default();
            if !cover_url.is_empty() {
                if let Some(dom) = self.images.dominant_color(&cover_url) {
                    self.cover_dominant_color = Some(dom);
                } else if self.images.get(&cover_url).is_some() {
                    self.cover_dominant_color = None;
                } else {
                    let _ = self.image_for(&cover_url, cx);
                }
            }
        }
        let target = Theme::for_mode(mode, self.cover_dominant_color, self.light_cover_theme);
        self.theme = target;
        self.theme_from = target;
        self.theme_target = target;
        self.theme_transition_progress = 1.0;
        self.apply_theme_to_inputs(cx);
        self.persist();
        self.notify_desktop_lyrics(cx);
        cx.notify();
    }

    pub fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        let next = match self.theme.mode {
            ThemeMode::Dark => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::Dark,
        };
        self.set_theme_mode(next, cx);
    }

    pub fn close_popovers(&mut self) {
        self.is_quality_menu_open = false;
        self.is_volume_open = false;
        self.is_hot_search_open = false;
        self.is_account_menu_open = false;
    }

    // ==================== Navigation ====================

    pub fn can_go_back(&self) -> bool {
        self.history_index > 0
    }

    pub fn can_go_forward(&self) -> bool {
        self.history_index + 1 < self.nav_history.len()
    }

    pub fn navigate_to(
        &mut self,
        view: NavView,
        playlist: Option<Playlist>,
        search: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.close_popovers();
        if view == self.current_view && playlist.is_none() && search.is_none() {
            return;
        }
        self.current_view = view;
        if let Some(pl) = playlist {
            self.selected_playlist = Some(pl.clone());
            self.load_playlist_detail(pl, cx);
        }
        if let Some(kw) = search {
            self.search_keyword = kw.clone();
            self.search_page_input.update(cx, |i, cx| i.set_value(kw.clone(), cx));
            self.execute_search(kw, cx);
        }

        self.nav_history.truncate(self.history_index + 1);
        self.nav_history.push(NavEntry {
            view,
            playlist: self.selected_playlist.clone(),
            search: self.search_keyword.clone(),
        });
        if self.nav_history.len() > 30 {
            let drain = self.nav_history.len() - 30;
            self.nav_history.drain(0..drain);
        }
        self.history_index = self.nav_history.len() - 1;
        self.tracklist_visible_limit = 60;
        self.xiaoma_visible_limit = 40;
        self.main_scroll.set_offset(gpui::point(px(0.0), px(0.0)));

        if view == NavView::Toplist && self.all_toplists.is_empty() {
            self.load_toplists(cx);
        } else if view == NavView::XiaoMa && self.xiaoma_albums.is_empty() {
            self.load_xiaoma_albums(cx);
        }
        cx.notify();
    }

    pub fn go_back(&mut self, cx: &mut Context<Self>) {
        if self.can_go_back() {
            self.history_index -= 1;
            let entry = self.nav_history[self.history_index].clone();
            self.current_view = entry.view;
            self.selected_playlist = entry.playlist.clone();
            self.search_keyword = entry.search;
            if entry.view == NavView::PlaylistDetail {
                if let Some(pl) = entry.playlist {
                    self.load_playlist_detail(pl, cx);
                }
            }
            self.main_scroll.set_offset(gpui::point(px(0.0), px(0.0)));
            cx.notify();
        }
    }

    pub fn go_forward(&mut self, cx: &mut Context<Self>) {
        if self.can_go_forward() {
            self.history_index += 1;
            let entry = self.nav_history[self.history_index].clone();
            self.current_view = entry.view;
            self.selected_playlist = entry.playlist.clone();
            self.search_keyword = entry.search;
            if entry.view == NavView::PlaylistDetail {
                if let Some(pl) = entry.playlist {
                    self.load_playlist_detail(pl, cx);
                }
            }
            self.main_scroll.set_offset(gpui::point(px(0.0), px(0.0)));
            cx.notify();
        }
    }

    pub fn trigger_search(&mut self, keyword: String, cx: &mut Context<Self>) {
        self.sidebar_search_input
            .update(cx, |i, cx| i.set_value(keyword.clone(), cx));
        self.navigate_to(NavView::Search, None, Some(keyword), cx);
    }

    // ==================== Data Fetchers ====================

    pub fn load_toplists(&mut self, cx: &mut Context<Self>) {
        self.is_loading_toplist = true;
        let api = self.api.clone();
        let rt = self.rt.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            rt.spawn(async move {
                let _ = tx.send(api.get_toplist().await);
            });
            if let Ok(list) = rx.await {
                let _ = this.update(cx, |app, cx| {
                    app.all_toplists = list;
                    app.is_loading_toplist = false;
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn load_xiaoma_albums(&mut self, cx: &mut Context<Self>) {
        self.is_loading_xiaoma = true;
        let api = self.api.clone();
        let rt = self.rt.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            rt.spawn(async move {
                let _ = tx.send(api.get_artist_albums(6472, 120).await);
            });
            if let Ok(albums) = rx.await {
                let _ = this.update(cx, |app, cx| {
                    app.xiaoma_albums = albums;
                    app.is_loading_xiaoma = false;
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn load_playlist_detail(&mut self, pl: Playlist, cx: &mut Context<Self>) {
        self.detail_load_seq += 1;
        let seq = self.detail_load_seq;
        self.detail_playlist = Some(pl.clone());
        self.detail_tracks.clear();

        if let Some(tracks) = pl.tracks.clone().filter(|t| !t.is_empty()) {
            self.detail_tracks = tracks;
            self.is_loading_detail = false;
            cx.notify();
            return;
        }

        self.is_loading_detail = true;
        let api = self.api.clone();
        let rt = self.rt.clone();
        let id = pl.id;
        let is_album = pl.is_album;
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            rt.spawn(async move {
                let res = if is_album {
                    api.get_album_detail(id).await
                } else {
                    api.get_playlist_detail(id, 1000).await
                };
                let _ = tx.send(res);
            });
            if let Ok((full_pl, tracks)) = rx.await {
                let _ = this.update(cx, |app, cx| {
                    if app.detail_load_seq == seq {
                        app.detail_playlist = Some(full_pl);
                        app.detail_tracks = tracks;
                        app.is_loading_detail = false;
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }

    pub fn play_playlist_immediately(&mut self, pl: Playlist, cx: &mut Context<Self>) {
        let api = self.api.clone();
        let rt = self.rt.clone();
        let id = pl.id;
        let is_album = pl.is_album;
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            rt.spawn(async move {
                let (_, tracks) = if is_album {
                    api.get_album_detail(id).await
                } else {
                    api.get_playlist_detail(id, 30).await
                };
                let _ = tx.send(tracks);
            });
            if let Ok(tracks) = rx.await {
                let _ = this.update(cx, |app, cx| {
                    if let Some(first) = tracks.first().cloned() {
                        app.play_song(first, Some(tracks), cx);
                    } else if is_album {
                        let fallback = zhangjie_core_songs();
                        if let Some(first) = fallback.first().cloned() {
                            app.play_song(first, Some(fallback), cx);
                        }
                    }
                });
            }
        })
        .detach();
    }

    pub fn open_album(&mut self, album: Album, cx: &mut Context<Self>) {
        let pl = Playlist {
            id: album.id,
            name: album.name,
            cover_img_url: album.pic_url,
            description: if album.description.is_empty() {
                None
            } else {
                Some(album.description)
            },
            play_count: 0,
            track_count: album.size,
            creator: None,
            tracks: None,
            is_album: true,
        };
        self.navigate_to(NavView::PlaylistDetail, Some(pl), None, cx);
    }

    pub fn play_album_immediately(&mut self, album: Album, cx: &mut Context<Self>) {
        let pl = Playlist {
            id: album.id,
            name: album.name,
            cover_img_url: album.pic_url,
            is_album: true,
            ..Default::default()
        };
        self.play_playlist_immediately(pl, cx);
    }

    pub fn execute_search(&mut self, keyword: String, cx: &mut Context<Self>) {
        let kw = keyword.trim().to_string();
        if kw.is_empty() {
            return;
        }
        self.search_keyword = kw.clone();
        self.search_seq += 1;
        let seq = self.search_seq;
        let tab = self.search_tab;
        self.is_loading_search = true;
        cx.notify();

        let api = self.api.clone();
        let rt = self.rt.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            rt.spawn(async move {
                match tab {
                    SearchTab::Songs => {
                        let songs = api.search_songs(&kw, 30).await;
                        let _ = tx.send((Some(songs), None));
                    }
                    SearchTab::Playlists => {
                        let pls = api.search_playlists(&kw, 30).await;
                        let _ = tx.send((None, Some(pls)));
                    }
                }
            });
            if let Ok((songs, pls)) = rx.await {
                let _ = this.update(cx, |app, cx| {
                    if app.search_seq == seq {
                        if let Some(s) = songs {
                            app.search_songs = s;
                        }
                        if let Some(p) = pls {
                            app.search_playlists = p;
                        }
                        app.is_loading_search = false;
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }

    // ==================== Playback Actions ====================

    pub fn play_song(&mut self, song: Song, new_playlist: Option<Vec<Song>>, cx: &mut Context<Self>) {
        self.audio.stop();
        self.audio_load_seq += 1;
        let seq = self.audio_load_seq;
        let target_id = song.id;
        let is_different = self.current_song.as_ref().map(|s| s.id) != Some(target_id);

        if let Some(pl) = new_playlist.filter(|p| !p.is_empty()) {
            self.playlist = pl;
            self.current_index = self
                .playlist
                .iter()
                .position(|s| s.id == target_id)
                .unwrap_or(0);
        } else if let Some(idx) = self.playlist.iter().position(|s| s.id == target_id) {
            self.current_index = idx;
        } else {
            self.playlist.push(song.clone());
            self.current_index = self.playlist.len() - 1;
        }

        self.current_song = Some(song.clone());
        self.sync_cover_theme(cx);
        self.is_loading_audio = true;
        self.is_playing = true;
        self.current_time = 0.0;
        self.duration = song.duration_secs().max(1.0);

        if is_different {
            self.lyrics.clear();
            self.current_lyric_index = 0;
            self.comment_count = 0;
            self.comments_song_id = None;
            self.current_comments = CommentsData::default();
            self.is_loading_comments = false;
            self.comments_offset = 30;
            self.comment_filter = CommentFilter::All;
        }

        // Record history
        self.history.retain(|s| s.id != song.id);
        self.history.insert(0, song.clone());
        if self.history.len() > 50 {
            self.history.truncate(50);
        }
        self.persist();

        // Parallel fetch: lyrics + qualities
        let api_meta = self.api.clone();
        let rt_meta = self.rt.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            rt_meta.spawn(async move {
                let (lrc, quals) = tokio::join!(
                    api_meta.get_lyric(target_id),
                    api_meta.get_song_qualities(target_id)
                );
                let _ = tx.send((lrc, quals));
            });
            if let Ok((lrc, quals)) = rx.await {
                let _ = this.update(cx, |app, cx| {
                    if app.current_song.as_ref().map(|s| s.id) == Some(target_id) {
                        app.lyrics = lrc;
                        app.current_lyric_index = 0;
                        app.lyric_scroll_y = 0.0;
                        app.lyric_focus_progress = 0.0;
                        app.lyrics_manual_scroll_until = None;
                        app.lyrics_scroll.set_offset(gpui::point(px(0.0), px(0.0)));
                        app.update_lyric_index(app.current_time);
                        app.available_qualities = quals;
                        app.notify_desktop_lyrics(cx);
                        cx.notify();
                    }
                });
            }
        })
        .detach();

        if self.is_vinyl_open && self.vinyl_tab == VinylTab::Comments {
            self.load_song_comments(target_id, false, 0, cx);
        }

        // Reset turntable rotation angle for the new track
        self.vinyl_angle_deg = 0.0;

        // Fetch audio stream & decode natively via Rodio
        self.fetch_and_play_audio(target_id, self.quality, None, true, seq, cx);
        self.notify_desktop_lyrics(cx);
        cx.notify();
    }

    fn fetch_and_play_audio(
        &mut self,
        song_id: i64,
        quality: SongQuality,
        seek_to: Option<Duration>,
        auto_play: bool,
        seq: u64,
        cx: &mut Context<Self>,
    ) {
        // Immediately abort any previous in-flight download & clear current playback
        if let Some(prev_stream) = self.active_audio_stream.take() {
            prev_stream.cancel();
        }
        self.audio.stop();
        if let Some(old_path) = self.active_audio_file.take() {
            let _ = std::fs::remove_file(old_path);
        }

        let shared = Arc::new(StreamShared::new(None));
        self.active_audio_stream = Some(shared.clone());

        let api = self.api.clone();
        let rt = self.rt.clone();
        let audio = self.audio.clone();

        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            let shared_dl = shared.clone();

            rt.spawn(async move {
                let mut tx_opt = Some(tx);
                if shared_dl.is_cancelled() {
                    return;
                }

                let url_res = api.get_song_url(song_id, quality).await;
                if shared_dl.is_cancelled() {
                    return;
                }

                let resp_res = api
                    .stream_http()
                    .get(&url_res.url)
                    .header(
                        "User-Agent",
                        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
                    )
                    .header("Referer", "https://music.163.com/")
                    .send()
                    .await
                    .and_then(|r| r.error_for_status());

                let mut resp = match resp_res {
                    Ok(r) => r,
                    Err(e) => {
                        let msg = format!("音频拉取失败或受版权限制: {}", e);
                        shared_dl.mark_error(msg.clone());
                        if let Some(tx) = tx_opt.take() {
                            let _ = tx.send(Err(msg));
                        }
                        return;
                    }
                };

                if shared_dl.is_cancelled() {
                    return;
                }

                let content_len = resp.content_length();
                shared_dl.set_total_len(content_len);

                let tmp_path = std::env::temp_dir().join(format!(
                    "cloudmusic-gpui-track-{}-{}.audio",
                    std::process::id(),
                    seq
                ));
                let mut file = match std::fs::File::create(&tmp_path) {
                    Ok(f) => f,
                    Err(e) => {
                        let msg = format!("创建音频缓存失败: {}", e);
                        shared_dl.mark_error(msg.clone());
                        if let Some(tx) = tx_opt.take() {
                            let _ = tx.send(Err(msg));
                        }
                        return;
                    }
                };

                // Start probing & decoding after ~96 KB (~0.1-0.3s) while remaining MBs stream in background
                const START_THRESHOLD: u64 = 96 * 1024;
                let mut written: u64 = 0;

                let launch_decoder = |tx_slot: &mut Option<
                    tokio::sync::oneshot::Sender<
                        Result<
                            (
                                crate::api::SongUrlResult,
                                PathBuf,
                                rodio::Decoder<crate::audio::StreamingFileReader>,
                                Option<f64>,
                            ),
                            String,
                        >,
                    >,
                >,
                                      path: &PathBuf,
                                      shared_ref: &Arc<StreamShared>,
                                      url_info: &crate::api::SongUrlResult,
                                      byte_len: Option<u64>| {
                    if let Some(tx) = tx_slot.take() {
                        let p = path.clone();
                        let sh = shared_ref.clone();
                        let u = url_info.clone();
                        tokio::task::spawn_blocking(move || {
                            let hint = if u.ext.is_empty() {
                                None
                            } else {
                                Some(u.ext.as_str())
                            };
                            let res = build_streaming_decoder(&p, sh, byte_len, hint)
                                .map(|(dec, dur)| (u, p, dec, dur));
                            let _ = tx.send(res);
                        });
                    }
                };

                loop {
                    if shared_dl.is_cancelled() {
                        drop(file);
                        let _ = std::fs::remove_file(&tmp_path);
                        return;
                    }
                    match resp.chunk().await {
                        Ok(Some(chunk)) => {
                            if let Err(e) = file.write_all(&chunk) {
                                let msg = format!("写入音频缓存失败: {}", e);
                                shared_dl.mark_error(msg.clone());
                                if let Some(tx) = tx_opt.take() {
                                    let _ = tx.send(Err(msg));
                                }
                                drop(file);
                                let _ = std::fs::remove_file(&tmp_path);
                                return;
                            }
                            written += chunk.len() as u64;
                            shared_dl.push_written(written);

                            if tx_opt.is_some() && written >= START_THRESHOLD {
                                launch_decoder(
                                    &mut tx_opt,
                                    &tmp_path,
                                    &shared_dl,
                                    &url_res,
                                    content_len,
                                );
                            }
                        }
                        Ok(None) => {
                            shared_dl.mark_done(written);
                            if tx_opt.is_some() {
                                launch_decoder(
                                    &mut tx_opt,
                                    &tmp_path,
                                    &shared_dl,
                                    &url_res,
                                    Some(written),
                                );
                            }
                            break;
                        }
                        Err(e) => {
                            let msg = format!("音频流下载中断: {}", e);
                            shared_dl.mark_error(msg.clone());
                            if let Some(tx) = tx_opt.take() {
                                let _ = tx.send(Err(msg));
                                drop(file);
                                let _ = std::fs::remove_file(&tmp_path);
                            }
                            return;
                        }
                    }
                }
            });

            if let Ok(result) = rx.await {
                let _ = this.update(cx, |app, cx| {
                    if app.audio_load_seq != seq {
                        shared.cancel();
                        if let Ok((_, tmp_path, dec, _)) = result {
                            drop(dec);
                            let _ = std::fs::remove_file(tmp_path);
                        }
                        return;
                    }
                    match result {
                        Ok((url_res, tmp_path, decoder, dur_opt)) => {
                            app.current_bitrate = url_res.br;
                            app.actual_quality = url_res.level;
                            match audio.play_streaming_decoder(decoder, dur_opt, seek_to, auto_play)
                            {
                                Ok(()) => {
                                    app.active_audio_file = Some(tmp_path);
                                    if let Some(d) = dur_opt.filter(|d| *d > 0.5) {
                                        app.duration = d;
                                    }
                                    app.is_loading_audio = false;
                                    app.is_playing = auto_play;
                                    app.prefetch_next_song_url();
                                    app.notify_desktop_lyrics(cx);
                                }
                                Err(err) => {
                                    shared.cancel();
                                    let _ = std::fs::remove_file(&tmp_path);
                                    app.is_loading_audio = false;
                                    app.is_playing = false;
                                    app.show_toast(
                                        format!("{}，可尝试切换音质或下一首", err),
                                        ToastType::Error,
                                        3600,
                                        cx,
                                    );
                                }
                            }
                        }
                        Err(_) => {
                            shared.cancel();
                            app.is_loading_audio = false;
                            app.is_playing = false;
                            app.show_toast(
                                "当前音频加载失败或受版权限制，可切换音质或尝试下一首",
                                ToastType::Error,
                                3600,
                                cx,
                            );
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn prefetch_next_song_url(&self) {
        if self.playlist.len() < 2 {
            return;
        }
        let next_idx = (self.current_index + 1) % self.playlist.len();
        let next_id = self.playlist[next_idx].id;
        let quality = self.quality;
        let api = self.api.clone();
        self.rt.spawn(async move {
            let _ = api.get_song_url(next_id, quality).await;
        });
    }

    pub fn toggle_song_playback(&mut self, song: Song, list: Option<Vec<Song>>, cx: &mut Context<Self>) {
        if self.current_song.as_ref().map(|s| s.id) == Some(song.id) {
            self.toggle_play(cx);
        } else {
            self.play_song(song, list, cx);
        }
    }

    pub fn toggle_play(&mut self, cx: &mut Context<Self>) {
        if self.current_song.is_none() {
            if let Some(first) = self.playlist.first().cloned() {
                self.play_song(first, None, cx);
            }
            return;
        }
        if self.is_playing {
            self.audio.pause();
            self.is_playing = false;
        } else {
            self.audio.play();
            self.is_playing = true;
        }
        self.notify_desktop_lyrics(cx);
        cx.notify();
    }

    pub fn next_track(&mut self, cx: &mut Context<Self>) {
        if self.playlist.is_empty() {
            return;
        }
        if self.play_mode == PlayMode::Shuffle && self.playlist.len() > 1 {
            let mut next_idx = rand::random::<usize>() % self.playlist.len();
            if next_idx == self.current_index {
                next_idx = (next_idx + 1) % self.playlist.len();
            }
            self.current_index = next_idx;
        } else {
            self.current_index = (self.current_index + 1) % self.playlist.len();
        }
        let song = self.playlist[self.current_index].clone();
        self.play_song(song, None, cx);
    }

    pub fn prev_track(&mut self, cx: &mut Context<Self>) {
        if self.playlist.is_empty() {
            return;
        }
        if self.current_time > 3.0 {
            self.seek(0.0, cx);
            return;
        }
        if self.play_mode == PlayMode::Shuffle && self.playlist.len() > 1 {
            self.current_index = rand::random::<usize>() % self.playlist.len();
        } else {
            self.current_index = (self.current_index + self.playlist.len() - 1) % self.playlist.len();
        }
        let song = self.playlist[self.current_index].clone();
        self.play_song(song, None, cx);
    }

    fn handle_track_ended(&mut self, cx: &mut Context<Self>) {
        if self.play_mode == PlayMode::Loop {
            if let Some(song) = self.current_song.clone() {
                self.play_song(song, None, cx);
            }
        } else {
            self.next_track(cx);
        }
    }

    pub fn seek(&mut self, seconds: f64, cx: &mut Context<Self>) {
        if self.current_song.is_none() {
            return;
        }
        let clamped = seconds.clamp(0.0, self.duration.max(0.0));
        if self.audio.seek(clamped) {
            self.current_time = clamped;
            self.lyrics_manual_scroll_until = None;
            self.update_lyric_index(clamped);
            self.notify_desktop_lyrics(cx);
            cx.notify();
        }
    }

    pub fn set_volume(&mut self, vol: f32, cx: &mut Context<Self>) {
        let clamped = vol.clamp(0.0, 1.0);
        self.volume = clamped;
        if clamped > 0.0 {
            self.last_non_zero_volume = clamped;
            self.is_muted = false;
        } else {
            self.is_muted = true;
        }
        self.audio.set_volume(self.volume, self.is_muted);
        self.persist();
        cx.notify();
    }

    pub fn toggle_mute(&mut self, cx: &mut Context<Self>) {
        if self.is_muted || self.volume <= 0.0 {
            let restore = if self.volume > 0.0 {
                self.volume
            } else {
                self.last_non_zero_volume
            };
            self.volume = restore;
            self.is_muted = false;
        } else {
            self.last_non_zero_volume = self.volume;
            self.is_muted = true;
        }
        self.audio.set_volume(self.volume, self.is_muted);
        self.persist();
        cx.notify();
    }

    pub fn set_quality(&mut self, level: SongQuality, cx: &mut Context<Self>) {
        self.is_quality_menu_open = false;
        if self.quality == level {
            cx.notify();
            return;
        }
        self.quality = level;
        self.actual_quality = level;
        self.persist();
        self.show_toast(
            format!("已切换为 {}", level.label()),
            ToastType::Success,
            1800,
            cx,
        );

        if let Some(song) = self.current_song.clone() {
            let pos = self.current_time;
            let was_playing = self.is_playing;
            self.audio_load_seq += 1;
            let seq = self.audio_load_seq;
            self.is_loading_audio = true;
            self.fetch_and_play_audio(
                song.id,
                level,
                if pos > 1.0 {
                    Some(Duration::from_secs_f64(pos))
                } else {
                    None
                },
                was_playing,
                seq,
                cx,
            );
        }
        cx.notify();
    }

    pub fn toggle_play_mode(&mut self, cx: &mut Context<Self>) {
        self.play_mode = self.play_mode.next();
        self.show_toast(
            format!("已切换为{}", self.play_mode.label()),
            ToastType::Info,
            1400,
            cx,
        );
        cx.notify();
    }

    pub fn remove_from_queue(&mut self, idx: usize, cx: &mut Context<Self>) {
        if idx >= self.playlist.len() {
            return;
        }
        let removing_current = idx == self.current_index;
        self.playlist.remove(idx);
        if self.playlist.is_empty() {
            self.clear_queue(cx);
            return;
        }
        if idx < self.current_index {
            self.current_index -= 1;
        } else if removing_current {
            let next_idx = self.current_index % self.playlist.len();
            self.current_index = next_idx;
            let song = self.playlist[next_idx].clone();
            self.play_song(song, None, cx);
        }
        cx.notify();
    }

    pub fn clear_queue(&mut self, cx: &mut Context<Self>) {
        self.playlist.clear();
        self.current_index = 0;
        self.audio.stop();
        self.current_song = None;
        self.cover_dominant_color = None;
        self.refresh_theme(true, cx);
        self.is_playing = false;
        self.is_loading_audio = false;
        self.current_time = 0.0;
        self.duration = 0.0;
        self.lyrics.clear();
        self.current_lyric_index = 0;
        self.comment_count = 0;
        self.comments_song_id = None;
        self.current_comments = CommentsData::default();
        self.notify_desktop_lyrics(cx);
        cx.notify();
    }

    pub fn is_liked(&self, song_id: i64) -> bool {
        self.liked_ids.contains(&song_id)
    }

    pub fn toggle_like(&mut self, song_id: i64, song_obj: Option<Song>, cx: &mut Context<Self>) {
        let will_like = !self.liked_ids.contains(&song_id);
        let prev_song_backup = self.liked_songs.iter().find(|s| s.id == song_id).cloned();
        let inserted_song = if will_like {
            self.liked_ids.insert(song_id);
            let candidate = song_obj.or_else(|| {
                self.current_song
                    .as_ref()
                    .filter(|s| s.id == song_id)
                    .cloned()
            });
            if let Some(song) = candidate.clone() {
                if !self.liked_songs.iter().any(|s| s.id == song_id) {
                    self.liked_songs.insert(0, song);
                }
            }
            candidate
        } else {
            self.liked_ids.remove(&song_id);
            self.liked_songs.retain(|s| s.id != song_id);
            prev_song_backup
        };
        self.persist();

        if self.user_profile.is_some() && !self.is_demo_account() {
            let api = self.api.clone();
            let rt = self.rt.clone();
            cx.spawn(async move |this, cx| {
                let (tx, rx) = tokio::sync::oneshot::channel();
                rt.spawn(async move {
                    let _ = tx.send(api.like_song(song_id, will_like).await);
                });
                if let Ok(ApiActionOutcome::AuthExpired) = rx.await {
                    let _ = this.update(cx, |app, cx| {
                        // Roll back optimistic cloud like state and notify user
                        if will_like {
                            app.liked_ids.remove(&song_id);
                            app.liked_songs.retain(|s| s.id != song_id);
                        } else {
                            app.liked_ids.insert(song_id);
                            if let Some(song) = inserted_song {
                                if !app.liked_songs.iter().any(|s| s.id == song_id) {
                                    app.liked_songs.insert(0, song);
                                }
                            }
                        }
                        app.persist();
                        app.handle_session_expired(
                            "登录已过期，无法同步红心收藏，请重新登录",
                            cx,
                        );
                    });
                }
            })
            .detach();
        }
        cx.notify();
    }

    pub fn computed_liked_songs(&self) -> Vec<Song> {
        if !self.liked_songs.is_empty() {
            return self.liked_songs.clone();
        }
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for s in self
            .playlist
            .iter()
            .chain(self.history.iter())
            .chain(demo_songs().iter())
        {
            if self.liked_ids.contains(&s.id) && seen.insert(s.id) {
                out.push(s.clone());
            }
        }
        out
    }

    fn update_lyric_index(&mut self, time: f64) {
        if self.lyrics.is_empty() {
            return;
        }
        let mut idx = 0;
        for (i, line) in self.lyrics.iter().enumerate() {
            if line.time <= time {
                idx = i;
            } else {
                break;
            }
        }
        if self.current_lyric_index != idx {
            self.current_lyric_index = idx;
            self.lyric_focus_progress = 0.0;
        }
    }

    fn compute_lyric_target_scroll_y(&self) -> Option<f32> {
        if self.lyrics.is_empty() || self.vinyl_tab != VinylTab::Lyrics {
            return None;
        }
        let vp = self.lyrics_scroll.bounds();
        let vp_h = f32::from(vp.size.height);
        if vp_h < 40.0 {
            return None;
        }
        let item = self.lyrics_scroll.bounds_for_item(self.current_lyric_index)?;
        let max_y = f32::from(self.lyrics_scroll.max_offset().height).max(0.0);
        let item_center_rel =
            f32::from(item.origin.y) + f32::from(item.size.height) * 0.5 - f32::from(vp.origin.y);
        // Optical focus sweet spot at 42% viewport height (slightly above center so upcoming lines breathe)
        let focus_y = vp_h * 0.42;
        Some((item_center_rel - focus_y).clamp(0.0, max_y))
    }

    fn has_active_vinyl_animation(&self) -> bool {
        if self.spectrum_bars.iter().any(|&v| v > 0.005) {
            return true;
        }
        if self.vinyl_tab == VinylTab::Lyrics && !self.lyrics.is_empty() {
            if self.lyric_focus_progress < 1.0 {
                return true;
            }
            let manual_active = self
                .lyrics_manual_scroll_until
                .map(|until| Instant::now() < until)
                .unwrap_or(false);
            if !manual_active {
                if let Some(target) = self.compute_lyric_target_scroll_y() {
                    let current = (-f32::from(self.lyrics_scroll.offset().y)).max(0.0);
                    if (target - current).abs() > 0.4 {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn step_lyric_animation(&mut self, dt_ms: f32) -> bool {
        if self.vinyl_tab != VinylTab::Lyrics || self.lyrics.is_empty() {
            return false;
        }
        let mut changed = false;

        if self.lyric_focus_progress < 1.0 {
            self.lyric_focus_progress = (self.lyric_focus_progress + dt_ms / 280.0).min(1.0);
            changed = true;
        }

        if let Some(until) = self.lyrics_manual_scroll_until {
            if Instant::now() < until {
                self.lyric_scroll_y = (-f32::from(self.lyrics_scroll.offset().y)).max(0.0);
                return changed;
            }
            self.lyrics_manual_scroll_until = None;
        }

        if let Some(target) = self.compute_lyric_target_scroll_y() {
            let actual = (-f32::from(self.lyrics_scroll.offset().y)).max(0.0);
            if (actual - self.lyric_scroll_y).abs() > 2.0 {
                self.lyric_scroll_y = actual;
            }
            let diff = target - self.lyric_scroll_y;
            if diff.abs() > 0.35 {
                let dt_s = (dt_ms / 1000.0).clamp(0.004, 0.1);
                let factor = 1.0 - (-dt_s * 9.5).exp();
                self.lyric_scroll_y += diff * factor;
                self.lyrics_scroll
                    .set_offset(gpui::point(px(0.0), px(-self.lyric_scroll_y)));
                changed = true;
            } else if diff.abs() > 0.01 {
                self.lyric_scroll_y = target;
                self.lyrics_scroll
                    .set_offset(gpui::point(px(0.0), px(-self.lyric_scroll_y)));
                changed = true;
            }
        }

        changed
    }

    // ==================== Desktop Lyrics Window ====================

    fn compute_desktop_lyric_progress(&self, pos: f64) -> f32 {
        if self.current_song.is_none() || self.lyrics.is_empty() {
            return 1.0;
        }
        let idx = self.current_lyric_index.min(self.lyrics.len() - 1);
        let start_t = self.lyrics[idx].time;
        if pos <= start_t {
            return 0.0;
        }
        let next_t = self
            .lyrics
            .get(idx + 1)
            .map(|l| l.time)
            .unwrap_or_else(|| (start_t + 4.2).max(self.duration));
        let span = (next_t - start_t).clamp(0.85, 6.2);
        ((pos - start_t) / span).clamp(0.0, 1.0) as f32
    }

    fn sync_desktop_lyrics_snapshot(&self) {
        let song = self.current_song.as_ref();
        let title = song
            .map(|s| s.name.clone())
            .unwrap_or_else(|| "网易云音乐".to_string());
        let artist = song
            .map(|s| s.artist_names())
            .unwrap_or_else(|| "准备播放".to_string());

        let primary_lyric = if song.is_none() {
            "网易云音乐 · 聆听心动瞬间".to_string()
        } else if self.lyrics.is_empty() {
            format!("{} · {}", title, artist)
        } else {
            let idx = self.current_lyric_index.min(self.lyrics.len() - 1);
            let cur = &self.lyrics[idx];
            if cur.text.trim().is_empty() {
                format!("♪ {} · {} ♪", title, artist)
            } else {
                cur.text.trim().to_string()
            }
        };

        let line_progress = self.compute_desktop_lyric_progress(self.current_time);

        if let Ok(mut st) = self.desktop_lyrics_state.lock() {
            st.visible = self.is_desktop_lyrics_open;
            st.title = title;
            st.artist = artist;
            st.primary_lyric = primary_lyric;
            st.line_progress = line_progress;
            st.has_song = song.is_some();
            st.is_playing = self.is_playing;
            st.locked = self.desktop_lyrics_locked;
            st.font_size = self.desktop_lyrics_font_size.clamp(18.0, 38.0);
            st.scheme = self.desktop_lyrics_scheme % 4;
            st.backdrop = self.desktop_lyrics_backdrop;
            st.accent = self.theme.accent;
        }
    }

    pub fn notify_desktop_lyrics(&mut self, cx: &mut Context<Self>) {
        self.sync_desktop_lyrics_snapshot();
        if !self.is_desktop_lyrics_open {
            return;
        }
        if let Some(handle) = self.desktop_lyrics_window {
            if handle.update(cx, |_, _, cx| cx.notify()).is_err() {
                // Only clear handle if the window truly closed, NOT when it is temporarily leased on window_update_stack!
                let still_alive = cx
                    .windows()
                    .iter()
                    .any(|w| w.window_id() == handle.window_id());
                if !still_alive {
                    self.desktop_lyrics_window = None;
                    self.is_desktop_lyrics_open = false;
                }
            }
        }
    }

    pub fn open_desktop_lyrics(&mut self, cx: &mut Context<Self>) {
        self.is_desktop_lyrics_open = true;
        self.sync_desktop_lyrics_snapshot();
        let locked = self.desktop_lyrics_locked;

        // Reuse existing singleton DesktopLyricsView window (either cached or found in GPUI's window list)
        if self.desktop_lyrics_window.is_none() {
            for any_win in cx.windows() {
                if let Some(dl_handle) = any_win.downcast::<DesktopLyricsView>() {
                    self.desktop_lyrics_window = Some(dl_handle);
                    break;
                }
            }
        }

        if let Some(handle) = self.desktop_lyrics_window {
            let still_alive = cx
                .windows()
                .iter()
                .any(|w| w.window_id() == handle.window_id());
            if still_alive {
                let _ = handle.update(cx, |_, window, cx| {
                    set_desktop_lyrics_window_visible(window, true, locked);
                    cx.notify();
                });
                self.persist();
                cx.notify();
                return;
            }
            self.desktop_lyrics_window = None;
        }

        let display_bounds = cx
            .primary_display()
            .map(|d| d.bounds())
            .unwrap_or_else(|| Bounds::new(point(px(0.0), px(0.0)), size(px(1920.0), px(1080.0))));

        let screen_x = f32::from(display_bounds.origin.x);
        let screen_y = f32::from(display_bounds.origin.y);
        let screen_w = f32::from(display_bounds.size.width).max(DESKTOP_LYRICS_WIDTH + 40.0);
        let screen_h = f32::from(display_bounds.size.height).max(DESKTOP_LYRICS_HEIGHT + 120.0);

        let default_x = screen_x + (screen_w - DESKTOP_LYRICS_WIDTH) * 0.5;
        let default_y = screen_y + screen_h - DESKTOP_LYRICS_HEIGHT - 84.0;
        let saved = self
            .desktop_lyrics_state
            .lock()
            .ok()
            .and_then(|g| g.origin)
            .or(self.persisted.desktop_lyrics_origin);

        let (ox, oy) = match saved {
            Some((sx, sy)) => (
                sx.clamp(screen_x - 200.0, screen_x + screen_w - 120.0),
                sy.clamp(screen_y, screen_y + screen_h - 48.0),
            ),
            None => (default_x, default_y),
        };

        let bounds = Bounds::new(
            point(px(ox), px(oy)),
            size(px(DESKTOP_LYRICS_WIDTH), px(DESKTOP_LYRICS_HEIGHT)),
        );
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: None,
            focus: false,
            show: true,
            kind: WindowKind::PopUp,
            is_movable: true,
            is_resizable: false,
            is_minimizable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            ..Default::default()
        };

        let app_weak = cx.entity().downgrade();
        let app_weak_close = app_weak.clone();
        let state = self.desktop_lyrics_state.clone();

        if let Ok(win_handle) = cx.open_window(options, move |window, cx| {
            configure_desktop_lyrics_native_window(window, locked);
            window.on_window_should_close(cx, move |_window, cx| {
                if let Some(app) = app_weak_close.upgrade() {
                    let _ = app.update(cx, |a, cx| {
                        a.desktop_lyrics_window = None;
                        a.is_desktop_lyrics_open = false;
                        a.sync_desktop_lyrics_snapshot();
                        a.persist();
                        cx.notify();
                    });
                }
                true
            });
            cx.new(|_cx| DesktopLyricsView::new(app_weak, state))
        }) {
            self.desktop_lyrics_window = Some(win_handle);
            self.is_desktop_lyrics_open = true;
            self.persist();
            cx.notify();
        } else {
            self.is_desktop_lyrics_open = false;
            self.sync_desktop_lyrics_snapshot();
        }
    }

    pub fn mark_desktop_lyrics_hidden(&mut self, persist_off: bool, cx: &mut Context<Self>) {
        self.is_desktop_lyrics_open = false;
        self.sync_desktop_lyrics_snapshot();
        if persist_off {
            self.persist();
        }
        cx.notify();
    }

    pub fn close_desktop_lyrics(&mut self, persist_off: bool, cx: &mut Context<Self>) {
        self.is_desktop_lyrics_open = false;
        self.sync_desktop_lyrics_snapshot();

        if let Some(handle) = self.desktop_lyrics_window {
            let _ = handle.update(cx, |_, window, cx| {
                set_desktop_lyrics_window_visible(window, false, true);
                cx.notify();
            });
        }
        for any_win in cx.windows() {
            if let Some(dl_handle) = any_win.downcast::<DesktopLyricsView>() {
                if self.desktop_lyrics_window.is_none() {
                    self.desktop_lyrics_window = Some(dl_handle);
                }
                let _ = dl_handle.update(cx, |_, window, cx| {
                    set_desktop_lyrics_window_visible(window, false, true);
                    cx.notify();
                });
            }
        }

        if persist_off {
            self.persist();
        }
        cx.notify();
    }

    pub fn shutdown_cleanup(&mut self, cx: &mut Context<Self>) {
        self.persist();
        if let Some(handle) = self.desktop_lyrics_window.take() {
            let _ = handle.update(cx, |_, window, _| {
                set_desktop_lyrics_window_visible(window, false, true);
                window.remove_window();
            });
        }
        for any_win in cx.windows() {
            if let Some(dl_handle) = any_win.downcast::<DesktopLyricsView>() {
                let _ = dl_handle.update(cx, |_, window, _| {
                    set_desktop_lyrics_window_visible(window, false, true);
                    window.remove_window();
                });
            }
        }
        self.audio.stop();
    }

    pub fn toggle_desktop_lyrics(&mut self, cx: &mut Context<Self>) {
        if self.is_desktop_lyrics_open {
            self.close_desktop_lyrics(true, cx);
            self.show_toast("已关闭桌面歌词", ToastType::Info, 1400, cx);
        } else {
            self.open_desktop_lyrics(cx);
            let msg = if self.desktop_lyrics_locked {
                "已开启桌面歌词（已锁定穿透，点击底部栏锁图标可解锁）"
            } else {
                "已开启桌面歌词，可拖动调整位置"
            };
            self.show_toast(msg, ToastType::Success, 1800, cx);
        }
    }

    pub fn toggle_desktop_lyrics_lock(&mut self, cx: &mut Context<Self>) {
        if !self.is_desktop_lyrics_open {
            self.desktop_lyrics_locked = false;
            self.open_desktop_lyrics(cx);
            return;
        }
        self.desktop_lyrics_locked = !self.desktop_lyrics_locked;
        let locked = self.desktop_lyrics_locked;
        self.sync_desktop_lyrics_snapshot();
        if let Some(handle) = self.desktop_lyrics_window {
            let _ = handle.update(cx, |_, window, cx| {
                configure_desktop_lyrics_native_window(window, locked);
                cx.notify();
            });
        }
        self.persist();
        let msg = if locked {
            "桌面歌词已锁定鼠标穿透，点击底部栏锁图标或右键「词」解锁"
        } else {
            "桌面歌词已解锁，可拖动与悬停操作"
        };
        self.show_toast(msg, ToastType::Info, 2200, cx);
        cx.notify();
    }

    pub fn adjust_desktop_lyrics_font(&mut self, delta: f32, cx: &mut Context<Self>) {
        self.desktop_lyrics_font_size = (self.desktop_lyrics_font_size + delta).clamp(18.0, 38.0);
        self.persist();
        self.notify_desktop_lyrics(cx);
    }

    pub fn cycle_desktop_lyrics_scheme(&mut self, cx: &mut Context<Self>) {
        self.desktop_lyrics_scheme = (self.desktop_lyrics_scheme + 1) % 4;
        let name = desktop_lyrics_palette(self.desktop_lyrics_scheme).name;
        self.persist();
        self.notify_desktop_lyrics(cx);
        self.show_toast(
            format!("桌面歌词配色：{}", name),
            ToastType::Info,
            1500,
            cx,
        );
    }

    pub fn toggle_desktop_lyrics_backdrop(&mut self, cx: &mut Context<Self>) {
        self.desktop_lyrics_backdrop = !self.desktop_lyrics_backdrop;
        self.persist();
        self.notify_desktop_lyrics(cx);
        let msg = if self.desktop_lyrics_backdrop {
            "已开启桌面歌词柔雾胶囊衬底"
        } else {
            "已切换为桌面歌词纯净透明悬浮"
        };
        self.show_toast(msg, ToastType::Info, 1500, cx);
    }

    // ==================== Vinyl & Comments ====================

    pub fn open_vinyl_with_tab(&mut self, tab: VinylTab, cx: &mut Context<Self>) {
        self.close_popovers();
        self.vinyl_tab = tab;
        self.is_vinyl_open = true;
        if tab == VinylTab::Lyrics {
            self.lyrics_manual_scroll_until = None;
            self.lyric_focus_progress = 0.0;
        }
        if tab == VinylTab::Comments {
            if let Some(song_id) = self.current_song.as_ref().map(|s| s.id) {
                if self.comments_song_id != Some(song_id) {
                    self.load_song_comments(song_id, false, 0, cx);
                }
            }
        }
        cx.notify();
    }

    pub fn load_song_comments(
        &mut self,
        song_id: i64,
        append: bool,
        offset: usize,
        cx: &mut Context<Self>,
    ) {
        if append {
            self.is_loading_more_comments = true;
        } else {
            self.is_loading_comments = true;
        }
        cx.notify();

        let api = self.api.clone();
        let rt = self.rt.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            rt.spawn(async move {
                let data = api.get_song_comments(song_id, 30, offset).await;
                let _ = tx.send(data);
            });
            if let Ok(res) = rx.await {
                let _ = this.update(cx, |app, cx| {
                    if app.current_song.as_ref().map(|s| s.id) != Some(song_id) {
                        return;
                    }
                    if append {
                        let existing: HashSet<i64> = app
                            .current_comments
                            .comments
                            .iter()
                            .map(|c| c.id)
                            .collect();
                        for c in res.comments {
                            if !existing.contains(&c.id) {
                                app.current_comments.comments.push(c);
                            }
                        }
                        app.comments_offset += 30;
                        app.is_loading_more_comments = false;
                    } else {
                        app.current_comments = res;
                        app.comments_offset = 30;
                        app.is_loading_comments = false;
                    }
                    app.comments_song_id = Some(song_id);
                    app.comment_count = app.current_comments.total;
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn toggle_like_comment(&mut self, comment_id: i64, cx: &mut Context<Self>) {
        if self.user_profile.is_none() {
            if self.session_expired_notice.is_some() {
                self.show_toast("登录状态已过期，请重新登录后再点赞评论", ToastType::Error, 3200, cx);
            } else {
                self.show_toast("请先登录账号后再点赞评论", ToastType::Info, 2400, cx);
            }
            return;
        }
        let mut toggled: Option<bool> = None;
        for c in self
            .current_comments
            .hot_comments
            .iter_mut()
            .chain(self.current_comments.comments.iter_mut())
        {
            if c.id == comment_id {
                c.liked = !c.liked;
                c.liked_count += if c.liked { 1 } else { -1 };
                toggled = Some(c.liked);
                break;
            }
        }
        if let (Some(liked), Some(song_id)) = (toggled, self.current_song.as_ref().map(|s| s.id)) {
            if !self.is_demo_account() {
                let api = self.api.clone();
                let rt = self.rt.clone();
                cx.spawn(async move |this, cx| {
                    let (tx, rx) = tokio::sync::oneshot::channel();
                    rt.spawn(async move {
                        let _ = tx.send(api.like_comment(song_id, comment_id, liked).await);
                    });
                    if let Ok(ApiActionOutcome::AuthExpired) = rx.await {
                        let _ = this.update(cx, |app, cx| {
                            for c in app
                                .current_comments
                                .hot_comments
                                .iter_mut()
                                .chain(app.current_comments.comments.iter_mut())
                            {
                                if c.id == comment_id && c.liked == liked {
                                    c.liked = !liked;
                                    c.liked_count += if c.liked { 1 } else { -1 };
                                    break;
                                }
                            }
                            app.handle_session_expired(
                                "登录已过期，无法点赞评论，请重新登录",
                                cx,
                            );
                        });
                    }
                })
                .detach();
            }
            cx.notify();
        }
    }

    // ==================== Auth & Settings ====================

    pub fn is_demo_account(&self) -> bool {
        self.cookie.trim() == DEMO_COOKIE_TOKEN
            || self.user_profile.as_ref().map(|p| p.user_id) == Some(888888)
    }

    pub fn handle_session_expired(
        &mut self,
        reason: impl Into<String>,
        cx: &mut Context<Self>,
    ) {
        let prev_nick = self.user_profile.take().map(|u| u.nickname);
        self.cookie.clear();
        self.is_account_menu_open = false;
        self.is_checking_session = false;
        self.api.set_cookie("");
        self.api.clear_song_url_cache();
        self.persist();

        let base_reason = reason.into();
        let notice = match prev_nick {
            Some(nick) if !nick.trim().is_empty() => format!("账号「{}」{}", nick, base_reason),
            _ => base_reason,
        };
        self.session_expired_notice = Some(notice.clone());
        self.show_toast(notice, ToastType::Error, 5200, cx);
        cx.notify();
    }

    pub fn verify_session_alive(&mut self, is_startup: bool, cx: &mut Context<Self>) {
        if self.user_profile.is_none() || self.is_demo_account() || self.is_checking_session {
            return;
        }
        if self.cookie.trim().is_empty() {
            self.handle_session_expired("登录凭证已失效，请重新登录", cx);
            return;
        }

        self.is_checking_session = true;
        self.last_session_check = Instant::now();
        let expected_cookie = self.cookie.clone();
        let api = self.api.clone();
        let rt = self.rt.clone();

        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            rt.spawn(async move {
                let _ = tx.send(api.get_user_account_status(None).await);
            });

            if let Ok(status) = rx.await {
                let _ = this.update(cx, |app, cx| {
                    app.is_checking_session = false;
                    // Ignore stale result if user already logged out or switched account
                    if app.user_profile.is_none() || app.cookie != expected_cookie {
                        return;
                    }
                    match status {
                        AccountStatus::Active(fresh_profile) => {
                            let uid = fresh_profile.user_id;
                            app.user_profile = Some(fresh_profile);
                            app.session_expired_notice = None;
                            app.persist();
                            if is_startup {
                                app.sync_liked_from_cloud(uid, cx);
                            }
                            cx.notify();
                        }
                        AccountStatus::Expired => {
                            app.handle_session_expired(
                                "登录状态已过期或在其他设备下线，请重新登录",
                                cx,
                            );
                        }
                        AccountStatus::NetworkError => {
                            if is_startup {
                                app.show_toast(
                                    "网络连接异常，暂时无法验证登录在线状态",
                                    ToastType::Error,
                                    4200,
                                    cx,
                                );
                            }
                        }
                    }
                });
            }
        })
        .detach();
    }

    pub fn open_login_modal(&mut self, cx: &mut Context<Self>) {
        self.close_popovers();
        self.is_login_open = true;
        self.cookie_error.clear();
        if self.login_tab == LoginTab::Qr {
            self.start_qr_login(cx);
        }
        cx.notify();
    }

    pub fn close_login_modal(&mut self, cx: &mut Context<Self>) {
        self.is_login_open = false;
        self.qr_poll_seq += 1; // cancels active polling
        cx.notify();
    }

    pub fn start_qr_login(&mut self, cx: &mut Context<Self>) {
        self.qr_poll_seq += 1;
        let poll_seq = self.qr_poll_seq;
        self.qr_status = QrStatus::Loading;
        self.qr_status_text = "正在向网易云服务器申请授权码...".into();
        if let Some(old_qr) = self.qr_image.take() {
            self.images.schedule_drop(old_qr);
        }
        cx.notify();

        let api = self.api.clone();
        let rt = self.rt.clone();

        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            let api_key = api.clone();
            rt.spawn(async move {
                let _ = tx.send(api_key.get_qr_key().await);
            });

            let key = match rx.await {
                Ok(Ok(k)) => k,
                _ => {
                    let _ = this.update(cx, |app, cx| {
                        if app.qr_poll_seq == poll_seq {
                            app.qr_status = QrStatus::Error;
                            app.qr_status_text = "生成二维码失败，可点击刷新或使用体验账号登录".into();
                            cx.notify();
                        }
                    });
                    return;
                }
            };

            let qr_url = format!(
                "https://music.163.com/login?codekey={}",
                urlencoding::encode(&key)
            );
            let qr_img = build_qr_render_image(&qr_url);

            let ok = this
                .update(cx, |app, cx| {
                    if app.qr_poll_seq != poll_seq {
                        return false;
                    }
                    app.qr_key = key.clone();
                    app.qr_image = qr_img;
                    app.qr_status = QrStatus::Waiting;
                    app.qr_status_text = "请使用网易云音乐 APP 扫码登录".into();
                    cx.notify();
                    true
                })
                .unwrap_or(false);

            if !ok {
                return;
            }

            // Poll every 2.5 seconds
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(2500))
                    .await;

                let still_active = this
                    .read_with(cx, |app, _| app.is_login_open && app.qr_poll_seq == poll_seq)
                    .unwrap_or(false);
                if !still_active {
                    break;
                }

                let (tx, rx) = tokio::sync::oneshot::channel();
                let api_poll = api.clone();
                let k = key.clone();
                rt.spawn(async move {
                    let _ = tx.send(api_poll.check_qr_status(&k).await);
                });

                let Ok(res) = rx.await else { break };
                let mut should_stop = false;

                let _ = this.update(cx, |app, cx| {
                    if app.qr_poll_seq != poll_seq {
                        should_stop = true;
                        return;
                    }
                    match res.code {
                        800 => {
                            app.qr_status = QrStatus::Expired;
                            app.qr_status_text = if res.message.is_empty() {
                                "二维码已失效，点击刷新".into()
                            } else {
                                res.message
                            };
                            should_stop = true;
                        }
                        801 => {
                            app.qr_status = QrStatus::Waiting;
                            app.qr_status_text = "请使用网易云音乐 APP 扫码登录".into();
                        }
                        802 => {
                            app.qr_status = QrStatus::Scanned;
                            app.qr_status_text = if res.message.is_empty() {
                                "扫描成功，请在手机上点击确认".into()
                            } else {
                                res.message
                            };
                        }
                        803 => {
                            app.qr_status = QrStatus::Success;
                            app.qr_status_text = "授权成功！正在同步账户信息...".into();
                            should_stop = true;
                            app.complete_login_with_cookie(res.cookie, true, cx);
                        }
                        _ => {}
                    }
                    cx.notify();
                });

                if should_stop {
                    break;
                }
            }
        })
        .detach();
    }

    pub fn handle_cookie_login(&mut self, cx: &mut Context<Self>) {
        let cookie_val = self.cookie_input.read(cx).value.trim().to_string();
        if cookie_val.is_empty() {
            self.cookie_error = "请输入有效的 Cookie 字符串".into();
            cx.notify();
            return;
        }
        self.is_verifying_cookie = true;
        self.cookie_error.clear();
        cx.notify();
        self.complete_login_with_cookie(cookie_val, false, cx);
    }

    fn complete_login_with_cookie(
        &mut self,
        cookie: String,
        allow_demo_fallback: bool,
        cx: &mut Context<Self>,
    ) {
        let api = self.api.clone();
        let rt = self.rt.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            let c = cookie.clone();
            rt.spawn(async move {
                let status = api.get_user_account_status(Some(&c)).await;
                let _ = tx.send(status);
            });

            if let Ok(status) = rx.await {
                let _ = this.update(cx, |app, cx| {
                    app.is_verifying_cookie = false;
                    match status {
                        AccountStatus::Active(profile) => {
                            let uid = profile.user_id;
                            let nick = profile.nickname.clone();
                            app.user_profile = Some(profile);
                            app.cookie = cookie.clone();
                            app.session_expired_notice = None;
                            app.last_session_check = Instant::now();
                            app.api.set_cookie(&cookie);
                            app.api.clear_song_url_cache();
                            app.is_login_open = false;
                            app.qr_poll_seq += 1;
                            app.persist();
                            app.sync_liked_from_cloud(uid, cx);
                            app.show_toast(
                                format!("欢迎回来，{}", nick),
                                ToastType::Success,
                                2600,
                                cx,
                            );
                        }
                        AccountStatus::Expired if allow_demo_fallback => {
                            app.use_demo_login(cx);
                        }
                        AccountStatus::NetworkError if allow_demo_fallback => {
                            app.use_demo_login(cx);
                        }
                        AccountStatus::Expired => {
                            app.cookie_error =
                                "Cookie 无效或已过期，请检查 MUSIC_U 字段后重试".into();
                        }
                        AccountStatus::NetworkError => {
                            app.cookie_error =
                                "网络连接失败，无法校验登录凭证，请检查网络或 API 服务设置".into();
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn use_demo_login(&mut self, cx: &mut Context<Self>) {
        let profile = UserProfile {
            user_id: 888888,
            nickname: "极简乐迷".into(),
            avatar_url: crate::api::DEFAULT_AVATAR_URL.into(),
            signature: Some("让音乐，陪你慢下来".into()),
            vip_type: Some(11),
        };
        self.user_profile = Some(profile);
        self.cookie = DEMO_COOKIE_TOKEN.into();
        self.session_expired_notice = None;
        self.api.set_cookie(&self.cookie);
        self.api.clear_song_url_cache();
        self.is_login_open = false;
        self.qr_poll_seq += 1;
        let demos = demo_songs();
        for s in &demos {
            self.liked_ids.insert(s.id);
        }
        self.liked_songs = demos;
        self.persist();
        self.show_toast("已开启体验登录模式", ToastType::Success, 2400, cx);
        cx.notify();
    }

    pub fn logout(&mut self, cx: &mut Context<Self>) {
        self.user_profile = None;
        self.cookie.clear();
        self.session_expired_notice = None;
        self.user_playlists.clear();
        self.liked_ids.clear();
        self.liked_songs.clear();
        self.is_account_menu_open = false;
        self.api.set_cookie("");
        self.api.clear_song_url_cache();
        let api = self.api.clone();
        self.rt.spawn(async move {
            api.logout().await;
        });
        self.persist();
        self.show_toast("已退出登录", ToastType::Info, 2200, cx);
        cx.notify();
    }

    pub fn sync_liked_from_cloud(&mut self, uid: i64, cx: &mut Context<Self>) {
        if uid == 0 || uid == 888888 {
            return;
        }
        self.is_syncing_liked = true;
        let api = self.api.clone();
        let rt = self.rt.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            rt.spawn(async move {
                let (ids, songs, playlists) = tokio::join!(
                    api.get_user_likelist(uid),
                    api.get_user_liked_songs(uid),
                    api.get_user_playlists(uid)
                );
                let _ = tx.send((ids, songs, playlists));
            });
            if let Ok((ids, songs, playlists)) = rx.await {
                let _ = this.update(cx, |app, cx| {
                    for id in ids {
                        app.liked_ids.insert(id);
                    }
                    if !songs.is_empty() {
                        for s in &songs {
                            app.liked_ids.insert(s.id);
                        }
                        app.liked_songs = songs;
                    }
                    app.user_playlists = playlists;
                    app.is_syncing_liked = false;
                    app.persist();
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn select_api_mode(&mut self, mode: ApiMode, cx: &mut Context<Self>) {
        self.api_mode = mode;
        self.api.set_mode(mode);
        self.test_status = "idle";
        self.persist();
        cx.notify();
    }

    pub fn test_api_connection(&mut self, cx: &mut Context<Self>) {
        let custom_url = self.api_url_input.read(cx).value.trim().to_string();
        if self.api_mode == ApiMode::Custom && !custom_url.is_empty() {
            self.api.set_base_url(&custom_url);
            self.persisted.api_base_url = custom_url.clone();
        }
        self.api.set_mode(self.api_mode);
        self.persist();
        self.test_status = "testing";
        self.test_message = "正在测试网络连通性...".into();
        cx.notify();

        let api = self.api.clone();
        let rt = self.rt.clone();
        let mode = self.api_mode;
        cx.spawn(async move |this, cx| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            rt.spawn(async move {
                let _ = tx.send(api.check_connection().await);
            });
            if let Ok((ok, ms)) = rx.await {
                let _ = this.update(cx, |app, cx| {
                    if ok {
                        app.test_status = "success";
                        app.test_message = if mode == ApiMode::Builtin {
                            format!("官方服务器直连成功！响应延迟: {}ms (原生EAPI直通)", ms)
                        } else {
                            format!("自定义服务连接成功！响应延迟: {}ms", ms)
                        };
                    } else {
                        app.test_status = "error";
                        app.test_message = if mode == ApiMode::Builtin {
                            "连接超时，请检查网络连接或稍后重试".into()
                        } else {
                            format!("连接失败，请确认自定义服务 ({}) 已启动", custom_url)
                        };
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    // ==================== Global Keyboard Shortcuts ====================

    pub fn is_any_text_input_focused(&self, window: &Window, cx: &App) -> bool {
        (!self.is_vinyl_open
            && (self.sidebar_search_input.read(cx).focus_handle.is_focused(window)
                || (self.current_view == NavView::Search
                    && self.search_page_input.read(cx).focus_handle.is_focused(window))
                || (self.current_view == NavView::XiaoMa
                    && self.xiaoma_filter_input.read(cx).focus_handle.is_focused(window))))
            || (self.is_login_open
                && self.login_tab == LoginTab::Cookie
                && self.cookie_input.read(cx).focus_handle.is_focused(window))
            || (self.is_settings_open
                && self.api_mode == ApiMode::Custom
                && self.api_url_input.read(cx).focus_handle.is_focused(window))
    }

    fn on_global_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = event.keystroke.key.as_str();
        let mods = event.keystroke.modifiers;

        // While typing inside any text input, suppress global playback/volume shortcuts
        if self.is_any_text_input_focused(window, cx) {
            if key == "escape" {
                if self.is_hot_search_open {
                    self.is_hot_search_open = false;
                } else if self.is_settings_open {
                    self.is_settings_open = false;
                } else if self.is_login_open {
                    self.close_login_modal(cx);
                }
                self.root_focus.focus(window);
                cx.notify();
            }
            return;
        }

        match key {
            "space" => {
                self.toggle_play(cx);
            }
            "left" if mods.alt => {
                self.go_back(cx);
            }
            "right" if mods.alt => {
                self.go_forward(cx);
            }
            "left" if self.current_song.is_some() => {
                self.seek((self.current_time - 5.0).max(0.0), cx);
            }
            "right" if self.current_song.is_some() => {
                self.seek((self.current_time + 5.0).min(self.duration), cx);
            }
            "up" => {
                self.set_volume((self.volume + 0.08).min(1.0), cx);
            }
            "down" => {
                self.set_volume((self.volume - 0.08).max(0.0), cx);
            }
            "l" if mods.control && mods.alt => {
                self.toggle_desktop_lyrics_lock(cx);
            }
            "l" if mods.control && mods.shift => {
                self.toggle_desktop_lyrics(cx);
            }
            "escape" => {
                if self.is_vinyl_open {
                    self.is_vinyl_open = false;
                } else if self.is_queue_open {
                    self.is_queue_open = false;
                } else if self.is_settings_open {
                    self.is_settings_open = false;
                } else if self.is_login_open {
                    self.close_login_modal(cx);
                } else {
                    self.close_popovers();
                }
                cx.notify();
            }
            _ => {}
        }
    }

    fn render_session_expired_banner(&mut self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let notice = self.session_expired_notice.clone()?;
        let t = self.theme;

        Some(
            div()
                .id("session-expired-banner")
                .w_full()
                .px(px(18.0))
                .py(px(8.0))
                .bg(t.accent_soft)
                .border_b_1()
                .border_color(t.accent_border)
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .flex_shrink_0()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .min_w_0()
                        .flex_1()
                        .child(
                            svg()
                                .path("icons/alert.svg")
                                .size(px(14.5))
                                .text_color(t.accent)
                                .flex_shrink_0(),
                        )
                        .child(
                            div()
                                .text_size(px(12.0))
                                .text_color(t.text_primary)
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .child(notice),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .flex_shrink_0()
                        .child(
                            div()
                                .id("session-expired-relogin-btn")
                                .px(px(11.0))
                                .py(px(3.5))
                                .rounded(px(6.0))
                                .bg(t.accent)
                                .text_color(t.accent_text)
                                .text_size(px(11.5))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .cursor_pointer()
                                .hover(|s| s.bg(t.accent_hover))
                                .on_mouse_down(
                                    gpui::MouseButton::Left,
                                    cx.listener(|this, _: &gpui::MouseDownEvent, _, cx| {
                                        this.open_login_modal(cx);
                                    }),
                                )
                                .child("重新登录"),
                        )
                        .child(
                            div()
                                .id("session-expired-dismiss-btn")
                                .size(px(22.0))
                                .rounded(px(5.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .text_color(t.text_muted)
                                .hover(|s| s.bg(t.card_hover).text_color(t.text_primary))
                                .on_mouse_down(
                                    gpui::MouseButton::Left,
                                    cx.listener(|this, _: &gpui::MouseDownEvent, _, cx| {
                                        this.session_expired_notice = None;
                                        cx.notify();
                                    }),
                                )
                                .child(
                                    svg()
                                        .path("icons/x.svg")
                                        .size(px(12.0))
                                        .text_color(t.text_muted),
                                ),
                        ),
                ),
        )
    }

    fn render_toast(&self) -> Option<impl IntoElement> {
        if self.toast_message.is_empty() {
            return None;
        }
        let t = self.theme;
        let (bg, border, fg, icon) = match self.toast_type {
            ToastType::Error => {
                if t.is_dark() {
                    (
                        rgba(0x2a1618f5).into(),
                        rgba(0xf04d5266).into(),
                        rgba(0xff8a8eff).into(),
                        "icons/alert.svg",
                    )
                } else {
                    (
                        rgba(0xfff1f2fa).into(),
                        rgba(0xe6434859).into(),
                        rgba(0xd4353aff).into(),
                        "icons/alert.svg",
                    )
                }
            }
            ToastType::Success => (t.popover_bg, t.accent_border, t.accent, "icons/check.svg"),
            ToastType::Info => (t.popover_bg, t.border, t.text_primary, "icons/info.svg"),
        };

        Some(
            div()
                .absolute()
                .top(px(54.0))
                .left_0()
                .right_0()
                .flex()
                .justify_center()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .px(px(16.0))
                        .py(px(8.0))
                        .rounded(px(999.0))
                        .bg(bg)
                        .border_1()
                        .border_color(border)
                        .text_size(px(12.0))
                        .text_color(fg)
                        .child(svg().path(icon).size(px(14.0)).text_color(fg))
                        .child(self.toast_message.clone()),
                ),
        )
    }
}

impl Drop for CloudMusicApp {
    fn drop(&mut self) {
        if let Ok(guard) = self.desktop_lyrics_state.lock() {
            if let Some(pos) = guard.origin {
                self.persisted.desktop_lyrics_origin = Some(pos);
            }
        }
        save_state(&self.persisted);
        if let Some(stream) = self.active_audio_stream.take() {
            stream.cancel();
        }
        self.audio.stop();
        if let Some(path) = self.active_audio_file.take() {
            let _ = std::fs::remove_file(path);
        }
    }
}

impl Render for CloudMusicApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Release GPU sprite atlas memory for any evicted / replaced images
        for evicted in self.images.take_evicted() {
            let _ = window.drop_image(evicted);
        }
        // Release rotated vinyl cover frame immediately when vinyl player is closed
        if !self.is_vinyl_open {
            if let Some(old) = self.vinyl_cover_rotated.take() {
                let _ = window.drop_image(old);
            }
            self.vinyl_cover_cache_key = None;
        }

        let t = self.theme;
        let vinyl_open = self.is_vinyl_open;

        // Skip building & laying out the hidden main shell while the opaque full-screen vinyl view is open
        let main_shell = if !vinyl_open {
            let main_view = match self.current_view {
                NavView::Discover => self.render_discover(cx).into_any_element(),
                NavView::Toplist => self.render_toplist(cx).into_any_element(),
                NavView::XiaoMa => self.render_xiaoma(cx).into_any_element(),
                NavView::Search => self.render_search(cx).into_any_element(),
                NavView::PlaylistDetail => self.render_playlist_detail(cx).into_any_element(),
                NavView::Liked => {
                    let songs = self.computed_liked_songs();
                    let sub = format!(
                        "红心珍藏 · 共 {} 首{}",
                        songs.len(),
                        if self.is_syncing_liked {
                            " (正在同步云端...)"
                        } else {
                            ""
                        }
                    );
                    self.render_tracklist(
                        "我喜欢的音乐",
                        &sub,
                        &songs,
                        "暂无喜爱的音乐，遇到心动歌曲点击红心收藏，或登录网易云同步",
                        cx,
                    )
                    .into_any_element()
                }
                NavView::History => {
                    let songs = self.history.clone();
                    self.render_tracklist(
                        "最近播放记录",
                        "重温不久前聆听的时光",
                        &songs,
                        "暂无最近播放记录",
                        cx,
                    )
                    .into_any_element()
                }
            };

            Some(
                div()
                    .size_full()
                    .flex()
                    // Left Sidebar
                    .child(self.render_sidebar(cx))
                    // Right Workspace (TitleBar + Scrollable Main + PlayerBar)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .flex()
                            .flex_col()
                            .relative()
                            .overflow_hidden()
                            .bg(t.app_bg)
                            .child(self.render_titlebar(window, cx))
                            .children(self.render_session_expired_banner(cx))
                            .child(
                                div()
                                    .id("main-scroll-area")
                                    .track_scroll(&self.main_scroll)
                                    .flex_1()
                                    .min_h_0()
                                    .overflow_y_scroll()
                                    .bg(t.app_bg)
                                    .on_mouse_down(
                                        gpui::MouseButton::Left,
                                        cx.listener(|this, _: &gpui::MouseDownEvent, window, cx| {
                                            let had_popover = this.is_quality_menu_open
                                                || this.is_volume_open
                                                || this.is_hot_search_open
                                                || this.is_account_menu_open;
                                            if had_popover {
                                                this.close_popovers();
                                                cx.notify();
                                            }
                                            if !this.root_focus.is_focused(window) {
                                                this.root_focus.focus(window);
                                            }
                                        }),
                                    )
                                    .child(main_view),
                            )
                            .child(self.render_player_bar(cx)),
                    ),
            )
        } else {
            None
        };

        div()
            .id("cloudmusic-root")
            .on_key_down(cx.listener(Self::on_global_key_down))
            .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
                if this.is_dragging_progress {
                    let b = this.progress_bounds.get();
                    if f32::from(b.size.width) > 1.0 {
                        let ratio = ((f32::from(event.position.x) - f32::from(b.origin.x))
                            / f32::from(b.size.width))
                        .clamp(0.0, 1.0) as f64;
                        this.drag_progress_ratio = ratio;
                        cx.notify();
                    }
                } else if this.is_dragging_volume {
                    let b = this.volume_bounds.get();
                    if f32::from(b.size.height) > 1.0 {
                        let ratio = (1.0
                            - (f32::from(event.position.y) - f32::from(b.origin.y))
                                / f32::from(b.size.height))
                        .clamp(0.0, 1.0);
                        this.set_volume(ratio, cx);
                    }
                }
            }))
            .on_mouse_up(
                gpui::MouseButton::Left,
                cx.listener(|this, _: &gpui::MouseUpEvent, _, cx| {
                    if this.is_dragging_progress {
                        this.is_dragging_progress = false;
                        let target = this.drag_progress_ratio * this.duration;
                        this.seek(target, cx);
                    }
                    if this.is_dragging_volume {
                        this.is_dragging_volume = false;
                        this.is_volume_open = false;
                        cx.notify();
                    }
                }),
            )
            .on_mouse_up_out(
                gpui::MouseButton::Left,
                cx.listener(|this, _: &gpui::MouseUpEvent, _, cx| {
                    if this.is_dragging_progress {
                        this.is_dragging_progress = false;
                        let target = this.drag_progress_ratio * this.duration;
                        this.seek(target, cx);
                    }
                    if this.is_dragging_volume {
                        this.is_dragging_volume = false;
                        this.is_volume_open = false;
                        cx.notify();
                    }
                }),
            )
            .relative()
            .size_full()
            .flex()
            .bg(t.app_bg)
            .text_color(t.text_primary)
            .font_family("Microsoft YaHei UI")
            .overflow_hidden()
            // Zero-size focus anchor so root_focus never intercepts WM_NCLBUTTONDOWN on titlebar drag/controls
            .child(div().id("root-focus-anchor").size_0().track_focus(&self.root_focus))
            .children(main_shell)
            // Overlays
            .when(self.is_queue_open, |el| el.child(self.render_queue_drawer(cx)))
            .when(vinyl_open, |el| {
                el.child(self.render_vinyl_player(window, cx))
            })
            .when(self.is_settings_open, |el| el.child(self.render_settings_modal(cx)))
            .when(self.is_login_open, |el| el.child(self.render_login_modal(cx)))
            .children(self.render_toast())
    }
}
