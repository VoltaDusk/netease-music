#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod app;
mod audio;
mod images;
mod models;
mod storage;
mod theme;
mod ui;

use crate::app::CloudMusicApp;
use crate::ui::icons::AppAssets;
use gpui::{
    App, Application, Bounds, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size,
};

fn main() {
    std::panic::set_hook(Box::new(|info| {
        if let Some(proj) = directories::ProjectDirs::from("com", "netease", "cloudmusic-gpui") {
            let dir = proj.config_dir();
            let _ = std::fs::create_dir_all(dir);
            let _ = std::fs::write(dir.join("last_panic.txt"), format!("{info}"));
        }
    }));

    Application::new()
        .with_assets(AppAssets)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1060.0), px(690.0)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(900.0), px(640.0))),
                titlebar: Some(TitlebarOptions {
                    title: Some("云音乐".into()),
                    appears_transparent: true,
                    traffic_light_position: None,
                }),
                focus: true,
                show: true,
                ..Default::default()
            };

            let main_win = cx
                .open_window(options, |window, cx| {
                    let app_entity = cx.new(|cx| CloudMusicApp::new(window, cx));
                    let app_for_close = app_entity.downgrade();
                    window.on_window_should_close(cx, move |_window, cx| {
                        if let Some(app) = app_for_close.upgrade() {
                            let _ = app.update(cx, |a, cx| {
                                a.shutdown_cleanup(cx);
                            });
                        }
                        cx.quit();
                        true
                    });
                    app_entity
                })
                .expect("Failed to open CloudMusic GPUI window");
            let main_win_id = main_win.window_id();

            cx.on_window_closed(move |cx| {
                let remaining = cx.windows();
                if remaining.is_empty() {
                    cx.quit();
                    return;
                }
                let main_alive = remaining.iter().any(|w| w.window_id() == main_win_id);
                if !main_alive {
                    for win in remaining {
                        let _ = win.update(cx, |_, window, _| window.remove_window());
                    }
                    cx.quit();
                }
            })
            .detach();

            cx.activate(true);
        });
}
