// Vantage Client - Main Library
use std::collections::HashSet;
use std::path::PathBuf;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State, Url};
use tokio::sync::Mutex;
use tauri_plugin_updater::UpdaterExt;
use window_vibrancy::{apply_vibrancy, NSVisualEffectMaterial};

mod pvp;
mod minecraft;
mod auth;
mod java;
mod modrinth;
mod curseforge;
mod reports;

pub use pvp::{PvpMode, PvpProfile};

// ── App State ────────────────────────────────────────────────────────────────

pub struct AppState {
    pub runtime_dir: PathBuf,
    pub support_dir: PathBuf,
    pub pvp_profile: Mutex<PvpProfile>,
    pub java_path: Mutex<Option<PathBuf>>,
    pub account: Mutex<Option<auth::Account>>,
}

pub struct PendingUpdate(pub Mutex<Option<tauri_plugin_updater::Update>>);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct UnifiedSearchHit {
    provider: String,
    project_id: String,
    project_type: String,
    title: String,
    description: Option<String>,
    downloads: u64,
    author: String,
    icon_url: Option<String>,
    website_url: Option<String>,
    categories: Vec<String>,
    display_categories: Vec<String>,
    versions: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct UnifiedSearchResponse {
    hits: Vec<UnifiedSearchHit>,
    warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct LauncherUpdateInfo {
    configured: bool,
    available: bool,
    current_version: String,
    version: Option<String>,
    date: Option<String>,
    body: Option<String>,
    status: String,
}

fn map_modrinth_hit(hit: modrinth::SearchHit) -> UnifiedSearchHit {
    let website_url = if hit.slug.trim().is_empty() {
        None
    } else {
        Some(format!("https://modrinth.com/mod/{}", hit.slug))
    };

    UnifiedSearchHit {
        provider: "modrinth".into(),
        project_id: hit.project_id,
        project_type: hit.project_type,
        title: hit.title,
        description: hit.description,
        downloads: hit.downloads,
        author: hit.author,
        icon_url: hit.icon_url,
        website_url,
        categories: hit.categories.clone(),
        display_categories: if hit.display_categories.is_empty() {
            hit.categories
        } else {
            hit.display_categories
        },
        versions: hit.versions,
    }
}

fn map_curseforge_hit(hit: curseforge::SearchHit) -> UnifiedSearchHit {
    UnifiedSearchHit {
        provider: "curseforge".into(),
        project_id: hit.project_id,
        project_type: hit.project_type,
        title: hit.title,
        description: hit.description,
        downloads: hit.downloads,
        author: hit.author,
        icon_url: hit.icon_url,
        website_url: hit.website_url,
        categories: Vec::new(),
        display_categories: Vec::new(),
        versions: Vec::new(),
    }
}

fn normalized_search_text(value: &str) -> String {
    let mut normalized = value.trim().to_lowercase();
    let replacements = [
        ("armour", "armor"),
        ("colour", "color"),
        ("optimise", "optimize"),
        ("optimised", "optimized"),
        ("behaviour", "behavior"),
        ("favourite", "favorite"),
        ("defence", "defense"),
        ("centre", "center"),
        ("customise", "customize"),
        ("customised", "customized"),
    ];

    for (from, to) in replacements {
        normalized = normalized.replace(from, to);
    }

    normalized
}

fn search_query_variants(query: &str) -> Vec<String> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }

    let mut seen = HashSet::new();
    let mut variants = Vec::new();

    for candidate in [trimmed.to_string(), normalized_search_text(trimmed)] {
        let normalized_key = candidate.trim().to_lowercase();
        if !normalized_key.is_empty() && seen.insert(normalized_key) {
            variants.push(candidate);
        }
    }

    variants
}

fn content_type_matches(requested: &str, actual: &str) -> bool {
    matches!(
        (requested, actual),
        ("mods", "mod")
            | ("mods", "mods")
            | ("resourcepacks", "resourcepack")
            | ("resourcepacks", "resourcepacks")
            | ("shaders", "shader")
            | ("shaders", "shaders")
            | ("datapacks", "datapack")
            | ("datapacks", "datapacks")
    ) || requested == actual
}

fn updater_pubkey() -> Option<String> {
    std::env::var("VANTAGE_UPDATE_PUBKEY")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn updater_endpoints() -> Vec<Url> {
    std::env::var("VANTAGE_UPDATE_ENDPOINTS")
        .ok()
        .map(|value| {
            value
                .split(|character| character == ',' || character == '\n')
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .filter_map(|value| Url::parse(value).ok())
                .collect()
        })
        .unwrap_or_default()
}

fn updater_is_configured() -> bool {
    updater_pubkey().is_some() && !updater_endpoints().is_empty()
}

async fn build_updater(app: &AppHandle) -> Result<tauri_plugin_updater::Updater, String> {
    let Some(pubkey) = updater_pubkey() else {
        return Err("Updater is not configured yet. Add VANTAGE_UPDATE_PUBKEY to src-tauri/.env.".into());
    };
    let endpoints = updater_endpoints();
    if endpoints.is_empty() {
        return Err("Updater is not configured yet. Add VANTAGE_UPDATE_ENDPOINTS to src-tauri/.env.".into());
    }

    let mut builder = app.updater_builder();
    builder = builder.pubkey(pubkey);
    builder = builder
        .endpoints(endpoints)
        .map_err(|error| format!("Failed to configure update endpoints: {error}"))?;
    builder
        .build()
        .map_err(|error| format!("Failed to build updater: {error}"))
}

// ── Commands ──────────────────────────────────────────────────────────────────

#[tauri::command]
async fn get_pvp_profile(state: State<'_, AppState>) -> Result<PvpProfile, String> {
    let profile = state.pvp_profile.lock().await;
    Ok(profile.clone())
}

#[tauri::command]
async fn set_pvp_mode(mode: PvpMode, state: State<'_, AppState>) -> Result<(), String> {
    let mut profile = state.pvp_profile.lock().await;
    profile.set_mode(mode);
    Ok(())
}

#[tauri::command]
async fn get_launcher_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[tauri::command]
async fn get_app_dir(state: State<'_, AppState>) -> Result<String, String> {
    Ok(state.runtime_dir.to_string_lossy().to_string())
}

#[tauri::command]
async fn launch_minecraft(
    instance_id: String,
    version: String,
    modloader: String,
    managed_project_ids: Vec<String>,
    pvp_mode: PvpMode,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<(), String> {
    let java = state.java_path.lock().await;
    let java_path = java.clone();
    let data_dir = state.runtime_dir.clone();
    drop(java);

    let pvp_profile = {
        let p = state.pvp_profile.lock().await;
        p.clone()
    };
    let current_account = match auth::load_account(&state.support_dir).map_err(|e| e.to_string())? {
        Some(account) => Some(account),
        None => {
            let account = state.account.lock().await;
            account.clone()
        }
    };
    let resolved_account = auth::prepare_account_for_launch(&state.support_dir, current_account)
        .await
        .map_err(|e| e.to_string())?;

    let resolved_java = minecraft::launch(
        &app,
        java_path,
        data_dir,
        instance_id,
        version,
        modloader,
        managed_project_ids,
        pvp_mode,
        pvp_profile,
        resolved_account.clone(),
    )
    .await
    .map_err(|e| e.to_string())?;

    let mut java_path = state.java_path.lock().await;
    *java_path = Some(resolved_java);
    let mut account = state.account.lock().await;
    *account = Some(resolved_account);
    Ok(())
}

#[tauri::command]
async fn get_account(state: State<'_, AppState>) -> Result<Option<auth::AccountSummary>, String> {
    let current = auth::load_account(&state.support_dir).map_err(|e| e.to_string())?;
    let mut account = state.account.lock().await;
    *account = current.clone();
    Ok(current.as_ref().map(|value| value.summary()))
}

#[tauri::command]
async fn initiate_ms_auth(
    client_id: String,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<auth::DeviceCodeFlowStart, String> {
    auth::initiate_ms_auth(app, state.support_dir.clone(), &client_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn logout_account(state: State<'_, AppState>) -> Result<(), String> {
    let existing = auth::load_account(&state.support_dir).map_err(|e| e.to_string())?;
    auth::logout_backend_session(existing.as_ref())
        .await
        .map_err(|e| e.to_string())?;
    auth::save_account(&state.support_dir, None).map_err(|e| e.to_string())?;
    let mut current = state.account.lock().await;
    *current = None;
    Ok(())
}

#[tauri::command]
async fn check_java(state: State<'_, AppState>) -> Result<Option<String>, String> {
    let found = if let Some(managed_java) = java::find_managed_java(&state.runtime_dir) {
        Some(managed_java)
    } else {
        java::detect_java().await
    };
    if let Some(ref path) = found {
        let mut java_path = state.java_path.lock().await;
        *java_path = Some(path.clone());
    }
    Ok(found.map(|p| p.to_string_lossy().to_string()))
}

#[tauri::command]
async fn install_managed_java(state: State<'_, AppState>) -> Result<String, String> {
    let java_path = java::ensure_managed_java(&state.runtime_dir, 17)
        .await
        .map_err(|e| e.to_string())?;

    let mut current = state.java_path.lock().await;
    *current = Some(java_path.clone());
    Ok(java_path.to_string_lossy().to_string())
}

#[tauri::command]
async fn install_modrinth_mods(
    instance_id: String,
    version: String,
    modloader: String,
    project_ids: Vec<String>,
    state: State<'_, AppState>,
) -> Result<modrinth::ModInstallResult, String> {
    modrinth::install_projects(&state.runtime_dir, &instance_id, &version, &modloader, &project_ids)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn search_modrinth_projects(
    query: String,
    version: String,
    modloader: String,
    limit: Option<usize>,
) -> Result<Vec<modrinth::SearchHit>, String> {
    modrinth::search_projects(&query, &version, &modloader, limit.unwrap_or(8))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn install_curseforge_mods(
    instance_id: String,
    version: String,
    modloader: String,
    project_ids: Vec<String>,
    state: State<'_, AppState>,
) -> Result<curseforge::ModInstallResult, String> {
    curseforge::install_projects(&state.runtime_dir, &instance_id, &version, &modloader, &project_ids)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn install_modrinth_content(
    instance_id: String,
    version: String,
    modloader: String,
    content_type: String,
    project_ids: Vec<String>,
    state: State<'_, AppState>,
) -> Result<modrinth::ContentInstallResult, String> {
    modrinth::install_projects_for_type(
        &state.runtime_dir,
        &instance_id,
        &version,
        &modloader,
        &project_ids,
        &content_type,
    )
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn install_curseforge_content(
    instance_id: String,
    version: String,
    modloader: String,
    content_type: String,
    project_ids: Vec<String>,
    state: State<'_, AppState>,
) -> Result<curseforge::ModInstallResult, String> {
    curseforge::install_projects_for_type(
        &state.runtime_dir,
        &instance_id,
        &version,
        &modloader,
        &project_ids,
        &content_type,
    )
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn search_curseforge_projects(
    query: String,
    version: String,
    modloader: String,
    limit: Option<usize>,
) -> Result<Vec<curseforge::SearchHit>, String> {
    curseforge::search_projects(&query, &version, &modloader, limit.unwrap_or(8))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn search_mod_projects(
    query: String,
    version: String,
    modloader: String,
    limit: Option<usize>,
) -> Result<UnifiedSearchResponse, String> {
    let variants = search_query_variants(&query);
    if variants.is_empty() {
        return Ok(UnifiedSearchResponse {
            hits: Vec::new(),
            warnings: Vec::new(),
        });
    }

    let limit = limit.unwrap_or(12).clamp(1, 20);
    let curseforge_enabled = curseforge::provider_status().curseforge;

    let mut hits = Vec::new();
    let mut warnings = Vec::new();
    let mut successful_provider = false;

    for variant in variants {
        let modrinth_future = modrinth::search_projects(&variant, &version, &modloader, limit);
        let curseforge_future = async {
            if curseforge_enabled {
                Some(curseforge::search_projects(&variant, &version, &modloader, limit).await)
            } else {
                None
            }
        };

        let (modrinth_result, curseforge_result) = tokio::join!(modrinth_future, curseforge_future);

        match modrinth_result {
            Ok(results) => {
                successful_provider = true;
                hits.extend(results.into_iter().map(map_modrinth_hit));
            }
            Err(error) => warnings.push(format!("Modrinth ({variant}): {error}")),
        }

        match curseforge_result {
            Some(Ok(results)) => {
                successful_provider = true;
                hits.extend(results.into_iter().map(map_curseforge_hit));
            }
            Some(Err(error)) => warnings.push(format!("CurseForge ({variant}): {error}")),
            None => {}
        }
    }

    if !successful_provider {
        return Err(if warnings.is_empty() {
            "Mod search failed.".into()
        } else {
            warnings.join(" | ")
        });
    }

    hits.sort_by(|left, right| {
        right.downloads
            .cmp(&left.downloads)
            .then_with(|| left.title.to_lowercase().cmp(&right.title.to_lowercase()))
    });
    hits.dedup_by(|left, right| left.provider == right.provider && left.project_id == right.project_id);

    Ok(UnifiedSearchResponse { hits, warnings })
}

#[tauri::command]
async fn search_instance_content(
    query: String,
    version: String,
    modloader: String,
    content_type: String,
    limit: Option<usize>,
) -> Result<UnifiedSearchResponse, String> {
    let variants = search_query_variants(&query);
    if variants.is_empty() {
        return Ok(UnifiedSearchResponse {
            hits: Vec::new(),
            warnings: Vec::new(),
        });
    }

    let limit = limit.unwrap_or(12).clamp(1, 20);
    let curseforge_enabled = curseforge::provider_status().curseforge;
    let mut hits = Vec::new();
    let mut warnings = Vec::new();
    let mut successful_provider = false;

    for variant in variants {
        let modrinth_future = modrinth::search_projects_for_type(&variant, &version, &modloader, limit, &content_type);
        let curseforge_future = async {
            if curseforge_enabled {
                Some(curseforge::search_projects_for_type(&variant, &version, &modloader, limit, &content_type).await)
            } else {
                None
            }
        };

        let (modrinth_result, curseforge_result) = tokio::join!(modrinth_future, curseforge_future);

        match modrinth_result {
            Ok(results) => {
                successful_provider = true;
                hits.extend(results.into_iter().map(map_modrinth_hit));
            }
            Err(error) => warnings.push(format!("Modrinth ({variant}): {error}")),
        }

        match curseforge_result {
            Some(Ok(results)) => {
                successful_provider = true;
                hits.extend(results.into_iter().map(map_curseforge_hit));
            }
            Some(Err(error)) => warnings.push(format!("CurseForge ({variant}): {error}")),
            None => {}
        }
    }

    if !successful_provider {
        return Err(if warnings.is_empty() {
            "Content search failed.".into()
        } else {
            warnings.join(" | ")
        });
    }

    hits.retain(|hit| content_type_matches(&content_type, &hit.project_type));
    hits.sort_by(|left, right| {
        right.downloads
            .cmp(&left.downloads)
            .then_with(|| left.title.to_lowercase().cmp(&right.title.to_lowercase()))
    });
    hits.dedup_by(|left, right| left.provider == right.provider && left.project_id == right.project_id);

    Ok(UnifiedSearchResponse { hits, warnings })
}

#[tauri::command]
fn get_mod_provider_status() -> curseforge::ProviderStatus {
    curseforge::provider_status()
}

#[tauri::command]
async fn create_error_report(
    request: reports::ErrorReportRequest,
    state: State<'_, AppState>,
) -> Result<reports::ErrorReportResult, String> {
    reports::create_error_report(&state.support_dir, request).map_err(|e| e.to_string())
}

#[tauri::command]
async fn check_for_launcher_updates(
    app: AppHandle,
    pending_update: State<'_, PendingUpdate>,
) -> Result<LauncherUpdateInfo, String> {
    let current_version = env!("CARGO_PKG_VERSION").to_string();
    if !updater_is_configured() {
        let mut pending = pending_update.0.lock().await;
        *pending = None;
        return Ok(LauncherUpdateInfo {
            configured: false,
            available: false,
            current_version,
            version: None,
            date: None,
            body: None,
            status: "Updater is not configured yet.".into(),
        });
    }

    let updater = build_updater(&app).await?;
    let update = updater
        .check()
        .await
        .map_err(|error| format!("Update check failed: {error}"))?;

    let mut pending = pending_update.0.lock().await;
    if let Some(update) = update {
        let info = LauncherUpdateInfo {
            configured: true,
            available: true,
            current_version,
            version: Some(update.version.clone()),
            date: update.date.map(|value| value.to_string()),
            body: update.body.clone(),
            status: format!("Update {} is ready to install.", update.version),
        };
        *pending = Some(update);
        Ok(info)
    } else {
        *pending = None;
        Ok(LauncherUpdateInfo {
            configured: true,
            available: false,
            current_version,
            version: None,
            date: None,
            body: None,
            status: "You already have the latest version of Vantage.".into(),
        })
    }
}

#[tauri::command]
async fn install_launcher_update(
    app: AppHandle,
    pending_update: State<'_, PendingUpdate>,
) -> Result<LauncherUpdateInfo, String> {
    let current_version = env!("CARGO_PKG_VERSION").to_string();
    let update = {
        let mut pending = pending_update.0.lock().await;
        pending.take()
    };

    let update = match update {
        Some(update) => update,
        None => {
            let updater = build_updater(&app).await?;
            match updater
                .check()
                .await
                .map_err(|error| format!("Update check failed: {error}"))?
            {
                Some(update) => update,
                None => {
                    return Ok(LauncherUpdateInfo {
                        configured: updater_is_configured(),
                        available: false,
                        current_version,
                        version: None,
                        date: None,
                        body: None,
                        status: "No update is waiting to install.".into(),
                    })
                }
            }
        }
    };

    let target_version = update.version.clone();
    let target_date = update.date.map(|value| value.to_string());
    let target_body = update.body.clone();

    update
        .download_and_install(
            |chunk_length, content_length| {
                let _ = app.emit(
                    "launcher-update-progress",
                    serde_json::json!({
                        "chunkLength": chunk_length,
                        "contentLength": content_length,
                        "version": target_version,
                    }),
                );
            },
            || {
                let _ = app.emit("launcher-update-downloaded", serde_json::json!({ "version": target_version }));
            },
        )
        .await
        .map_err(|error| format!("Update install failed: {error}"))?;

    Ok(LauncherUpdateInfo {
        configured: true,
        available: true,
        current_version,
        version: Some(target_version.clone()),
        date: target_date,
        body: target_body,
        status: format!("Vantage {target_version} was installed. Restart the launcher to finish the update."),
    })
}

// ── Run ───────────────────────────────────────────────────────────────────────

fn load_env_files() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    for path in [
        manifest_dir.join(".env"),
        manifest_dir.join(".env.local"),
        manifest_dir.parent().map(|path| path.join(".env")).unwrap_or_default(),
        manifest_dir.parent().map(|path| path.join(".env.local")).unwrap_or_default(),
    ] {
        if path.as_os_str().is_empty() {
            continue;
        }

        let _ = dotenvy::from_path_override(path);
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    load_env_files();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            // 1. Get the main window and apply vibrancy
            let window = app.get_webview_window("main").unwrap();
    
            #[cfg(target_os = "macos")]
            apply_vibrancy(&window, NSVisualEffectMaterial::FullScreenUI, None, None)
                .expect("Unsupported platform! 'apply_vibrancy' is only supported on macOS");


            // 2. Resolve App Data Directory
            let support_dir = app
                .path()
                .app_data_dir()
                .expect("Failed to resolve app data dir");
            let runtime_dir = dirs::home_dir()
                .map(|home| home.join(".vantage"))
                .unwrap_or_else(|| support_dir.clone());

            std::fs::create_dir_all(&support_dir).ok();
            std::fs::create_dir_all(support_dir.join("reports")).ok();
            std::fs::create_dir_all(&runtime_dir).ok();

            for dir_name in [
                "instances",
                "versions",
                "assets",
                "libraries",
                "mod-cache",
                "fabric-cache",
                "downloads",
                "java-runtimes",
            ] {
                let source = support_dir.join(dir_name);
                let target = runtime_dir.join(dir_name);

                if !target.exists() && source.exists() {
                    let _ = std::fs::rename(&source, &target);
                }

                std::fs::create_dir_all(&target).ok();
            }

            // 3. Manage State
            let saved_account = auth::load_account(&support_dir).ok().flatten();

            app.manage(AppState {
                runtime_dir,
                support_dir,
                pvp_profile: Mutex::new(PvpProfile::default()),
                java_path: Mutex::new(None),
                account: Mutex::new(saved_account),
            });
            app.manage(PendingUpdate(Mutex::new(None)));

            tauri::async_runtime::spawn(async {
                auth::warm_auth_service().await;
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_pvp_profile,
            set_pvp_mode,
            get_launcher_version,
            get_app_dir,
            launch_minecraft,
            get_account,
            initiate_ms_auth,
            logout_account,
            check_java,
            install_managed_java,
            install_modrinth_mods,
            search_modrinth_projects,
            install_curseforge_mods,
            search_curseforge_projects,
            search_mod_projects,
            search_instance_content,
            install_modrinth_content,
            install_curseforge_content,
            get_mod_provider_status,
            create_error_report,
            check_for_launcher_updates,
            install_launcher_update,
        ])
        .run(tauri::generate_context!())
        .expect("Error while running Vantage Client");
}
