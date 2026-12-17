use std::collections::HashMap;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

use base64::Engine;
use reqwest::cookie::CookieStore;
use reqwest::header::HeaderValue;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Manager, State};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    base_url: String,
    proxy_enabled: bool,
    proxy_server: String,
    proxy_port: String,
    proxy_username: String,
    proxy_password: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            base_url: "https://www.fenglin.info/bbs".into(),
            proxy_enabled: false,
            proxy_server: String::new(),
            proxy_port: String::new(),
            proxy_username: String::new(),
            proxy_password: String::new(),
        }
    }
}

impl Settings {
    fn normalized(mut self) -> Self {
        self.base_url = self.base_url.trim().trim_end_matches('/').to_string();
        self.proxy_server = self.proxy_server.trim().to_string();
        self.proxy_port = self.proxy_port.trim().to_string();
        self.proxy_username = self.proxy_username.trim().to_string();
        self
    }
}

struct PersistentCookieStore {
    path: PathBuf,
    cookies: Mutex<HashMap<String, String>>,
}

impl PersistentCookieStore {
    fn load(path: PathBuf) -> Self {
        let cookies = fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str::<HashMap<String, String>>(&text).ok())
            .unwrap_or_default();
        Self {
            path,
            cookies: Mutex::new(cookies),
        }
    }

    fn host_key(url: &reqwest::Url) -> String {
        let host = url.host_str().unwrap_or("").to_lowercase();
        match url.port() {
            Some(port) => format!("{}:{}", host, port),
            None => host,
        }
    }

    fn save(&self, map: &HashMap<String, String>) {
        if let Some(parent) = self.path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(text) = serde_json::to_string_pretty(map) {
            if fs::write(&self.path, text).is_ok() {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let _ = fs::set_permissions(
                        &self.path,
                        fs::Permissions::from_mode(0o600),
                    );
                }
            }
        }
    }

    fn clear(&self) {
        if let Ok(mut map) = self.cookies.lock() {
            map.clear();
            self.save(&map);
        }
    }
}

impl CookieStore for PersistentCookieStore {
    fn set_cookies(
        &self,
        cookie_headers: &mut dyn Iterator<Item = &HeaderValue>,
        url: &reqwest::Url,
    ) {
        let host = Self::host_key(url);
        let mut map = match self.cookies.lock() {
            Ok(map) => map,
            Err(_) => return,
        };
        let mut changed = false;

        for header in cookie_headers {
            let line = match header.to_str() {
                Ok(value) => value,
                Err(_) => continue,
            };
            let first = line.split(';').next().unwrap_or("").trim();
            let (name, value) = match first.split_once('=') {
                Some(pair) => (pair.0.trim(), pair.1.trim()),
                None => continue,
            };
            if name.is_empty() {
                continue;
            }

            let mut delete = value.is_empty();
            for attr in line.split(';').skip(1) {
                let lower = attr.trim().to_ascii_lowercase();
                if let Some(max_age) = lower.strip_prefix("max-age=") {
                    if max_age.trim().parse::<i64>().map(|n| n <= 0).unwrap_or(false) {
                        delete = true;
                    }
                } else if let Some(expires) = lower.strip_prefix("expires=") {
                    if expires.contains("1970") || expires.contains("1969") {
                        delete = true;
                    }
                }
            }

            let key = format!("{}|{}", host, name);
            if delete {
                if map.remove(&key).is_some() {
                    changed = true;
                }
            } else if map.get(&key).map(|v| v.as_str()) != Some(value) {
                map.insert(key, value.to_string());
                changed = true;
            }
        }

        if changed {
            self.save(&map);
        }
    }

    fn cookies(&self, url: &reqwest::Url) -> Option<HeaderValue> {
        let host = Self::host_key(url);
        let prefix = format!("{}|", host);
        let map = self.cookies.lock().ok()?;
        let mut parts = Vec::new();
        for (key, value) in map.iter() {
            if let Some(name) = key.strip_prefix(&prefix) {
                if !value.is_empty() {
                    parts.push(format!("{}={}", name, value));
                }
            }
        }
        if parts.is_empty() {
            None
        } else {
            HeaderValue::from_str(&parts.join("; ")).ok()
        }
    }
}

struct Inner {
    settings: Settings,
    jar: Arc<PersistentCookieStore>,
    client: reqwest::Client,
}

struct AppState {
    inner: Mutex<Inner>,
}

fn build_client(
    settings: &Settings,
    jar: Arc<PersistentCookieStore>,
) -> Result<reqwest::Client, String> {
    let mut builder = reqwest::Client::builder()
        .cookie_provider(jar)
        .user_agent("BBSViewer-Tauri/0.1");

    if settings.proxy_enabled && !settings.proxy_server.is_empty() {
        let host = settings.proxy_server.as_str();
        let address = if host.contains("://") {
            host.to_string()
        } else if settings.proxy_port.is_empty() {
            format!("http://{}", host)
        } else {
            format!("http://{}:{}", host, settings.proxy_port)
        };

        let mut proxy = reqwest::Proxy::all(address.as_str())
            .map_err(|e| format!("代理设置错误: {}", e))?;
        if !settings.proxy_username.is_empty() {
            proxy = proxy.basic_auth(
                settings.proxy_username.as_str(),
                settings.proxy_password.as_str(),
            );
        }
        builder = builder.proxy(proxy);
    }

    builder.build().map_err(|e| format!("HTTP 客户端初始化失败: {}", e))
}

fn settings_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|e| format!("无法获取配置目录: {}", e))?;
    Ok(dir.join("settings.json"))
}

fn load_settings(app: &AppHandle) -> Settings {
    if let Ok(path) = settings_path(app) {
        if let Ok(text) = fs::read_to_string(&path) {
            if let Ok(settings) = serde_json::from_str::<Settings>(&text) {
                return settings.normalized();
            }
        }
    }
    Settings::default()
}

fn url_for(base: &str, path: &str) -> String {
    format!("{}/{}", base.trim_end_matches('/'), path.trim_start_matches('/'))
}

// gen_ex/ is a sibling of bbs/ at the site root, not under the bbs base URL
fn ex_root_url(base: &str, path: &str) -> Result<String, String> {
    let base_with_slash = format!("{}/", base.trim_end_matches('/'));
    let url = reqwest::Url::parse(&base_with_slash).map_err(|e| format!("站点地址无效: {}", e))?;
    url.join(&format!("../gen_ex/{}", path.trim_start_matches('/')))
        .map(|u| u.to_string())
        .map_err(|e| format!("无法解析精华包地址: {}", e))
}

fn ex_pack_url(base: &str, file: &str) -> Result<String, String> {
    ex_root_url(base, &format!("pack/{}", file.trim_start_matches('/')))
}

async fn response_json(response: reqwest::Response) -> Result<Value, String> {
    let status = response.status();
    let text = response
        .text()
        .await
        .map_err(|e| format!("读取响应失败: {}", e))?;

    match serde_json::from_str::<Value>(&text) {
        Ok(value) => Ok(value),
        Err(_) => {
            let snippet: String = text.chars().take(240).collect();
            Err(format!("服务器返回非 JSON (HTTP {}): {}", status, snippet))
        }
    }
}

async fn http_get_json(client: &reqwest::Client, url: &str) -> Result<Value, String> {
    let response = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求失败: {}", e))?;
    response_json(response).await
}

fn client_and_base(state: &State<'_, AppState>) -> Result<(reqwest::Client, String), String> {
    let inner = state.inner.lock().map_err(|_| "状态锁失败".to_string())?;
    if inner.settings.base_url.is_empty() {
        return Err("请先在设置中填写站点地址".into());
    }
    Ok((inner.client.clone(), inner.settings.base_url.clone()))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ListParams {
    sid: i64,
    ex: Option<i64>,
    reply: Option<i64>,
    sort: Option<String>,
    search_text: Option<String>,
    page: Option<i64>,
    rpp: Option<i64>,
    use_nick: Option<i64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LoginParams {
    username: String,
    password: String,
    password_new: Option<String>,
    ch_passwd: Option<bool>,
    mfa: Option<bool>,
    vn_str: Option<String>,
    agreement: Option<bool>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PostParams {
    id: Option<i64>,
    reply_id: Option<i64>,
    sid: Option<i64>,
    title: String,
    content: String,
    transship: Option<bool>,
    emoji: Option<i64>,
    reply_note: Option<bool>,
    sign_id: Option<i64>,
}

#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> Result<Settings, String> {
    let inner = state.inner.lock().map_err(|_| "状态锁失败".to_string())?;
    Ok(inner.settings.clone())
}

#[tauri::command]
fn save_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: Settings,
) -> Result<Settings, String> {
    let settings = settings.normalized();
    if settings.base_url.is_empty() {
        return Err("站点地址不能为空".into());
    }

    let path = settings_path(&app)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("创建配置目录失败: {}", e))?;
    }
    let text = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| format!("写入配置失败: {}", e))?;

    let mut inner = state.inner.lock().map_err(|_| "状态锁失败".to_string())?;
    let client = build_client(&settings, inner.jar.clone())?;
    inner.settings = settings.clone();
    inner.client = client;
    Ok(settings)
}

#[tauri::command]
async fn login(state: State<'_, AppState>, params: LoginParams) -> Result<Value, String> {
    let (client, base) = client_and_base(&state)?;

    let mut body = json!({
        "username": params.username.trim(),
        "password": params.password.trim(),
    });
    if params.ch_passwd.unwrap_or(false) {
        body["ch_passwd"] = json!("1");
        if let Some(password_new) = params.password_new {
            body["password_new"] = json!(password_new.trim());
        }
    }
    if params.mfa.unwrap_or(false) {
        body["mfa"] = json!("1");
        if let Some(vn_str) = params.vn_str {
            body["vn_str"] = json!(vn_str.trim());
        }
    }
    if params.agreement.unwrap_or(false) {
        body["agreement"] = json!("1");
    }

    let response = client
        .post(url_for(&base, "user_service_login.php"))
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("登录请求失败: {}", e))?;
    response_json(response).await
}

#[tauri::command]
async fn logout(state: State<'_, AppState>) -> Result<(), String> {
    let (client, base) = client_and_base(&state)?;
    let _ = client.get(url_for(&base, "logout.php")).send().await;
    if let Ok(inner) = state.inner.lock() {
        inner.jar.clear();
    }
    Ok(())
}

#[tauri::command]
async fn post_article(state: State<'_, AppState>, params: PostParams) -> Result<Value, String> {
    let (client, base) = client_and_base(&state)?;

    let form = [
        ("id", params.id.unwrap_or(0).to_string()),
        ("reply_id", params.reply_id.unwrap_or(0).to_string()),
        ("sid", params.sid.unwrap_or(0).to_string()),
        ("title", params.title.trim().to_string()),
        ("content", params.content),
        (
            "transship",
            if params.transship.unwrap_or(false) { "1" } else { "0" }.to_string(),
        ),
        ("emoji", params.emoji.unwrap_or(1).max(1).to_string()),
        (
            "reply_note",
            if params.reply_note.unwrap_or(false) { "1" } else { "0" }.to_string(),
        ),
        ("sign_id", params.sign_id.unwrap_or(0).to_string()),
    ];

    let response = client
        .post(url_for(&base, "article_service_post.php?tn=bbsviewer"))
        .form(&form)
        .send()
        .await
        .map_err(|e| format!("发帖请求失败: {}", e))?;
    response_json(response).await
}

#[tauri::command]
async fn fetch_captcha(state: State<'_, AppState>) -> Result<String, String> {
    let (client, base) = client_and_base(&state)?;
    let response = client
        .get(url_for(&base, "vn_display.php"))
        .send()
        .await
        .map_err(|e| format!("获取验证码失败: {}", e))?;

    if !response.status().is_success() {
        return Err(format!("获取验证码失败 (HTTP {})", response.status()));
    }

    let bytes = response
        .bytes()
        .await
        .map_err(|e| format!("读取验证码失败: {}", e))?;
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    Ok(format!("data:image/png;base64,{}", encoded))
}

#[tauri::command]
async fn get_section_tree(state: State<'_, AppState>) -> Result<Value, String> {
    let (client, base) = client_and_base(&state)?;
    http_get_json(&client, &url_for(&base, "section_tree.php?tn=bbsviewer")).await
}

#[tauri::command]
async fn get_article_list(
    state: State<'_, AppState>,
    params: ListParams,
) -> Result<Value, String> {
    let (client, base) = client_and_base(&state)?;
    let mut url = reqwest::Url::parse(&url_for(&base, "list.php"))
        .map_err(|e| format!("站点地址无效: {}", e))?;

    {
        let mut pairs = url.query_pairs_mut();
        pairs.append_pair("tn", "bbsviewer");
        pairs.append_pair("sid", &params.sid.to_string());
        pairs.append_pair("ex", &if params.ex.unwrap_or(0) == 1 { "1" } else { "0" });
        pairs.append_pair("reply", &if params.reply.unwrap_or(0) == 1 { "1" } else { "0" });
        pairs.append_pair("use_nick", &if params.use_nick.unwrap_or(1) == 0 { "0" } else { "1" });
        pairs.append_pair("sort", params.sort.as_deref().unwrap_or("topic"));
        pairs.append_pair("search_text", params.search_text.as_deref().unwrap_or(""));
        pairs.append_pair("page", &params.page.unwrap_or(1).max(1).to_string());
        if let Some(rpp) = params.rpp {
            if rpp > 0 {
                pairs.append_pair("rpp", &rpp.to_string());
            }
        }
    }

    http_get_json(&client, url.as_str()).await
}

#[tauri::command]
async fn get_article(
    state: State<'_, AppState>,
    id: i64,
    ex: Option<i64>,
) -> Result<Value, String> {
    let (client, base) = client_and_base(&state)?;
    let mut url = reqwest::Url::parse(&url_for(&base, "view_article.php"))
        .map_err(|e| format!("站点地址无效: {}", e))?;

    {
        let mut pairs = url.query_pairs_mut();
        pairs.append_pair("tn", "bbsviewer");
        pairs.append_pair("id", &id.to_string());
        pairs.append_pair("ex", &if ex.unwrap_or(0) == 1 { "1" } else { "0" });
    }

    http_get_json(&client, url.as_str()).await
}


fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect()
}

fn offline_scheme_origin() -> &'static str {
    #[cfg(any(target_os = "windows", target_os = "android"))]
    {
        "http://bbsviewer.localhost"
    }
    #[cfg(not(any(target_os = "windows", target_os = "android")))]
    {
        "bbsviewer://localhost"
    }
}

fn offline_entry_url(entry_rel: &str) -> String {
    format!(
        "{}/{}",
        offline_scheme_origin(),
        entry_rel.trim_start_matches('/')
    )
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn percent_decode(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return None;
            }
            let high = hex_value(bytes[i + 1])?;
            let low = hex_value(bytes[i + 2])?;
            out.push(high * 16 + low);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn content_type_for(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "txt" => "text/plain; charset=utf-8",
        "gif" => "image/gif",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "pdf" => "application/pdf",
        _ => "application/octet-stream",
    }
}

fn offline_protocol_response(app: &AppHandle, raw_path: &str) -> tauri::http::Response<Vec<u8>> {
    let not_found = || {
        tauri::http::Response::builder()
            .status(tauri::http::StatusCode::NOT_FOUND)
            .header(tauri::http::header::CONTENT_TYPE, "text/plain; charset=utf-8")
            .body(b"Not found".to_vec())
            .unwrap()
    };

    let decoded = match percent_decode(raw_path) {
        Some(value) => value,
        None => return not_found(),
    };
    let rel = decoded.trim_start_matches('/');
    if rel.is_empty() {
        return not_found();
    }

    let rel_path = Path::new(rel);
    for component in rel_path.components() {
        if !matches!(component, Component::Normal(_)) {
            return not_found();
        }
    }

    let root = match excerption_root(app) {
        Ok(dir) => dir,
        Err(_) => return not_found(),
    };
    let root = match fs::canonicalize(&root) {
        Ok(path) => path,
        Err(_) => return not_found(),
    };
    let full = root.join(rel_path);
    let full = match fs::canonicalize(&full) {
        Ok(path) => path,
        Err(_) => return not_found(),
    };
    if !full.starts_with(&root) || !full.is_file() {
        return not_found();
    }

    let data = match fs::read(&full) {
        Ok(bytes) => bytes,
        Err(_) => return not_found(),
    };

    tauri::http::Response::builder()
        .status(tauri::http::StatusCode::OK)
        .header(tauri::http::header::CONTENT_TYPE, content_type_for(&full))
        .header(tauri::http::header::CACHE_CONTROL, "no-cache")
        .body(data)
        .unwrap()
}

fn extract_zip(bytes: &[u8], dest: &Path, clean_rel: Option<&str>) -> Result<(), String> {
    let reader = std::io::Cursor::new(bytes);
    let mut archive = zip::ZipArchive::new(reader).map_err(|e| format!("ZIP 解析失败: {}", e))?;

    if let Some(rel) = clean_rel {
        let old = dest.join(rel);
        if old.exists() {
            fs::remove_dir_all(&old).map_err(|e| format!("清理旧目录失败: {}", e))?;
        }
    }
    fs::create_dir_all(dest).map_err(|e| format!("创建目录失败: {}", e))?;

    for i in 0..archive.len() {
        let mut file = archive.by_index(i).map_err(|e| format!("读取 ZIP 条目失败: {}", e))?;
        let name = file.name().replace('\\', "/");
        let rel = Path::new(&name);
        let mut safe = true;
        for component in rel.components() {
            if !matches!(component, Component::Normal(_)) {
                safe = false;
                break;
            }
        }
        if !safe {
            return Err(format!("ZIP 包含不安全路径: {}", name));
        }

        let out_path = dest.join(rel);
        if file.is_dir() {
            fs::create_dir_all(&out_path).map_err(|e| format!("创建目录失败: {}", e))?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent).map_err(|e| format!("创建目录失败: {}", e))?;
            }
            let mut out_file = fs::File::create(&out_path)
                .map_err(|e| format!("写入文件失败 {}: {}", out_path.display(), e))?;
            std::io::copy(&mut file, &mut out_file)
                .map_err(|e| format!("解压失败 {}: {}", out_path.display(), e))?;
        }
    }

    Ok(())
}

fn excerption_root(app: &AppHandle) -> Result<PathBuf, String> {
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("无法获取数据目录: {}", e))?;
    Ok(data_dir.join("excerption"))
}

fn excerption_manifest_path(app: &AppHandle, sid: i64) -> Result<PathBuf, String> {
    Ok(excerption_root(app)?
        .join(".manifests")
        .join(format!("{}.json", sid)))
}

async fn refresh_ex_global_index(
    app: &AppHandle,
    client: &reqwest::Client,
    base: &str,
) -> Result<(), String> {
    let url = ex_root_url(base, "index.html")?;
    let response = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("全局精华索引下载失败: {}", e))?;
    if !response.status().is_success() {
        return Err(format!("全局精华索引不存在 (HTTP {})", response.status()));
    }
    let bytes = response
        .bytes()
        .await
        .map_err(|e| format!("读取全局精华索引失败: {}", e))?;
    let target = excerption_root(app)?.join("gen_ex").join("index.html");
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("创建目录失败: {}", e))?;
    }
    fs::write(&target, bytes).map_err(|e| format!("写入全局精华索引失败: {}", e))?;
    Ok(())
}

async fn fetch_ex_manifest(
    client: &reqwest::Client,
    base: &str,
    sid: i64,
) -> Result<(String, Value), (bool, String)> {
    let manifest_url =
        ex_pack_url(base, &format!("{}.manifest.json", sid)).map_err(|e| (false, e))?;
    let response = client
        .get(&manifest_url)
        .send()
        .await
        .map_err(|e| (false, format!("下载清单失败: {}", e)))?;
    if !response.status().is_success() {
        let status = response.status();
        return Err((
            status.as_u16() == 404,
            format!("清单不存在 (HTTP {})", status),
        ));
    }
    let manifest_text = response
        .text()
        .await
        .map_err(|e| (false, format!("读取清单失败: {}", e)))?;
    let manifest: Value =
        serde_json::from_str(&manifest_text).map_err(|e| (false, format!("清单格式错误: {}", e)))?;
    Ok((manifest_text, manifest))
}

async fn download_ex_package_inner(
    app: &AppHandle,
    client: &reqwest::Client,
    base: &str,
    sid: i64,
    manifest_text: String,
    manifest: Value,
) -> Result<Value, String> {
    let zip_name = manifest["zip"]["name"]
        .as_str()
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("{}.zip", sid));
    let expected_size = manifest["zip"]["size"].as_u64().unwrap_or(0);
    let expected_sha = manifest["zip"]["sha256"]
        .as_str()
        .unwrap_or("")
        .to_lowercase();

    let zip_url = ex_pack_url(base, &zip_name)?;
    let response = client
        .get(&zip_url)
        .send()
        .await
        .map_err(|e| format!("下载压缩包失败: {}", e))?;
    if !response.status().is_success() {
        return Err(format!("压缩包不存在 (HTTP {})", response.status()));
    }
    let zip_bytes = response
        .bytes()
        .await
        .map_err(|e| format!("读取压缩包失败: {}", e))?;

    if expected_size > 0 && zip_bytes.len() as u64 != expected_size {
        return Err(format!(
            "压缩包大小不符 (预期 {}, 实际 {})",
            expected_size,
            zip_bytes.len()
        ));
    }
    let actual_sha = sha256_hex(&zip_bytes);
    if !expected_sha.is_empty() && actual_sha != expected_sha {
        return Err(format!(
            "压缩包校验失败 (预期 {}, 实际 {})",
            expected_sha, actual_sha
        ));
    }

    let root = excerption_root(app)?;
    let section_rel = format!("gen_ex/{}", sid);
    extract_zip(&zip_bytes, &root, Some(&section_rel))?;

    // Drop a directory left by the old per-section layout
    let legacy = root.join(sid.to_string());
    if legacy.is_dir() {
        let _ = fs::remove_dir_all(&legacy);
    }

    // Keep the manifest in a side directory so the UI can show the version
    let manifest_path = excerption_manifest_path(app, sid)?;
    if let Some(parent) = manifest_path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("创建目录失败: {}", e))?;
    }
    let _ = fs::write(&manifest_path, manifest_text.as_bytes());

    let entry_rel = manifest["entry"]
        .as_str()
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("gen_ex/{}/index.html", sid));
    let entry_path = root.join(&entry_rel);
    if !entry_path.is_file() {
        return Err(format!("解压后缺少入口文件: {}", entry_rel));
    }

    Ok(json!({
        "sid": sid,
        "section_title": manifest["section_title"],
        "ex_gen_tm": manifest["ex_gen_tm"],
        "generated_at": manifest["generated_at"],
        "zip_size": zip_bytes.len(),
        "entry_path": entry_path.to_string_lossy(),
        "entry_url": offline_entry_url(&entry_rel),
        "files": manifest["files"].as_object().map(|m| m.len()).unwrap_or(0),
    }))
}

#[tauri::command]
async fn download_ex_package(
    app: AppHandle,
    state: State<'_, AppState>,
    sid: i64,
) -> Result<Value, String> {
    let (client, base) = client_and_base(&state)?;
    let (manifest_text, manifest) = fetch_ex_manifest(&client, &base, sid)
        .await
        .map_err(|(_, message)| message)?;
    let result =
        download_ex_package_inner(&app, &client, &base, sid, manifest_text, manifest).await?;
    let _ = refresh_ex_global_index(&app, &client, &base).await;
    Ok(result)
}

#[tauri::command]
async fn sync_ex_packages(
    app: AppHandle,
    state: State<'_, AppState>,
    sids: Vec<i64>,
) -> Result<Value, String> {
    let (client, base) = client_and_base(&state)?;

    let mut downloaded = 0u64;
    let mut updated = 0u64;
    let mut skipped = 0u64;
    let mut failed: Vec<Value> = Vec::new();

    for sid in sids {
        match fetch_ex_manifest(&client, &base, sid).await {
            Err((true, _)) => {
                skipped += 1;
            }
            Err((false, message)) => {
                failed.push(json!({ "sid": sid, "message": message }));
            }
            Ok((manifest_text, manifest)) => {
                let remote_sha = manifest["zip"]["sha256"]
                    .as_str()
                    .unwrap_or("")
                    .to_lowercase();
                let root = match excerption_root(&app) {
                    Ok(dir) => dir,
                    Err(message) => {
                        failed.push(json!({ "sid": sid, "message": message }));
                        continue;
                    }
                };
                let local_path = match excerption_manifest_path(&app, sid) {
                    Ok(path) => path,
                    Err(message) => {
                        failed.push(json!({ "sid": sid, "message": message }));
                        continue;
                    }
                };
                let had_local = local_path.is_file();
                let mut up_to_date = false;

                if let Ok(local_text) = fs::read_to_string(&local_path) {
                    if let Ok(local) = serde_json::from_str::<Value>(&local_text) {
                        let local_sha = local["zip"]["sha256"].as_str().unwrap_or("");
                        let remote_tm = manifest["ex_gen_tm"].as_str().unwrap_or("");
                        let local_tm = local["ex_gen_tm"].as_str().unwrap_or("");
                        let entry_rel = manifest["entry"].as_str().unwrap_or("");
                        let entry_ok =
                            entry_rel.is_empty() || root.join(entry_rel).is_file();
                        let content_same = if !remote_sha.is_empty() && !local_sha.is_empty() {
                            local_sha.eq_ignore_ascii_case(&remote_sha)
                        } else if !remote_tm.is_empty() && !local_tm.is_empty() {
                            remote_tm == local_tm
                        } else {
                            false
                        };
                        up_to_date = content_same && entry_ok;
                    }
                }

                if up_to_date {
                    skipped += 1;
                    continue;
                }

                match download_ex_package_inner(&app, &client, &base, sid, manifest_text, manifest)
                    .await
                {
                    Ok(_) => {
                        if had_local {
                            updated += 1;
                        } else {
                            downloaded += 1;
                        }
                    }
                    Err(message) => {
                        failed.push(json!({ "sid": sid, "message": message }));
                    }
                }
            }
        }
    }

    let global_index_error = match refresh_ex_global_index(&app, &client, &base).await {
        Ok(()) => Value::Null,
        Err(message) => Value::String(message),
    };

    Ok(json!({
        "downloaded": downloaded,
        "updated": updated,
        "skipped": skipped,
        "failed": failed,
        "global_index_error": global_index_error,
    }))
}

#[tauri::command]
fn list_offline_packages(app: AppHandle) -> Result<Vec<Value>, String> {
    let root = excerption_root(&app)?;
    let manifests_dir = root.join(".manifests");

    let mut packages = Vec::new();
    if let Ok(entries) = fs::read_dir(&manifests_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let file_name = entry.file_name().to_string_lossy().to_string();
            if !file_name.ends_with(".json") {
                continue;
            }
            let sid: i64 = match file_name.trim_end_matches(".json").parse() {
                Ok(v) => v,
                Err(_) => continue,
            };
            let manifest_text = match fs::read_to_string(&path) {
                Ok(text) => text,
                Err(_) => continue,
            };
            let manifest: Value = match serde_json::from_str(&manifest_text) {
                Ok(value) => value,
                Err(_) => continue,
            };
            let entry_rel = manifest["entry"]
                .as_str()
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("gen_ex/{}/index.html", sid));
            let entry_path = root.join(&entry_rel);
            if !entry_path.is_file() {
                continue;
            }
            packages.push(json!({
                "sid": sid,
                "section_title": manifest["section_title"],
                "ex_gen_tm": manifest["ex_gen_tm"],
                "generated_at": manifest["generated_at"],
                "zip_size": manifest["zip"]["size"],
                "entry_path": entry_path.to_string_lossy(),
                "entry_url": offline_entry_url(&entry_rel),
                "files": manifest["files"].as_object().map(|m| m.len()).unwrap_or(0),
            }));
        }
    }

    packages.sort_by_key(|item| item["sid"].as_i64().unwrap_or(0));
    Ok(packages)
}

#[tauri::command]
fn open_external(url: String) -> Result<(), String> {
    let trimmed = url.trim();
    if !(trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("mailto:"))
    {
        return Err("不支持的链接协议".into());
    }

    #[cfg(target_os = "linux")]
    let result = Command::new("xdg-open").arg(trimmed).spawn();
    #[cfg(target_os = "macos")]
    let result = Command::new("open").arg(trimmed).spawn();
    #[cfg(target_os = "windows")]
    let result = Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", trimmed])
        .spawn();

    result.map(|_| ()).map_err(|e| format!("无法打开浏览器: {}", e))
}

pub fn run() {
    tauri::Builder::default()
        .register_uri_scheme_protocol("bbsviewer", |ctx, request| {
            offline_protocol_response(ctx.app_handle(), request.uri().path())
        })
        .setup(|app| {
            let handle = app.handle().clone();
            let settings = load_settings(&handle);
            let cookie_path = handle
                .path()
                .app_config_dir()
                .map(|dir| dir.join("cookies.json"))
                .unwrap_or_else(|_| PathBuf::from("cookies.json"));
            let jar = Arc::new(PersistentCookieStore::load(cookie_path));
            let client = build_client(&settings, jar.clone())
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
            app.manage(AppState {
                inner: Mutex::new(Inner {
                    settings,
                    jar,
                    client,
                }),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            save_settings,
            login,
            logout,
            post_article,
            fetch_captcha,
            get_section_tree,
            get_article_list,
            get_article,
            download_ex_package,
            sync_ex_packages,
            list_offline_packages,
            open_external
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
