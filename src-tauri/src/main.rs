#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use tauri::Manager;

fn config_file_path(app: &tauri::AppHandle) -> PathBuf {
    let base = app
        .path()
        .app_data_dir()
        .unwrap_or_else(|_| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let _ = fs::create_dir_all(&base);
    base.join("storage_config.json")
}

fn resolve_data_dir(app: &tauri::AppHandle) -> PathBuf {
    let cfg_path = config_file_path(app);
    if let Ok(content) = fs::read_to_string(&cfg_path) {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&content) {
            if let Some(custom) = val.get("data_dir").and_then(|v| v.as_str()) {
                let p = PathBuf::from(custom);
                if !custom.trim().is_empty() {
                    let _ = fs::create_dir_all(&p);
                    return p;
                }
            }
        }
    }
    let default_dir = app
        .path()
        .app_data_dir()
        .unwrap_or_else(|_| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
        .join("data");
    let _ = fs::create_dir_all(&default_dir);
    default_dir
}

#[tauri::command]
fn get_data_dir(app: tauri::AppHandle) -> String {
    resolve_data_dir(&app).to_string_lossy().to_string()
}

#[tauri::command]
fn read_app_data(app: tauri::AppHandle) -> Result<String, String> {
    let file = resolve_data_dir(&app).join("anime_data.json");
    if !file.exists() {
        return Ok(String::new());
    }
    fs::read_to_string(&file).map_err(|e| e.to_string())
}

#[tauri::command]
fn write_app_data(app: tauri::AppHandle, json: String) -> Result<(), String> {
    let dir = resolve_data_dir(&app);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let file = dir.join("anime_data.json");
    fs::write(&file, json).map_err(|e| e.to_string())
}

#[tauri::command]
fn clear_app_data(app: tauri::AppHandle) -> Result<(), String> {
    let file = resolve_data_dir(&app).join("anime_data.json");
    if file.exists() {
        fs::remove_file(&file).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn open_data_dir(app: tauri::AppHandle) -> Result<(), String> {
    let dir = resolve_data_dir(&app);
    let _ = fs::create_dir_all(&dir);
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
            .arg(&dir)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn change_data_dir(app: tauri::AppHandle) -> Result<Option<String>, String> {
    let current_dir = resolve_data_dir(&app);
    let picked = rfd::FileDialog::new()
        .set_title("选择新的追番数据存放目录")
        .set_directory(&current_dir)
        .pick_folder();

    let Some(new_dir) = picked else {
        return Ok(None);
    };

    if new_dir == current_dir {
        return Ok(Some(new_dir.to_string_lossy().to_string()));
    }

    fs::create_dir_all(&new_dir).map_err(|e| e.to_string())?;

    // 将旧目录中的 anime_data.json 自动迁移到新目录
    let old_file = current_dir.join("anime_data.json");
    let new_file = new_dir.join("anime_data.json");
    if old_file.exists() && !new_file.exists() {
        fs::copy(&old_file, &new_file).map_err(|e| e.to_string())?;
    }

    let cfg_path = config_file_path(&app);
    let cfg_json = serde_json::json!({
        "data_dir": new_dir.to_string_lossy().to_string()
    });
    fs::write(&cfg_path, cfg_json.to_string()).map_err(|e| e.to_string())?;

    Ok(Some(new_dir.to_string_lossy().to_string()))
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_data_dir,
            read_app_data,
            write_app_data,
            clear_app_data,
            open_data_dir,
            change_data_dir
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
