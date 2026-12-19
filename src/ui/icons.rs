use gpui::{AssetSource, Result, SharedString};
use std::borrow::Cow;

pub struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let bytes: Option<&'static [u8]> = match path {
            "icons/house.svg" => Some(ICON_HOUSE.as_bytes()),
            "icons/trending.svg" => Some(ICON_TRENDING.as_bytes()),
            "icons/star.svg" => Some(ICON_STAR.as_bytes()),
            "icons/heart.svg" => Some(ICON_HEART.as_bytes()),
            "icons/heart-filled.svg" => Some(ICON_HEART_FILLED.as_bytes()),
            "icons/history.svg" => Some(ICON_HISTORY.as_bytes()),
            "icons/search.svg" => Some(ICON_SEARCH.as_bytes()),
            "icons/x.svg" => Some(ICON_X.as_bytes()),
            "icons/disc.svg" => Some(ICON_DISC.as_bytes()),
            "icons/settings.svg" => Some(ICON_SETTINGS.as_bytes()),
            "icons/sun.svg" => Some(ICON_SUN.as_bytes()),
            "icons/moon.svg" => Some(ICON_MOON.as_bytes()),
            "icons/logout.svg" => Some(ICON_LOGOUT.as_bytes()),
            "icons/user.svg" => Some(ICON_USER.as_bytes()),
            "icons/play.svg" => Some(ICON_PLAY.as_bytes()),
            "icons/pause.svg" => Some(ICON_PAUSE.as_bytes()),
            "icons/skip-back.svg" => Some(ICON_SKIP_BACK.as_bytes()),
            "icons/skip-forward.svg" => Some(ICON_SKIP_FORWARD.as_bytes()),
            "icons/repeat.svg" => Some(ICON_REPEAT.as_bytes()),
            "icons/repeat-one.svg" => Some(ICON_REPEAT_ONE.as_bytes()),
            "icons/shuffle.svg" => Some(ICON_SHUFFLE.as_bytes()),
            "icons/volume.svg" => Some(ICON_VOLUME.as_bytes()),
            "icons/volume-mute.svg" => Some(ICON_VOLUME_MUTE.as_bytes()),
            "icons/queue.svg" => Some(ICON_QUEUE.as_bytes()),
            "icons/comment.svg" => Some(ICON_COMMENT.as_bytes()),
            "icons/minus.svg" => Some(ICON_MINUS.as_bytes()),
            "icons/square.svg" => Some(ICON_SQUARE.as_bytes()),
            "icons/restore.svg" => Some(ICON_RESTORE.as_bytes()),
            "icons/chevron-left.svg" => Some(ICON_CHEVRON_LEFT.as_bytes()),
            "icons/chevron-right.svg" => Some(ICON_CHEVRON_RIGHT.as_bytes()),
            "icons/chevron-down.svg" => Some(ICON_CHEVRON_DOWN.as_bytes()),
            "icons/arrow-left.svg" => Some(ICON_ARROW_LEFT.as_bytes()),
            "icons/arrow-right.svg" => Some(ICON_ARROW_RIGHT.as_bytes()),
            "icons/clock.svg" => Some(ICON_CLOCK.as_bytes()),
            "icons/headphones.svg" => Some(ICON_HEADPHONES.as_bytes()),
            "icons/trash.svg" => Some(ICON_TRASH.as_bytes()),
            "icons/thumb.svg" => Some(ICON_THUMB.as_bytes()),
            "icons/flame.svg" => Some(ICON_FLAME.as_bytes()),
            "icons/refresh.svg" => Some(ICON_REFRESH.as_bytes()),
            "icons/server.svg" => Some(ICON_SERVER.as_bytes()),
            "icons/globe.svg" => Some(ICON_GLOBE.as_bytes()),
            "icons/qr.svg" => Some(ICON_QR.as_bytes()),
            "icons/key.svg" => Some(ICON_KEY.as_bytes()),
            "icons/music.svg" => Some(ICON_MUSIC.as_bytes()),
            "icons/check.svg" => Some(ICON_CHECK.as_bytes()),
            "icons/alert.svg" => Some(ICON_ALERT.as_bytes()),
            "icons/info.svg" => Some(ICON_INFO.as_bytes()),
            "icons/bars.svg" => Some(ICON_BARS.as_bytes()),
            "icons/wave.svg" => Some(ICON_WAVE.as_bytes()),
            "icons/lock.svg" => Some(ICON_LOCK.as_bytes()),
            "icons/unlock.svg" => Some(ICON_UNLOCK.as_bytes()),
            _ => None,
        };
        Ok(bytes.map(Cow::Borrowed))
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

const ICON_HOUSE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M4 11l8-7 8 7"/><path d="M6 10v9h4v-5h4v5h4v-9"/></svg>"#;
const ICON_TRENDING: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><polyline points="3 17 9 11 13 15 21 7"/><polyline points="15 7 21 7 21 13"/></svg>"#;
const ICON_STAR: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 3 15 9 21 10 16.5 14.5 17.6 21 12 18 6.4 21 7.5 14.5 3 10 9 9 12 3"/></svg>"#;
const ICON_HEART: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M12 20.5s-7.5-4.8-9-9.5C1.8 7.5 4.2 4 7.7 4c1.9 0 3.4 1 4.3 2.4C12.9 5 14.4 4 16.3 4 19.8 4 22.2 7.5 21 11c-1.5 4.7-9 9.5-9 9.5z"/></svg>"#;
const ICON_HEART_FILLED: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="currentColor"><path d="M12 20.5s-7.5-4.8-9-9.5C1.8 7.5 4.2 4 7.7 4c1.9 0 3.4 1 4.3 2.4C12.9 5 14.4 4 16.3 4 19.8 4 22.2 7.5 21 11c-1.5 4.7-9 9.5-9 9.5z"/></svg>"#;
const ICON_HISTORY: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M4 12a8 8 0 1 0 2.5-5.8L4 8.5"/><polyline points="4 4 4 8.5 8.5 8.5"/><polyline points="12 7.5 12 12 15 14"/></svg>"#;
const ICON_SEARCH: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="7"/><line x1="16.5" y1="16.5" x2="21" y2="21"/></svg>"#;
const ICON_X: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="6" y1="6" x2="18" y2="18"/><line x1="18" y1="6" x2="6" y2="18"/></svg>"#;
const ICON_DISC: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"><circle cx="12" cy="12" r="9"/><circle cx="12" cy="12" r="2.6"/><path d="M12 6.5a5.5 5.5 0 0 1 4.5 2.4"/></svg>"#;
const ICON_SETTINGS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="3"/><path d="M10.4 3.2h3.2l.6 2.3a6.8 6.8 0 0 1 1.7.9l2.2-.8 1.6 2.8-1.7 1.6a6.8 6.8 0 0 1 0 4l1.7 1.6-1.6 2.8-2.2-.8a6.8 6.8 0 0 1-1.7.9l-.6 2.3h-3.2l-.6-2.3a6.8 6.8 0 0 1-1.7-.9l-2.2.8-1.6-2.8 1.7-1.6a6.8 6.8 0 0 1 0-4L4.3 8.4l1.6-2.8 2.2.8a6.8 6.8 0 0 1 1.7-.9l.6-2.3z"/></svg>"#;
const ICON_SUN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"><circle cx="12" cy="12" r="4"/><line x1="12" y1="3" x2="12" y2="5"/><line x1="12" y1="19" x2="12" y2="21"/><line x1="3" y1="12" x2="5" y2="12"/><line x1="19" y1="12" x2="21" y2="12"/><line x1="5.6" y1="5.6" x2="7.1" y2="7.1"/><line x1="16.9" y1="16.9" x2="18.4" y2="18.4"/><line x1="18.4" y1="5.6" x2="16.9" y2="7.1"/><line x1="7.1" y1="16.9" x2="5.6" y2="18.4"/></svg>"#;
const ICON_MOON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M20 14.5A8.2 8.2 0 0 1 9.5 4a8.2 8.2 0 1 0 10.5 10.5z"/></svg>"#;
const ICON_LOGOUT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M10 4H5v16h5"/><polyline points="15 8 20 12 15 16"/><line x1="20" y1="12" x2="9" y2="12"/></svg>"#;
const ICON_USER: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"><circle cx="12" cy="8.5" r="4"/><path d="M4.5 20a7.5 7.5 0 0 1 15 0"/></svg>"#;
const ICON_PLAY: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="currentColor"><polygon points="7 5 19 12 7 19 7 5"/></svg>"#;
const ICON_PAUSE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="currentColor"><rect x="6" y="5" width="4.2" height="14" rx="1"/><rect x="13.8" y="5" width="4.2" height="14" rx="1"/></svg>"#;
const ICON_SKIP_BACK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="currentColor"><rect x="5" y="5.5" width="2.4" height="13" rx="0.8"/><polygon points="18.5 5.5 9 12 18.5 18.5 18.5 5.5"/></svg>"#;
const ICON_SKIP_FORWARD: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="currentColor"><rect x="16.6" y="5.5" width="2.4" height="13" rx="0.8"/><polygon points="5.5 5.5 15 12 5.5 18.5 5.5 5.5"/></svg>"#;
const ICON_REPEAT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><polyline points="17 3 21 7 17 11"/><path d="M3 11V9a2 2 0 0 1 2-2h16"/><polyline points="7 21 3 17 7 13"/><path d="M21 13v2a2 2 0 0 1-2 2H3"/></svg>"#;
const ICON_REPEAT_ONE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><polyline points="17 3 21 7 17 11"/><path d="M3 11V9a2 2 0 0 1 2-2h16"/><polyline points="7 21 3 17 7 13"/><path d="M21 13v2a2 2 0 0 1-2 2H3"/><path d="M11.5 10.5l1-.8v4.6"/></svg>"#;
const ICON_SHUFFLE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><polyline points="16 4 21 4 21 9"/><line x1="4" y1="20" x2="21" y2="4"/><polyline points="21 15 21 20 16 20"/><line x1="14.5" y1="13.5" x2="21" y2="20"/><line x1="4" y1="4" x2="9.5" y2="9.5"/></svg>"#;
const ICON_VOLUME: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><polygon points="4 9.5 8.5 9.5 13.5 5.5 13.5 18.5 8.5 14.5 4 14.5 4 9.5"/><path d="M16.8 8.8a4.8 4.8 0 0 1 0 6.4"/><path d="M19.5 6a8.5 8.5 0 0 1 0 12"/></svg>"#;
const ICON_VOLUME_MUTE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><polygon points="4 9.5 8.5 9.5 13.5 5.5 13.5 18.5 8.5 14.5 4 14.5 4 9.5"/><line x1="16.5" y1="9" x2="21.5" y2="15"/><line x1="21.5" y1="9" x2="16.5" y2="15"/></svg>"#;
const ICON_QUEUE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"><line x1="4" y1="6.5" x2="19" y2="6.5"/><line x1="4" y1="12" x2="19" y2="12"/><line x1="4" y1="17.5" x2="13" y2="17.5"/><circle cx="17.5" cy="17.5" r="2.2"/></svg>"#;
const ICON_COMMENT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M4 5.5h16v11H9l-5 3.5v-14.5z"/></svg>"#;
const ICON_MINUS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="5" y1="12" x2="19" y2="12"/></svg>"#;
const ICON_SQUARE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"><rect x="5.5" y="5.5" width="13" height="13" rx="1.5"/></svg>"#;
const ICON_RESTORE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"><rect x="5" y="8" width="11" height="11" rx="1.4"/><path d="M8.5 8V6a1.4 1.4 0 0 1 1.4-1.4H18a1.4 1.4 0 0 1 1.4 1.4v8.1a1.4 1.4 0 0 1-1.4 1.4H16"/></svg>"#;
const ICON_CHEVRON_LEFT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="15 6 9 12 15 18"/></svg>"#;
const ICON_CHEVRON_RIGHT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="9 6 15 12 9 18"/></svg>"#;
const ICON_CHEVRON_DOWN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="6 9 12 15 18 9"/></svg>"#;
const ICON_ARROW_LEFT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><line x1="19" y1="12" x2="5" y2="12"/><polyline points="11 6 5 12 11 18"/></svg>"#;
const ICON_ARROW_RIGHT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><line x1="5" y1="12" x2="19" y2="12"/><polyline points="13 6 19 12 13 18"/></svg>"#;
const ICON_CLOCK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"><circle cx="12" cy="12" r="8.5"/><polyline points="12 7.5 12 12 15.5 13.5"/></svg>"#;
const ICON_HEADPHONES: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M4 14v-2a8 8 0 0 1 16 0v2"/><rect x="3.5" y="13.5" width="3.5" height="6" rx="1.5"/><rect x="17" y="13.5" width="3.5" height="6" rx="1.5"/></svg>"#;
const ICON_TRASH: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><line x1="4" y1="6.5" x2="20" y2="6.5"/><path d="M9 6.5V4.5h6v2"/><path d="M6.5 6.5l1 13h9l1-13"/></svg>"#;
const ICON_THUMB: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M7 10.5v9H4v-9h3z"/><path d="M7 10.5l4-6.5a1.8 1.8 0 0 1 2.5 2l-1 4h6.5a1.8 1.8 0 0 1 1.7 2.3l-1.5 5.4a2 2 0 0 1-1.9 1.5H7"/></svg>"#;
const ICON_FLAME: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M12.2 3.5c3.2 3.4 6 6.4 6 10.5a6.2 6.2 0 1 1-12.4 0c0-2.5 1.2-4.7 2.8-6.4.1 1.5.9 2.6 2 3.1-.5-2.6.2-5 1.6-7.2z"/></svg>"#;
const ICON_REFRESH: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M20 12a8 8 0 1 1-2.3-5.6L20 8.5"/><polyline points="20 4 20 8.5 15.5 8.5"/></svg>"#;
const ICON_SERVER: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><rect x="3.5" y="4" width="17" height="6.5" rx="1.8"/><rect x="3.5" y="13.5" width="17" height="6.5" rx="1.8"/><circle cx="7.5" cy="7.25" r="0.8" fill="currentColor"/><circle cx="7.5" cy="16.75" r="0.8" fill="currentColor"/></svg>"#;
const ICON_GLOBE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"><circle cx="12" cy="12" r="8.5"/><ellipse cx="12" cy="12" rx="3.8" ry="8.5"/><line x1="3.8" y1="12" x2="20.2" y2="12"/></svg>"#;
const ICON_QR: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"><rect x="4" y="4" width="6" height="6"/><rect x="14" y="4" width="6" height="6"/><rect x="4" y="14" width="6" height="6"/><rect x="14" y="14" width="2.5" height="2.5"/><rect x="17.5" y="17.5" width="2.5" height="2.5"/></svg>"#;
const ICON_KEY: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><circle cx="8" cy="12" r="4"/><line x1="12" y1="12" x2="21" y2="12"/><line x1="17" y1="12" x2="17" y2="15.5"/><line x1="20" y1="12" x2="20" y2="15"/></svg>"#;
const ICON_MUSIC: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M9 17.5V6l11-2v11.5"/><circle cx="6.5" cy="17.5" r="2.5"/><circle cx="17.5" cy="15.5" r="2.5"/></svg>"#;
const ICON_CHECK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><polyline points="5 12.5 10 17.5 19 7"/></svg>"#;
const ICON_ALERT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"><circle cx="12" cy="12" r="8.5"/><line x1="12" y1="8" x2="12" y2="12.5"/><circle cx="12" cy="16" r="0.8" fill="currentColor"/></svg>"#;
const ICON_INFO: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"><circle cx="12" cy="12" r="8.5"/><circle cx="12" cy="8.5" r="0.8" fill="currentColor"/><line x1="12" y1="11.5" x2="12" y2="16.5"/></svg>"#;
const ICON_BARS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="6" y1="18" x2="6" y2="11"/><line x1="12" y1="18" x2="12" y2="6"/><line x1="18" y1="18" x2="18" y2="9"/></svg>"#;
const ICON_WAVE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"><path d="M3 12c2-4 4-4 6 0s4 4 6 0 4-4 6 0"/></svg>"#;
const ICON_LOCK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><rect x="5" y="11" width="14" height="9" rx="2"/><path d="M8 11V7.5a4 4 0 0 1 8 0V11"/></svg>"#;
const ICON_UNLOCK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><rect x="5" y="11" width="14" height="9" rx="2"/><path d="M8 11V7.5a4 4 0 0 1 7.6-1.7"/></svg>"#;
