#[tauri::command]
fn get_server_host() -> String {
    let storage = std::env::var("HOME").unwrap_or(String::new());
    let host_file = std::path::PathBuf::from(storage).join(".incoder").join("server_host.txt");
    
    if let Ok(content) = std::fs::read_to_string(&host_file) {
        content
    } else {
        String::new()
    }
}

#[tauri::command]
fn set_server_host(host: String) -> bool {
    let storage = std::env::var("HOME").unwrap_or(String::new());
    let host_file = std::path::PathBuf::from(storage).join(".incoder").join("server_host.txt");
    
    std::fs::write(&host_file, host).is_ok()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_server_host,
            set_server_host
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
