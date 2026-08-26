use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Emitter, Manager,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use base64::Engine as _;

mod gmail;

const TRAY_TOGGLE_EVENT: &str = "todobar-tray-toggle";
const TRAY_SETTINGS_EVENT: &str = "todobar-tray-settings";

#[derive(serde::Serialize)]
pub struct StartMenuApp {
    pub name: String,
    pub path: String,
}

fn collect_shortcut_paths(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();

        if path.is_dir() {
            collect_shortcut_paths(&path, out);
        } else if path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("lnk"))
        {
            out.push(path);
        }
    }
}

fn start_menu_program_dirs() -> Vec<std::path::PathBuf> {
    [
        std::env::var("ProgramData").ok().map(|program_data| {
            std::path::PathBuf::from(program_data)
                .join("Microsoft/Windows/Start Menu/Programs")
        }),
        std::env::var("APPDATA").ok().map(|app_data| {
            std::path::PathBuf::from(app_data)
                .join("Microsoft/Windows/Start Menu/Programs")
        }),
    ]
    .into_iter()
    .flatten()
    .collect()
}

#[tauri::command]
async fn list_start_menu_apps() -> Vec<StartMenuApp> {
    let mut shortcut_paths: Vec<std::path::PathBuf> = Vec::new();

    for dir in start_menu_program_dirs() {
        collect_shortcut_paths(&dir, &mut shortcut_paths);
    }

    let mut seen_names: std::collections::HashMap<String, ()> =
        std::collections::HashMap::new();
    let mut apps: Vec<StartMenuApp> = Vec::new();

    for path in shortcut_paths {
        let Some(file_stem) = path.file_stem().and_then(|stem| stem.to_str()) else {
            continue;
        };

        let key = file_stem.to_lowercase();

        if seen_names.insert(key, ()).is_none() {
            apps.push(StartMenuApp {
                name: file_stem.to_string(),
                path: path.to_string_lossy().to_string(),
            });
        }
    }

    apps.sort_by(|left, right| left.name.to_lowercase().cmp(&right.name.to_lowercase()));
    apps
}

#[tauri::command]
async fn open_app_path(path: String) -> Result<(), String> {
    let target = std::path::PathBuf::from(&path);

    if !target.exists() {
        return Err("file not found".to_string());
    }

    let extension = target
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    if extension != "lnk" && extension != "exe" {
        return Err("only .lnk and .exe can be launched".to_string());
    }

    open::that(target.as_os_str()).map_err(|error| error.to_string())
}

#[tauri::command]
async fn extract_app_icon(path: String) -> Result<String, String> {
    let target = std::path::PathBuf::from(&path);

    if !target.exists() {
        return Err("file not found".to_string());
    }

    let escaped_path = path.replace('\'', "''");
    let script = format!(
        "$ErrorActionPreference='Stop'; Add-Type -AssemblyName System.Drawing; \
         $p='{escaped_path}'; \
         try {{ $t=(New-Object -ComObject WScript.Shell).CreateShortcut($p).TargetPath }} catch {{ $t=$null }}; \
         if ($t -and (Test-Path $t) -and [System.IO.Path]::GetExtension($t) -ieq '.exe') {{ $p=$t }}; \
         $i=[System.Drawing.Icon]::ExtractAssociatedIcon($p); \
         $b=$i.ToBitmap(); \
         $m=New-Object System.IO.MemoryStream; \
         $b.Save($m,[System.Drawing.Imaging.ImageFormat]::Png); \
         [Convert]::ToBase64String($m.ToArray())",
    );

    let encoded_script: Vec<u8> = script
        .encode_utf16()
        .flat_map(|unit| unit.to_le_bytes())
        .collect();
    let encoded = base64::engine::general_purpose::STANDARD.encode(encoded_script);

    let output = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-EncodedCommand", &encoded])
        .output()
        .map_err(|error| error.to_string())?;

    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr)
            .lines()
            .last()
            .unwrap_or("icon extraction failed")
            .to_string());
    }

    let png_base64 = String::from_utf8_lossy(&output.stdout).trim().to_string();

    if png_base64.is_empty() {
        return Err("icon extraction returned nothing".to_string());
    }

    Ok(format!("data:image/png;base64,{png_base64}"))
}

fn focus_main_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_always_on_top(true);
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn emit_to_main(app: &tauri::AppHandle, event: &str) {
    focus_main_window(app);
    let _ = app.emit_to("main", event, ());
}

#[tauri::command]
fn open_external(url: String) -> Result<(), String> {
    let parsed = url::Url::parse(&url).map_err(|error| error.to_string())?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err("only http and https URLs can be opened".to_string());
    }

    open::that(parsed.as_str()).map_err(|error| error.to_string())
}

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let toggle = MenuItem::with_id(
        app,
        "toggle",
        "Open / Close Todobar",
        true,
        Some("Alt+T"),
    )?;
    let settings = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit Todobar", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&toggle, &settings, &quit])?;
    let icon = app.default_window_icon().cloned();

    let mut tray = TrayIconBuilder::with_id("todobar")
        .tooltip("Todobar")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "toggle" => emit_to_main(app, TRAY_TOGGLE_EVENT),
            "settings" => emit_to_main(app, TRAY_SETTINGS_EVENT),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            ) {
                emit_to_main(tray.app_handle(), TRAY_TOGGLE_EVENT);
            }
        });

    if let Some(icon) = icon {
        tray = tray.icon(icon);
    }

    tray.build(app)?;
    Ok(())
}

fn setup_global_shortcuts(app: &tauri::App) {
    for shortcut in ["Alt+T", "Alt+Shift+T"] {
        let result = app
            .global_shortcut()
            .on_shortcut(shortcut, move |app, _shortcut, event| {
                if event.state() == ShortcutState::Pressed {
                    emit_to_main(app, TRAY_TOGGLE_EVENT);
                }
            });

        if let Err(error) = result {
            eprintln!("failed to register global shortcut {shortcut}: {error}");
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_always_on_top(true);
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            gmail::gmail_connect,
            gmail::gmail_disconnect,
            gmail::gmail_fetch_unread,
            gmail::gmail_status,
            open_external,
            list_start_menu_apps,
            open_app_path,
            extract_app_icon,
        ])
        .setup(|app| {
            setup_tray(app)?;
            setup_global_shortcuts(app);

            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_decorations(false);
                let _ = window.set_resizable(false);
                let _ = window.set_always_on_top(true);
                let _ = window.set_skip_taskbar(true);
                let _ = window.set_background_color(Some(tauri::utils::config::Color(0, 0, 0, 0)));

                let monitor = window
                    .cursor_position()
                    .ok()
                    .and_then(|position| {
                        window
                            .monitor_from_point(position.x, position.y)
                            .ok()
                            .flatten()
                    })
                    .or_else(|| window.current_monitor().ok().flatten());

                if let Some(monitor) = monitor {
                    let monitor_size = monitor.size();
                    let monitor_position = monitor.position();
                    let scale_factor = monitor.scale_factor();
                    let window_width = (442.0_f64 * scale_factor).round() as u32;
                    let tab_width = (42.0_f64 * scale_factor).round() as u32;
                    let closed_offset = (2.0_f64 * scale_factor).round() as i32;

                    let _ = window
                        .set_size(tauri::PhysicalSize::new(window_width, monitor_size.height));
                    let _ = window.set_position(tauri::PhysicalPosition::new(
                        monitor_position.x + monitor_size.width as i32 - tab_width as i32
                            + closed_offset,
                        monitor_position.y,
                    ));
                }
            }

            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_menu_scan_finds_shortcuts() {
        let apps = tauri::async_runtime::block_on(list_start_menu_apps());

        println!("scanned {} start menu apps", apps.len());

        for app in apps.iter().take(5) {
            println!("  sample: {} -> {}", app.name, app.path);
        }

        assert!(
            !apps.is_empty(),
            "expected at least one Start Menu shortcut on this machine"
        );
        assert!(
            apps.iter().all(|app| app.path.to_lowercase().ends_with(".lnk")),
            "every scanned entry must be a .lnk path"
        );
    }
}
