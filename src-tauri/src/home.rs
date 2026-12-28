// home.rs: the home window, and the commands to launch, return and quit
use std::sync::atomic::{AtomicBool, Ordering};
use std::{fs, path::PathBuf};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{App, AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, Window, WindowEvent};

static PET_OUT: AtomicBool = AtomicBool::new(false);

// An empty file that records that the first launch has happened
fn marker(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|dir| dir.join("launched"))
}

fn tray(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    let home = MenuItem::with_id(app, "home", "Open home", true, None::<&str>)?;
    let cat = MenuItem::with_id(app, "cat", "Show or hide Mimi", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&home, &cat, &quit])?;
    TrayIconBuilder::new()
        .icon(app.default_window_icon().ok_or("Missing app icon")?.clone())
        .tooltip("Mimi")
        .menu(&menu)
        .show_menu_on_left_click(false) // left click opens home, right click shows the menu
        .on_menu_event(|app, event| match event.id.as_ref() {
            "home" => {
                let _ = show_home(app.clone());
            }
            "cat" => {
                if let Some(pet) = app.get_webview_window("main") {
                    let _ = if pet.is_visible().unwrap_or(false) { pet.hide() } else { pet.show() };
                }
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                let _ = show_home(tray.app_handle().clone());
            }
        })
        .build(app)?;
    Ok(())
}

// Ctrl+Alt+M calls the cat, or hides it
fn shortcut(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    app.handle().plugin(
        tauri_plugin_global_shortcut::Builder::new()
            .with_handler(|app, _, event| {
                if event.state() != ShortcutState::Pressed {
                    return;
                }
                if let Some(pet) = app.get_webview_window("main") {
                    if !PET_OUT.load(Ordering::Relaxed) {
                        let _ = launch_pet(app.clone());
                    } else if pet.is_visible().unwrap_or(false) {
                        let _ = pet.hide();
                    } else {
                        let _ = pet.show();
                    }
                }
            })
            .build(),
    )?;
    let keys = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyM);
    // Another program may already use it, which shouldn't stop Mimi from starting
    if let Err(err) = app.global_shortcut().register(keys) {
        eprintln!("Ctrl+Alt+M is unavailable: {err}");
    }
    Ok(())
}

pub fn setup(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    // After the first launch the cat comes straight out and home stays closed
    let first_run = !marker(app.handle()).is_some_and(|file| file.exists());
    PET_OUT.store(!first_run, Ordering::Relaxed);
    if let Some(pet) = app.get_webview_window("main") {
        pet.set_ignore_cursor_events(true)?;
    }
    WebviewWindowBuilder::new(app, "home", WebviewUrl::App("home.html".into()))
        .title("Mimi")
        .inner_size(720.0, 720.0)
        .min_inner_size(560.0, 640.0)
        .center()
        .visible(first_run)
        .build()?;
    tray(app)?;
    shortcut(app)?;
    Ok(())
}

// Closing the home window only hides it, and quits if no cat is out
pub fn on_window_event(window: &Window, event: &WindowEvent) {
    if window.label() != "home" {
        return;
    }
    if let WindowEvent::CloseRequested { api, .. } = event {
        api.prevent_close();
        let app = window.app_handle();
        if PET_OUT.load(Ordering::Relaxed) {
            let _ = window.hide();
        } else {
            app.exit(0);
        }
    }
}

#[tauri::command]
pub fn launch_pet(app: AppHandle) -> Result<(), String> {
    let pet = app.get_webview_window("main").ok_or("No pet window")?;
    // Reload so the cat picks up the chosen style
    PET_OUT.store(true, Ordering::Relaxed); // set before the page reloads
    pet.eval("location.reload()").map_err(|e| e.to_string())?;
    pet.show().map_err(|e| e.to_string())?;
    pet.set_always_on_top(true).map_err(|e| e.to_string())?;
    PET_OUT.store(true, Ordering::Relaxed);
    if let Some(file) = marker(&app) {
        if let Some(dir) = file.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let _ = fs::write(file, "");
    }
    if let Some(home) = app.get_webview_window("home") {
        home.hide().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn show_home(app: AppHandle) -> Result<(), String> {
    let home = app.get_webview_window("home").ok_or("No home window")?;
    home.show().map_err(|e| e.to_string())?;
    home.set_focus().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn quit_app(app: AppHandle) {
    app.exit(0);
}

#[tauri::command]
pub fn pet_out() -> bool {
    PET_OUT.load(Ordering::Relaxed)
}