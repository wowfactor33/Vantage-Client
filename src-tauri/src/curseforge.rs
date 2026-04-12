use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const CURSEFORGE_API_BASE: &str = "https://api.curseforge.com/v1";
const MINECRAFT_GAME_ID: u32 = 432;
// Minecraft "Mods" class id in CurseForge's API.
const MINECRAFT_MODS_CLASS_ID: u32 = 6;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderStatus {
    pub modrinth: bool,
    pub curseforge: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit {
    pub provider: String,
    pub project_id: String,
    pub title: String,
    pub description: Option<String>,
    pub downloads: u64,
    pub author: String,
    pub icon_url: Option<String>,
    pub website_url: Option<String>,
    pub project_type: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedMod {
    pub project_id: String,
    pub version_id: String,
    pub version_name: String,
    pub version_number: String,
    pub game_version: String,
    pub loader: String,
    pub content_type: String,
    pub filename: String,
    pub download_url: String,
    pub installed_path: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModInstallResult {
    pub installed: Vec<ResolvedMod>,
    pub skipped: Vec<String>,
    pub mods_dir: String,
    pub notes: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct ApiResponse<T> {
    data: T,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SearchMod {
    id: u64,
    name: String,
    summary: Option<String>,
    #[serde(default)]
    download_count: u64,
    #[serde(default)]
    authors: Vec<ModAuthor>,
    logo: Option<ModAsset>,
    links: Option<ModLinks>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModAuthor {
    name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModAsset {
    url: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModLinks {
    website_url: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CurseForgeFile {
    id: u64,
    display_name: Option<String>,
    file_name: String,
    file_date: DateTime<Utc>,
    download_url: Option<String>,
    is_available: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Category {
    id: u32,
    name: String,
    slug: String,
    is_class: Option<bool>,
}

fn api_key() -> Result<String> {
    let value = std::env::var("CURSEFORGE_API_KEY")
        .context("CurseForge API key is missing. Add CURSEFORGE_API_KEY to src-tauri/.env or your environment.")?;
    let trimmed = value.trim().to_string();
    if trimmed.is_empty() {
        anyhow::bail!("CurseForge API key is empty. Add CURSEFORGE_API_KEY to src-tauri/.env or your environment.");
    }
    Ok(trimmed)
}

fn provider_client() -> Result<Client> {
    let api_key = api_key()?;
    Client::builder()
        .user_agent(format!("VantageClient/{}", env!("CARGO_PKG_VERSION")))
        .default_headers({
            let mut headers = reqwest::header::HeaderMap::new();
            headers.insert(reqwest::header::ACCEPT, "application/json".parse().unwrap());
            headers.insert("x-api-key", api_key.parse().context("Invalid CurseForge API key header value")?);
            headers
        })
        .build()
        .context("Failed to build CurseForge HTTP client")
}

fn loader_type(modloader: &str) -> Option<u8> {
    match modloader.trim().to_lowercase().as_str() {
        "forge" => Some(1),
        "fabric" => Some(4),
        "quilt" => Some(5),
        "neoforge" => Some(6),
        "vanilla" => None,
        _ => None,
    }
}

fn mod_file_name(project_id: &str, filename: &str) -> String {
    let ext = Path::new(filename)
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("jar");
    let safe = project_id.replace('/', "-");
    format!("{safe}.{ext}")
}

fn content_terms(content_type: &str) -> &'static [&'static str] {
    match content_type {
        "resourcepacks" => &["texture pack", "texture packs", "resource pack", "resource packs"],
        "shaders" => &["shader", "shaders"],
        "datapacks" => &["data pack", "data packs", "datapack", "datapacks"],
        _ => &["mods"],
    }
}

fn content_uses_loader(content_type: &str) -> bool {
    content_type == "mods"
}

fn content_dir_name(content_type: &str) -> &'static str {
    match content_type {
        "resourcepacks" => "resourcepacks",
        "shaders" => "shaderpacks",
        "datapacks" => "datapacks",
        _ => "mods",
    }
}

async fn resolve_class_ids(client: &Client, content_type: &str) -> Result<Vec<u32>> {
    if content_type == "mods" {
        return Ok(vec![MINECRAFT_MODS_CLASS_ID]);
    }

    let response: ApiResponse<Vec<Category>> = client
        .get(format!("{CURSEFORGE_API_BASE}/categories"))
        .query(&[
            ("gameId", MINECRAFT_GAME_ID.to_string()),
            ("classesOnly", "true".to_string()),
        ])
        .send()
        .await
        .context("Failed to query CurseForge category classes")?
        .error_for_status()
        .context("CurseForge category lookup failed")?
        .json()
        .await
        .context("Failed to decode CurseForge category classes")?;

    let terms = content_terms(content_type);
    Ok(response
        .data
        .into_iter()
        .filter(|category| category.is_class.unwrap_or(false))
        .filter(|category| {
            let haystack = format!("{} {}", category.name.to_lowercase(), category.slug.to_lowercase());
            terms.iter().any(|term| haystack.contains(term))
        })
        .map(|category| category.id)
        .collect())
}

async fn decode_error_body(response: reqwest::Response, fallback: &str) -> String {
    let status = response.status();
    match response.text().await {
        Ok(body) if !body.trim().is_empty() => format!("{fallback} ({status}): {body}"),
        _ => format!("{fallback} ({status})"),
    }
}

pub fn provider_status() -> ProviderStatus {
    ProviderStatus {
        modrinth: true,
        curseforge: api_key().is_ok(),
    }
}

pub async fn search_projects(query: &str, game_version: &str, modloader: &str, limit: usize) -> Result<Vec<SearchHit>> {
    search_projects_for_type(query, game_version, modloader, limit, "mods").await
}

pub async fn search_projects_for_type(
    query: &str,
    game_version: &str,
    modloader: &str,
    limit: usize,
    content_type: &str,
) -> Result<Vec<SearchHit>> {
    let client = provider_client()?;
    let class_ids = resolve_class_ids(&client, content_type).await?;
    if class_ids.is_empty() {
        return Ok(Vec::new());
    }
    let filter_attempts = [
        (Some(game_version.trim()), Some(modloader.trim())),
        (Some(game_version.trim()), None),
        (None, Some(modloader.trim())),
        (None, None),
    ];

    let mut last_error = None;
    let mut aggregated = Vec::new();

    for class_id in class_ids {
        let attempts = if content_uses_loader(content_type) {
            filter_attempts.to_vec()
        } else {
            vec![(Some(game_version.trim()), None), (None, None)]
        };

        for (version_filter, loader_filter) in attempts {
            let mut request = client.get(format!("{CURSEFORGE_API_BASE}/mods/search")).query(&[
                ("gameId", MINECRAFT_GAME_ID.to_string()),
                ("classId", class_id.to_string()),
                ("searchFilter", query.trim().to_string()),
                ("pageSize", limit.min(20).max(1).to_string()),
            ]);

            if let Some(version) = version_filter.filter(|value| !value.is_empty()) {
                request = request.query(&[("gameVersion", version.to_string())]);
            }

            if let Some(loader) = loader_filter.filter(|value| !value.is_empty() && content_uses_loader(content_type)) {
                if let Some(loader_type_id) = loader_type(loader) {
                    request = request.query(&[("modLoaderType", loader_type_id.to_string())]);
                }
            }

            let response = request
                .send()
                .await
                .with_context(|| format!("Failed to search CurseForge for {query}"))?;

            if !response.status().is_success() {
                last_error = Some(decode_error_body(response, &format!("CurseForge search failed for {query}")).await);
                continue;
            }

            let parsed: ApiResponse<Vec<SearchMod>> = response
                .json()
                .await
                .with_context(|| format!("Failed to decode CurseForge search response for {query}"))?;

            if !parsed.data.is_empty() || (version_filter.is_none() && loader_filter.is_none()) {
                aggregated.extend(parsed.data);
                break;
            }
        }
    }

    if aggregated.is_empty() && last_error.is_some() {
        return Err(anyhow::anyhow!(last_error.unwrap_or_else(|| format!("CurseForge search failed for {query}"))));
    }

    Ok(aggregated
        .into_iter()
        .map(|mod_item| SearchHit {
            provider: "curseforge".into(),
            project_id: mod_item.id.to_string(),
            title: mod_item.name,
            description: mod_item.summary,
            downloads: mod_item.download_count,
            author: mod_item
                .authors
                .first()
                .map(|author| author.name.clone())
                .unwrap_or_else(|| "Unknown".into()),
            icon_url: mod_item.logo.map(|logo| logo.url),
            website_url: mod_item.links.and_then(|links| links.website_url),
            project_type: content_type.to_string(),
        })
        .collect())
}

async fn resolve_download_url(client: &Client, mod_id: u64, file_id: u64) -> Result<String> {
    let response: ApiResponse<String> = client
        .get(format!("{CURSEFORGE_API_BASE}/mods/{mod_id}/files/{file_id}/download-url"))
        .send()
        .await
        .with_context(|| format!("Failed to resolve CurseForge download URL for mod {mod_id}"))?
        .error_for_status()
        .with_context(|| format!("CurseForge download URL lookup failed for mod {mod_id}"))?
        .json()
        .await
        .with_context(|| format!("Failed to decode CurseForge download URL for mod {mod_id}"))?;

    Ok(response.data)
}

async fn resolve_project_file(mod_id: u64, game_version: &str, modloader: &str) -> Result<Option<ResolvedMod>> {
    resolve_project_file_for_type(mod_id, game_version, modloader, "mods").await
}

async fn resolve_project_file_for_type(
    mod_id: u64,
    game_version: &str,
    modloader: &str,
    content_type: &str,
) -> Result<Option<ResolvedMod>> {
    let client = provider_client()?;
    let mut request = client
        .get(format!("{CURSEFORGE_API_BASE}/mods/{mod_id}/files"))
        .query(&[
            ("gameVersion", game_version.to_string()),
            ("pageSize", "50".to_string()),
        ]);

    if content_uses_loader(content_type) {
        if let Some(loader) = loader_type(modloader) {
            request = request.query(&[("modLoaderType", loader.to_string())]);
        }
    }

    let response: ApiResponse<Vec<CurseForgeFile>> = request
        .send()
        .await
        .with_context(|| format!("Failed to query CurseForge files for mod {mod_id}"))?
        .error_for_status()
        .with_context(|| format!("CurseForge returned an error for mod {mod_id}"))?
        .json()
        .await
        .with_context(|| format!("Failed to decode CurseForge file list for mod {mod_id}"))?;

    let mut candidates: Vec<CurseForgeFile> = response
        .data
        .into_iter()
        .filter(|file| file.is_available)
        .filter(|file| {
            if content_type == "mods" {
                file.file_name.ends_with(".jar")
            } else {
                file.file_name.ends_with(".zip") || file.file_name.ends_with(".jar")
            }
        })
        .collect();

    candidates.sort_by(|left, right| right.file_date.cmp(&left.file_date));

    let Some(file) = candidates.into_iter().next() else {
        return Ok(None);
    };

    let download_url = match file.download_url {
        Some(url) if !url.trim().is_empty() => url,
        _ => resolve_download_url(&client, mod_id, file.id).await?,
    };

    Ok(Some(ResolvedMod {
        project_id: mod_id.to_string(),
        version_id: file.id.to_string(),
        version_name: file
            .display_name
            .clone()
            .unwrap_or_else(|| file.file_name.clone()),
        version_number: file.id.to_string(),
        game_version: game_version.to_string(),
        loader: if content_uses_loader(content_type) { modloader.to_string() } else { "minecraft".into() },
        content_type: content_type.to_string(),
        filename: file.file_name,
        download_url,
        installed_path: None,
    }))
}

async fn download_mod(client: &Client, resolved: &ResolvedMod, mods_dir: &Path) -> Result<PathBuf> {
    let target_path = mods_dir.join(mod_file_name(&resolved.project_id, &resolved.filename));
    let bytes = client
        .get(&resolved.download_url)
        .send()
        .await
        .with_context(|| format!("Failed to download CurseForge project {}", resolved.project_id))?
        .error_for_status()
        .with_context(|| format!("Download failed for CurseForge project {}", resolved.project_id))?
        .bytes()
        .await
        .with_context(|| format!("Failed to read bytes for CurseForge project {}", resolved.project_id))?;

    std::fs::write(&target_path, bytes.as_ref())
        .with_context(|| format!("Failed to write {}", target_path.display()))?;

    Ok(target_path)
}

pub async fn install_projects(
    data_dir: &Path,
    instance_id: &str,
    game_version: &str,
    modloader: &str,
    project_ids: &[String],
) -> Result<ModInstallResult> {
    install_projects_for_type(data_dir, instance_id, game_version, modloader, project_ids, "mods").await
}

pub async fn install_projects_for_type(
    data_dir: &Path,
    instance_id: &str,
    game_version: &str,
    modloader: &str,
    project_ids: &[String],
    content_type: &str,
) -> Result<ModInstallResult> {
    let mods_dir = data_dir.join("instances").join(instance_id).join(content_dir_name(content_type));
    std::fs::create_dir_all(&mods_dir)
        .with_context(|| format!("Failed to create {}", mods_dir.display()))?;

    let client = provider_client()?;
    let mut installed = Vec::new();
    let mut skipped = Vec::new();
    let mut notes = vec![
        format!("Downloaded CurseForge files are placed in the selected instance's {} folder.", content_dir_name(content_type)),
        "Vantage installs the latest CurseForge file compatible with the selected Minecraft version and current filters.".into(),
    ];

    for project_id in project_ids {
        let Ok(mod_id) = project_id.parse::<u64>() else {
            skipped.push(project_id.clone());
            notes.push(format!("{project_id}: Invalid CurseForge mod id."));
            continue;
        };

        match resolve_project_file_for_type(mod_id, game_version, modloader, content_type).await {
            Ok(Some(mut resolved)) => match download_mod(&client, &resolved, &mods_dir).await {
                Ok(installed_path) => {
                    resolved.installed_path = Some(installed_path.to_string_lossy().to_string());
                    installed.push(resolved);
                }
                Err(error) => {
                    skipped.push(project_id.clone());
                    notes.push(format!("{project_id}: {error}"));
                }
            },
            Ok(None) => skipped.push(project_id.clone()),
            Err(error) => {
                skipped.push(project_id.clone());
                notes.push(format!("{project_id}: {error}"));
            }
        }
    }

    Ok(ModInstallResult {
        installed,
        skipped,
        mods_dir: mods_dir.to_string_lossy().to_string(),
        notes,
    })
}
