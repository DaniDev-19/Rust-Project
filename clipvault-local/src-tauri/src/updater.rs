#[tauri::command]
pub fn is_appimage() -> bool {
    #[cfg(target_os = "linux")]
    {
        std::env::var_os("APPIMAGE").is_some()
    }

    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}
