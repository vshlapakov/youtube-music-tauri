mod media;
mod tray;

const YOUTUBE_MUSIC_URL: &str = "https://music.youtube.com";

/// JavaScript injected into YouTube Music pages to expose playback controls.
/// Rust calls these functions via `webview.eval()` when media keys or tray
/// menu items are activated.
const INIT_SCRIPT: &str = r#"
if (window.location.origin === 'https://music.youtube.com') {
    window.__YTM_CONTROL__ = {
        playPause: function() {
            // Try the player bar button first, fall back to <video> element
            var btn = document.querySelector('#play-pause-button, tp-yt-paper-icon-button.play-pause-button');
            if (btn) { btn.click(); return; }
            var video = document.querySelector('video');
            if (video) { video.paused ? video.play() : video.pause(); }
        },
        next: function() {
            var btn = document.querySelector('.next-button, tp-yt-paper-icon-button.next-button');
            if (btn) btn.click();
        },
        prev: function() {
            var btn = document.querySelector('.previous-button, tp-yt-paper-icon-button.previous-button');
            if (btn) btn.click();
        }
    };
}
"#;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .setup(|app| {
            // Create the main window pointing to YouTube Music
            let url: url::Url = YOUTUBE_MUSIC_URL.parse().expect("Invalid YouTube Music URL");

            let window = tauri::webview::WebviewWindowBuilder::new(
                app,
                "main",
                tauri::WebviewUrl::External(url),
            )
            .title("YouTube Music")
            .inner_size(1280.0, 800.0)
            .min_inner_size(800.0, 600.0)
            .visible(false)
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
            .initialization_script(INIT_SCRIPT)
            .on_navigation(|url| {
                let host = url.host_str().unwrap_or("");
                host.ends_with("youtube.com")
                    || host.ends_with("google.com")
                    || host.ends_with("googleapis.com")
                    || host.ends_with("gstatic.com")
                    || host.ends_with("ytimg.com")
                    || host.ends_with("googlevideo.com")
                    || host.ends_with("ggpht.com")
            })
            .build()?;

            // Show the window after a short delay (window-state plugin restores position first)
            let win = window.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(500));
                let _ = win.show();
            });

            tray::setup_tray(app)?;
            media::setup_media_keys(app)?;

            Ok(())
        })
        .on_window_event(|window, event| {
            // Minimize to tray on close instead of quitting
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let _ = window.hide();
                api.prevent_close();
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
