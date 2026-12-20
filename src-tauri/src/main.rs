#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use argon2::{Algorithm, Argon2, Params, Version};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use chacha20poly1305::{aead::{Aead, KeyInit, Payload}, XChaCha20Poly1305, XNonce};
use rand::{rngs::OsRng, RngCore};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf, sync::Mutex, time::{SystemTime, UNIX_EPOCH}};
use tauri::State;
use zeroize::Zeroizing;

const FORMAT_VERSION: u32 = 1;
const KEY_LEN: usize = 32;
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 24;
const MEMORY_KIB: u32 = 65_536;
const ITERATIONS: u32 = 3;
const PARALLELISM: u32 = 1;

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    id: String,
    title: String,
    username: String,
    password: String,
    url: String,
    notes: String,
    category: String,
    created_at: u64,
    updated_at: u64,
}

#[derive(Serialize, Deserialize)]
struct Envelope {
    format: u32,
    kdf: String,
    salt: String,
    nonce: String,
    ciphertext: String,
}

#[derive(Serialize, Deserialize, Default)]
struct VaultData { entries: Vec<Entry> }

struct Session { key: Zeroizing<[u8; KEY_LEN]>, salt: [u8; SALT_LEN], data: VaultData }
struct AppState { session: Mutex<Option<Session>> }

fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() }
fn vault_path() -> Result<PathBuf, String> {
    let home = std::env::var_os("HOME").ok_or("Could not determine home directory")?;
    Ok(PathBuf::from(home).join(".local/share/klmwarden-desktop/vault.json"))
}
fn derive_key(password: &str, salt: &[u8]) -> Result<Zeroizing<[u8; KEY_LEN]>, String> {
    let params = Params::new(MEMORY_KIB, ITERATIONS, PARALLELISM, Some(KEY_LEN)).map_err(|_| "Invalid key derivation parameters")?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = Zeroizing::new([0u8; KEY_LEN]);
    argon.hash_password_into(password.as_bytes(), salt, &mut key[..]).map_err(|_| "Password derivation failed")?;
    Ok(key)
}
fn aad() -> Vec<u8> { format!("KLMWarden vault format {FORMAT_VERSION}; Argon2id").into_bytes() }
fn encrypt(data: &VaultData, key: &[u8; KEY_LEN], nonce: &[u8]) -> Result<Vec<u8>, String> {
    let cipher = XChaCha20Poly1305::new_from_slice(key).map_err(|_| "Invalid encryption key")?;
    let plain = Zeroizing::new(serde_json::to_vec(data).map_err(|_| "Could not serialize vault")?);
    cipher.encrypt(XNonce::from_slice(nonce), Payload { msg: &plain, aad: &aad() }).map_err(|_| "Could not encrypt vault".to_string())
}
fn decrypt(envelope: &Envelope, password: &str) -> Result<(Zeroizing<[u8; KEY_LEN]>, [u8; SALT_LEN], VaultData), String> {
    if envelope.format != FORMAT_VERSION || envelope.kdf != "Argon2id" { return Err("Unsupported vault format".into()); }
    let salt = B64.decode(&envelope.salt).map_err(|_| "Invalid vault salt")?;
    let nonce = B64.decode(&envelope.nonce).map_err(|_| "Invalid vault nonce")?;
    let ciphertext = B64.decode(&envelope.ciphertext).map_err(|_| "Invalid vault ciphertext")?;
    if salt.len() != SALT_LEN || nonce.len() != NONCE_LEN { return Err("Invalid vault metadata".into()); }
    let key = derive_key(password, &salt)?;
    let cipher = XChaCha20Poly1305::new_from_slice(&key[..]).map_err(|_| "Invalid encryption key")?;
    let plain = Zeroizing::new(cipher.decrypt(XNonce::from_slice(&nonce), Payload { msg: &ciphertext, aad: &aad() }).map_err(|_| "Incorrect password or damaged vault")?);
    let data = serde_json::from_slice::<VaultData>(&plain).map_err(|_| "Vault data is invalid")?;
    let salt_arr: [u8; SALT_LEN] = salt.try_into().map_err(|_| "Invalid vault salt")?;
    Ok((key, salt_arr, data))
}
fn save(data: &VaultData, key: &[u8; KEY_LEN], salt: &[u8; SALT_LEN]) -> Result<(), String> {
    let path = vault_path()?;
    let dir = path.parent().ok_or("Invalid vault path")?;
    fs::create_dir_all(dir).map_err(|e| format!("Could not create vault directory: {e}"))?;
    #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).map_err(|e| format!("Could not secure vault directory: {e}"))?; }
    let mut nonce = [0u8; NONCE_LEN]; OsRng.fill_bytes(&mut nonce);
    let ciphertext = encrypt(data, key, &nonce)?;
    let envelope = Envelope { format: FORMAT_VERSION, kdf: "Argon2id".into(), salt: B64.encode(salt), nonce: B64.encode(nonce), ciphertext: B64.encode(ciphertext) };
    let bytes = serde_json::to_vec_pretty(&envelope).map_err(|_| "Could not serialize encrypted vault")?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, bytes).map_err(|e| format!("Could not write vault: {e}"))?;
    #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600)).map_err(|e| format!("Could not secure vault file: {e}"))?; }
    fs::rename(&tmp, &path).map_err(|e| format!("Could not replace vault file: {e}"))?;
    Ok(())
}
fn read_envelope() -> Result<Envelope, String> {
    let bytes = fs::read(vault_path()?).map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { "No vault exists yet. Create one first.".to_string() } else { format!("Could not read vault: {e}") })?;
    serde_json::from_slice(&bytes).map_err(|_| "Vault file is damaged or invalid".into())
}
fn with_session<T>(state: &State<'_, AppState>, f: impl FnOnce(&mut Session) -> Result<T, String>) -> Result<T, String> {
    let mut guard = state.session.lock().map_err(|_| "Vault session unavailable")?;
    let session = guard.as_mut().ok_or("Vault is locked")?;
    f(session)
}

#[tauri::command]
fn vault_exists() -> Result<bool, String> { Ok(vault_path()?.exists()) }
#[tauri::command]
fn create_vault(password: String, state: State<'_, AppState>) -> Result<(), String> {
    if password.chars().count() < 12 { return Err("Use a master password with at least 12 characters.".into()); }
    let path = vault_path()?; if path.exists() { return Err("A vault already exists. Unlock it instead.".into()); }
    let mut salt = [0u8; SALT_LEN]; OsRng.fill_bytes(&mut salt);
    let key = derive_key(&password, &salt)?;
    let data = VaultData::default();
    // Keep the salt paired with the key; each save generates a fresh nonce.
    save(&data, &key, &salt)?;
    let mut guard = state.session.lock().map_err(|_| "Vault session unavailable")?;
    *guard = Some(Session { key, salt, data }); Ok(())
}
#[tauri::command]
fn unlock_vault(password: String, state: State<'_, AppState>) -> Result<(), String> {
    let envelope = read_envelope()?;
    let (key, salt, data) = decrypt(&envelope, &password)?;
    let mut guard = state.session.lock().map_err(|_| "Vault session unavailable")?;
    *guard = Some(Session { key, salt, data }); Ok(())
}
#[tauri::command]
fn change_master_password(new_password: String, state: State<'_, AppState>) -> Result<(), String> {
    if new_password.chars().count() < 12 { return Err("Use a master password with at least 12 characters.".into()); }
    with_session(&state, |s| {
        let mut salt = [0u8; SALT_LEN]; OsRng.fill_bytes(&mut salt);
        let new_key = derive_key(&new_password, &salt)?;
        save(&s.data, &new_key, &salt)?;
        s.key = new_key;
        s.salt = salt;
        Ok(())
    })
}
#[tauri::command]
fn lock_vault(state: State<'_, AppState>) -> Result<(), String> {
    let mut guard = state.session.lock().map_err(|_| "Vault session unavailable")?; *guard = None; Ok(())
}
#[tauri::command]
fn list_entries(state: State<'_, AppState>) -> Result<Vec<Entry>, String> { with_session(&state, |s| Ok(s.data.entries.clone())) }
#[tauri::command]
fn save_entry(mut entry: Entry, state: State<'_, AppState>) -> Result<Entry, String> {
    if entry.title.trim().is_empty() { return Err("Entry name is required".into()); }
    with_session(&state, |s| {
        let stamp = now();
        if let Some(old) = s.data.entries.iter_mut().find(|e| e.id == entry.id) { entry.created_at = old.created_at; entry.updated_at = stamp; *old = entry.clone(); }
        else { entry.created_at = stamp; entry.updated_at = stamp; s.data.entries.push(entry.clone()); }
        save(&s.data, &s.key, &s.salt)?; Ok(entry)
    })
}
#[tauri::command]
fn delete_entry(id: String, state: State<'_, AppState>) -> Result<(), String> {
    with_session(&state, |s| { let before = s.data.entries.len(); s.data.entries.retain(|e| e.id != id); if before == s.data.entries.len() { return Err("Entry not found".into()); } save(&s.data, &s.key, &s.salt) })
}
#[tauri::command]
fn import_csv(contents: String, state: State<'_, AppState>) -> Result<usize, String> {
    if contents.len() > 25 * 1024 * 1024 { return Err("CSV is too large (25 MB maximum)".into()); }
    let mut reader = csv::ReaderBuilder::new().flexible(true).from_reader(contents.as_bytes());
    let headers = reader.headers().map_err(|e| format!("Could not read CSV headers: {e}"))?.clone();
    let norm: Vec<String> = headers.iter().map(|h| h.trim().to_lowercase().replace(' ', "").replace('-', "").replace('_', "")).collect();
    let find = |names: &[&str]| norm.iter().position(|h| names.iter().any(|n| h == n));
    let title_i = find(&["name", "title", "loginname", "itemname", "servicename"]);
    let user_i = find(&["username", "loginusername", "user", "email", "loginemail"]);
    let pass_i = find(&["password", "loginpassword", "pass"]);
    let url_i = find(&["url", "uri", "loginuri", "website", "webaddress", "hostname"]);
    let notes_i = find(&["notes", "note", "comments"]);
    let category_i = find(&["folder", "category", "group"]);
    if title_i.is_none() || pass_i.is_none() { return Err("Unsupported CSV headers. Expected columns like name/title and password; Chrome and Bitwarden exports are supported.".into()); }
    let mut imported = Vec::new();
    for result in reader.records() {
        let record = result.map_err(|e| format!("Invalid CSV row: {e}"))?;
        let get = |idx: Option<usize>| idx.and_then(|i| record.get(i)).unwrap_or("").trim().to_string();
        let title = get(title_i); let password = get(pass_i);
        if title.is_empty() && password.is_empty() { continue; }
        let stamp = now();
        imported.push(Entry { id: uuid::Uuid::new_v4().to_string(), title: if title.is_empty() { "Imported login".into() } else { title }, username: get(user_i), password, url: get(url_i), notes: get(notes_i), category: get(category_i).if_empty("Imported"), created_at: stamp, updated_at: stamp });
    }
    with_session(&state, |s| { let n = imported.len(); s.data.entries.extend(imported); save(&s.data, &s.key, &s.salt)?; Ok(n) })
}
trait EmptyFallback { fn if_empty(self, fallback: &str) -> String; }
impl EmptyFallback for String { fn if_empty(self, fallback: &str) -> String { if self.is_empty() { fallback.to_string() } else { self } } }
#[tauri::command]
fn export_csv(state: State<'_, AppState>) -> Result<String, String> {
    with_session(&state, |s| {
        let mut writer = csv::Writer::from_writer(vec![]);
        writer.write_record(["name", "url", "username", "password", "notes", "category"]).map_err(|e| e.to_string())?;
        for e in &s.data.entries { writer.write_record([&e.title, &e.url, &e.username, &e.password, &e.notes, &e.category]).map_err(|e| e.to_string())?; }
        String::from_utf8(writer.into_inner().map_err(|e| e.to_string())?).map_err(|e| e.to_string())
    })
}

fn main() {
    tauri::Builder::default()
        .manage(AppState { session: Mutex::new(None) })
        .invoke_handler(tauri::generate_handler![vault_exists, create_vault, unlock_vault, change_master_password, lock_vault, list_entries, save_entry, delete_entry, import_csv, export_csv])
        .run(tauri::generate_context!())
        .expect("error while running KLMWarden");
}
