mod apps;
mod cursor;
mod desktop;
mod home;
mod permissions;

#[repr(C)]
struct POINT {
    x: i32,
    y: i32,
}

unsafe extern "system" {
    fn GetCursorPos(lpPoint: *mut POINT) -> i32;
}

#[tauri::command]
fn set_ignore_cursor_events(window: tauri::Window, ignore: bool) -> Result<(), String> {
    window
        .set_ignore_cursor_events(ignore)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_cursor_pos() -> (i32, i32) {
    let mut pt = POINT { x: 0, y: 0 };
    unsafe {
        GetCursorPos(&mut pt);
    }
    (pt.x, pt.y)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    cursor::restore(); // in case the last run was force closed while chasing
    tauri::Builder::default()
        .manage(desktop::Desk::default())
        .setup(home::setup)
        .on_window_event(home::on_window_event)
        .invoke_handler(tauri::generate_handler![
            set_ignore_cursor_events,
            get_cursor_pos,
            apps::open_app,
            desktop::desktop_plan,
            desktop::desktop_apply,
            desktop::desktop_undo,
            home::launch_pet,
            home::pet_out,
            home::show_home,
            home::quit_app,
            permissions::get_permissions,
            permissions::set_permission,
            cursor::set_mouse_cursor,
            cursor::reset_cursor
        ])
        .build(tauri::generate_context!())
        .expect("error while running tauri application")
        .run(|_, event| {
            if let tauri::RunEvent::Exit = event {
                cursor::restore();
            }
        });
}