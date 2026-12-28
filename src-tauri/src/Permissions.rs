// permissions.rs: what the user has allowed. Everything is off until switched on.
use std::{collections::BTreeSet, fs, path::PathBuf};
use tauri::{AppHandle, Manager, WebviewWindow};

fn file(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    Ok(dir.join("permissions"))
}

#[tauri::command]
pub fn get_permissions(app: AppHandle) -> Vec<String> {
    let text = file(&app).ok().and_then(|f| fs::read_to_string(f).ok()).unwrap_or_default();
    text.lines().map(String::from).collect()
}

#[tauri::command]
pub fn set_permission(app: AppHandle, window: WebviewWindow, name: String, allowed: bool) -> Result<(), String> {
    // Only the home window may change these, so the cat page can't grant itself access
    if window.label() != "home" {
        return Err("Change permissions on the home screen".into());
    }
    let mut set: BTreeSet<String> = get_permissions(app.clone()).into_iter().collect();
    if allowed { set.insert(name); } else { set.remove(&name); }
    let path = file(&app)?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    fs::write(path, set.into_iter().collect::<Vec<_>>().join("\n")).map_err(|e| e.to_string())
}

pub fn require(app: &AppHandle, name: &str) -> Result<(), String> {
    if get_permissions(app.clone()).iter().any(|p| p == name) {
        Ok(())
    } else {
        Err("Turn it on in Permissions on the home screen".into())
    }
}