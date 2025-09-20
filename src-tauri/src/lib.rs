mod switch_gi;


#[tauri::command]
fn server_switch(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![server_switch,switch_gi::get_genshin,switch_gi::read_config,switch_gi::switch_config])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
