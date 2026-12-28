// cursor.rs: swaps the Windows pointer for the toy mouse, and puts it back
use std::{ffi::c_void, ptr};
use tauri::WebviewWindow;

const SIZE: i32 = 48;

#[repr(C)]
struct IconInfo {
    is_icon: i32,
    hotspot_x: u32,
    hotspot_y: u32,
    mask: isize,
    color: isize,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn CreateIconIndirect(info: *const IconInfo) -> isize;
    fn SetSystemCursor(cursor: isize, id: u32) -> i32;
    fn SystemParametersInfoW(action: u32, param: u32, data: *mut c_void, ini: u32) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateBitmap(width: i32, height: i32, planes: u32, bits: u32, data: *const c_void) -> isize;
    fn DeleteObject(object: isize) -> i32;
}

// Reloads the user's own pointers from their Windows settings
pub fn restore() {
    unsafe { SystemParametersInfoW(0x0057, 0, ptr::null_mut(), 0) };
}

#[tauri::command]
pub fn reset_cursor() {
    restore();
}

#[tauri::command]
pub fn set_mouse_cursor(window: WebviewWindow, mut pixels: Vec<u8>) -> Result<(), String> {
    if !window.is_visible().unwrap_or(false) {
        restore();
        return Ok(());
    }
    if pixels.len() != (SIZE * SIZE * 4) as usize {
        return Err("Wrong cursor image size".into());
    }
    pixels.chunks_exact_mut(4).for_each(|p| p.swap(0, 2)); // Windows wants BGRA
    let empty = [0u8; (SIZE * SIZE / 8) as usize];
    // The normal arrow, and the hand shown over Mimi
    for id in [32512, 32649] {
        unsafe {
            let color = CreateBitmap(SIZE, SIZE, 1, 32, pixels.as_ptr().cast());
            let mask = CreateBitmap(SIZE, SIZE, 1, 1, empty.as_ptr().cast());
            let info = IconInfo { is_icon: 0, hotspot_x: 2, hotspot_y: 2, mask, color };
            let cursor = CreateIconIndirect(&info);
            DeleteObject(color);
            DeleteObject(mask);
            if cursor == 0 || SetSystemCursor(cursor, id) == 0 {
                restore();
                return Err("Windows would not change the pointer".into());
            }
        }
    }
    Ok(())
}