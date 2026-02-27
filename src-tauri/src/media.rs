use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Shortcut, ShortcutState};

use crate::tray::eval_js;

pub fn setup_media_keys(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let app_handle = app.handle().clone();

    app.handle().plugin(
        tauri_plugin_global_shortcut::Builder::new()
            .with_handler(move |_app, shortcut, event| {
                if event.state != ShortcutState::Pressed {
                    return;
                }
                let js = match shortcut.key {
                    Code::MediaPlayPause => Some("window.__YTM_CONTROL__.playPause()"),
                    Code::MediaTrackNext => Some("window.__YTM_CONTROL__.next()"),
                    Code::MediaTrackPrevious => Some("window.__YTM_CONTROL__.prev()"),
                    _ => None,
                };
                if let Some(js) = js {
                    eval_js(&app_handle, js);
                }
            })
            .build(),
    )?;

    let handle = app.handle();
    let shortcuts = [
        Code::MediaPlayPause,
        Code::MediaTrackNext,
        Code::MediaTrackPrevious,
    ];

    for code in shortcuts {
        if let Err(e) = handle.global_shortcut().register(Shortcut::new(None, code)) {
            eprintln!("Failed to register media key {:?}: {}", code, e);
        }
    }

    Ok(())
}
