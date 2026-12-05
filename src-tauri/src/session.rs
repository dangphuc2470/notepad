use crate::models::SessionData;
use std::fs;
use std::path::PathBuf;

fn session_file_path() -> PathBuf {
    let mut path = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
    path.push("com.phucdnh.notepad");
    fs::create_dir_all(&path).ok();
    path.push("session.json");
    path
}

#[tauri::command]
pub fn save_session(session: SessionData) -> Result<(), String> {
    let path = session_file_path();
    let json = serde_json::to_string_pretty(&session).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn load_session() -> Result<Option<SessionData>, String> {
    let path = session_file_path();
    if !path.exists() {
        return Ok(None);
    }
    let json = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let session: SessionData = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    Ok(Some(session))
}

fn drafts_dir_path() -> PathBuf {
    let mut path = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
    path.push("com.phucdnh.notepad");
    path.push("drafts");
    fs::create_dir_all(&path).ok();
    path
}

#[tauri::command]
pub fn write_draft_file(tab_id: String, title: String, content: String) -> Result<String, String> {
    let dir = drafts_dir_path();
    let sanitized: String = title
        .trim()
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\0' => '_',
            _ => c,
        })
        .collect();
    let base = sanitized.trim_matches('.');
    let stem = if base.is_empty() { "Untitled" } else { base };
    let short_id: String = tab_id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(6)
        .collect();

    let filename = if let Some(dot_idx) = stem.rfind('.') {
        let (name, ext) = stem.split_at(dot_idx);
        if ext.len() > 1 && !name.is_empty() {
            if short_id.is_empty() {
                stem.to_string()
            } else {
                format!("{}-{}{}", name, short_id, ext)
            }
        } else if short_id.is_empty() {
            format!("{}.txt", stem)
        } else {
            format!("{}-{}.txt", stem, short_id)
        }
    } else if short_id.is_empty() {
        format!("{}.txt", stem)
    } else {
        format!("{}-{}.txt", stem, short_id)
    };

    let file_path = dir.join(filename);
    fs::write(&file_path, content).map_err(|e| e.to_string())?;
    Ok(file_path.to_string_lossy().to_string())
}

#[tauri::command]
pub fn clear_session() -> Result<(), String> {
    let path = session_file_path();
    if path.exists() {
        fs::remove_file(path).map_err(|e| e.to_string())?;
    }
    let drafts = drafts_dir_path();
    if drafts.exists() {
        fs::remove_dir_all(drafts).ok();
    }
    Ok(())
}
