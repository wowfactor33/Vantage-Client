use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

const MODRINTH_API_BASE: &str = "https://api.modrinth.com/v2";

#[derive(Debug, Deserialize)]
struct ModrinthVersion {
    id: String,
    name: String,
    version_number: String,
    date_published: DateTime<Utc>,
    game_versions: Vec<String>,
    loaders: Vec<String>,
    files: Vec<ModrinthFile>,
}

#[derive(Debug, Deserialize)]
struct ModrinthFile {
    url: String,
    filename: String,
    primary: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedContent {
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
pub struct ContentInstallResult {
    pub installed: Vec<ResolvedContent>,
    pub skipped: Vec<String>,
    pub content_dir: String,
    pub content_type: String,
    pub notes: Vec<String>,
}

pub type ResolvedMod = ResolvedContent;
pub type ModInstallResult = ContentInstallResult;

#[derive(Debug, Deserialize)]
struct SearchResponse {
    hits: Vec<SearchHit>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit {
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub title: String,
    pub description: Option<String>,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub display_categories: Vec<String>,
    #[serde(default)]
    pub downloads: u64,
    #[serde(default)]
    pub follows: u64,
    pub icon_url: Option<String>,
    #[serde(default)]
    pub project_id: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub versions: Vec<String>,
    pub latest_version: Option<String>,
    #[serde(default)]
    pub project_type: String,
}

fn client() -> Result<Client> {
    Client::builder()
        .user_agent(format!("VantageClient/{}", env!("CARGO_PKG_VERSION")))
        .build()
        .context("Failed to build Modrinth HTTP client")
}

fn mod_file_name(project_id: &str) -> String {
    format!("{}.jar", project_id.replace('/', "-"))
}

fn content_file_name(project_id: &str, filename: &str) -> String {
    let ext = Path::new(filename)
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("zip");
    let safe = project_id.replace('/', "-");
    format!("{safe}.{ext}")
}

fn mod_file_stem(project_id: &str) -> String {
    project_id.replace('/', "-")
}

fn canonical_project_id(project_id: &str) -> (&str, Option<&'static str>) {
    match project_id {
        "oldcombatedit" => (
            "golden-age-combat",
            Some("Mapped oldcombatedit to golden-age-combat because Modrinth does not currently expose a live project at oldcombatedit."),
        ),
        _ => (project_id, None),
    }
}

fn project_id_candidates(project_id: &str) -> &'static [&'static str] {
    match project_id {
        "oldcombatedit" => &["golden-age-combat"],
        // Better Combat's dependency moved from the older playeranimator project
        // to the newer player-animation-library listing for recent Minecraft builds.
        "playeranimator" => &["playeranimator", "player-animation-library"],
        _ => &[],
    }
}

fn project_dependencies(project_id: &str) -> &'static [&'static str] {
    match project_id {
        "oldcombatedit" | "golden-age-combat" => &["fabric-api", "puzzles-lib", "forge-config-api-port"],
        "better-combat" => &["fabric-api", "playeranimator", "cloth-config"],
        "viafabricplus" => &["fabric-api"],
        "appleskin" => &["fabric-api"],
        "not-enough-animations" => &["fabric-api"],
        "inventory-hud" => &["fabric-api"],
        "playeranimator" | "player-animation-library" => &["fabric-api"],
        _ => &[],
    }
}

fn expand_project_ids(project_ids: &[String]) -> Vec<String> {
    let mut expanded = Vec::new();
    let mut seen = HashSet::new();
    let mut queue: Vec<String> = project_ids.to_vec();

    if !queue.is_empty() {
        queue.push("fabric-api".into());
    }

    while let Some(project_id) = queue.pop() {
        if !seen.insert(project_id.clone()) {
            continue;
        }

        expanded.push(project_id.clone());
        for dependency in project_dependencies(&project_id) {
            queue.push((*dependency).to_string());
        }
    }

    expanded
}

fn resolve_loader(loaders: &[String], preferred_loader: &str) -> Option<String> {
    let preferred = preferred_loader.trim().to_lowercase();

    if preferred == "vanilla" {
        if loaders.iter().any(|loader| loader == "minecraft") {
            return Some("minecraft".into());
        }
        return None;
    }

    if preferred == "fabric" {
        if loaders.iter().any(|loader| loader == "fabric") {
            return Some("fabric".into());
        }
        return None;
    }

    if preferred == "quilt" {
        if loaders.iter().any(|loader| loader == "quilt") {
            return Some("quilt".into());
        }
        return None;
    }

    if preferred == "forge" {
        if loaders.iter().any(|loader| loader == "forge") {
            return Some("forge".into());
        }
        return None;
    }

    if preferred == "neoforge" {
        if loaders.iter().any(|loader| loader == "neoforge") {
            return Some("neoforge".into());
        }
        return None;
    }

    if loaders.iter().any(|loader| loader == "fabric") {
        return Some("fabric".into());
    }

    if loaders.iter().any(|loader| loader == "quilt") {
        return Some("quilt".into());
    }

    if loaders.iter().any(|loader| loader == "forge") {
        return Some("forge".into());
    }

    if loaders.iter().any(|loader| loader == "neoforge") {
        return Some("neoforge".into());
    }

    if loaders.iter().any(|loader| loader == "minecraft") {
        return Some("minecraft".into());
    }

    if loaders.is_empty() {
        return Some("unknown".into());
    }

    None
}

fn primary_file(files: &[ModrinthFile]) -> Option<&ModrinthFile> {
    files.iter()
        .find(|file| file.primary)
        .or_else(|| files.iter().find(|file| file.filename.ends_with(".jar")))
        .or_else(|| files.first())
}

async fn decode_error_body(response: reqwest::Response, fallback: &str) -> String {
    let status = response.status();
    match response.text().await {
        Ok(body) if !body.trim().is_empty() => format!("{fallback} ({status}): {body}"),
        _ => format!("{fallback} ({status})"),
    }
}

pub async fn resolve_project_version(project_id: &str, game_version: &str, preferred_loader: &str) -> Result<Option<ResolvedMod>> {
    resolve_project_version_for_type(project_id, game_version, preferred_loader, "mods").await
}

fn modrinth_project_type(content_type: &str) -> Option<&'static str> {
    match content_type {
        "mods" => Some("mod"),
        "resourcepacks" => Some("resourcepack"),
        "shaders" => Some("shader"),
        "datapacks" => None,
        _ => Some("mod"),
    }
}

fn content_dir_name(content_type: &str) -> &'static str {
    match content_type {
        "resourcepacks" => "resourcepacks",
        "shaders" => "shaderpacks",
        "datapacks" => "datapacks",
        _ => "mods",
    }
}

fn content_uses_loader(content_type: &str) -> bool {
    content_type == "mods"
}

pub async fn resolve_project_version_for_type(
    project_id: &str,
    game_version: &str,
    preferred_loader: &str,
    content_type: &str,
) -> Result<Option<ResolvedContent>> {
    let Some(_) = modrinth_project_type(content_type) else {
        return Ok(None);
    };

    let candidate_ids: Vec<&str> = match project_id_candidates(project_id) {
        [] => {
            let (canonical_id, _) = canonical_project_id(project_id);
            vec![canonical_id]
        }
        ids => ids.to_vec(),
    };

    let client = client()?;
    let mut last_error = None;

    for candidate_id in candidate_ids {
        let url = format!("{MODRINTH_API_BASE}/project/{candidate_id}/version");
        let response = client
            .get(&url)
            .send()
            .await
            .with_context(|| format!("Failed to query Modrinth for {candidate_id}"))?;

        let response = match response.error_for_status() {
            Ok(success) => success,
            Err(error) => {
                last_error = Some(anyhow::anyhow!("Modrinth returned an error for {candidate_id}: {error}"));
                continue;
            }
        };

        let versions: Vec<ModrinthVersion> = response
            .json()
            .await
            .with_context(|| format!("Failed to decode Modrinth response for {candidate_id}"))?;

        let mut candidates: Vec<ModrinthVersion> = versions
            .into_iter()
            .filter(|version| version.game_versions.iter().any(|value| value == game_version))
            .filter(|version| {
                if content_uses_loader(content_type) {
                    resolve_loader(&version.loaders, preferred_loader).is_some()
                } else {
                    true
                }
            })
            .collect();

        candidates.sort_by(|left, right| right.date_published.cmp(&left.date_published));

        let Some(version) = candidates.into_iter().next() else {
            continue;
        };

        let Some(file) = primary_file(&version.files) else {
            continue;
        };

        let loader = if content_uses_loader(content_type) {
            resolve_loader(&version.loaders, preferred_loader).unwrap_or_else(|| "unknown".into())
        } else {
            "minecraft".into()
        };

        return Ok(Some(ResolvedContent {
            project_id: project_id.to_string(),
            version_id: version.id,
            version_name: version.name,
            version_number: version.version_number,
            game_version: game_version.to_string(),
            loader,
            content_type: content_type.to_string(),
            filename: file.filename.clone(),
            download_url: file.url.clone(),
            installed_path: None,
        }));
    }

    if let Some(error) = last_error {
        return Err(error);
    }

    Ok(None)
}

async fn download_mod(client: &Client, resolved: &ResolvedMod, mods_dir: &Path) -> Result<PathBuf> {
    let target_path = if resolved.content_type == "mods" {
        mods_dir.join(mod_file_name(&resolved.project_id))
    } else {
        mods_dir.join(content_file_name(&resolved.project_id, &resolved.filename))
    };
    let bytes = client
        .get(&resolved.download_url)
        .send()
        .await
        .with_context(|| format!("Failed to download {}", resolved.project_id))?
        .error_for_status()
        .with_context(|| format!("Download failed for {}", resolved.project_id))?
        .bytes()
        .await
        .with_context(|| format!("Failed to read bytes for {}", resolved.project_id))?;

    std::fs::write(&target_path, bytes.as_ref())
        .with_context(|| format!("Failed to write {}", target_path.display()))?;

    Ok(target_path)
}

fn detect_vantage_managed_projects(mods_dir: &Path) -> Vec<String> {
    let mut installed = HashSet::new();
    let known_project_ids = [
        "oldcombatedit",
        "golden-age-combat",
        "better-combat",
        "reach-entity-attributes",
        "combat-roll",
        "viafabricplus",
        "sodium",
        "lithium",
        "ferrite-core",
        "iris",
        "modmenu",
        "inventory-hud",
        "not-enough-animations",
        "appleskin",
        "fabric-api",
        "cloth-config",
        "playeranimator",
        "player-animation-library",
        "puzzles-lib",
        "forge-config-api-port",
    ];

    let Ok(entries) = std::fs::read_dir(mods_dir) else {
        return Vec::new();
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("jar") {
            continue;
        }

        let Some(stem) = path.file_stem().and_then(|value| value.to_str()) else {
            continue;
        };

        for project_id in known_project_ids {
            if stem == mod_file_stem(project_id) {
                installed.insert(project_id.to_string());
            }
        }
    }

    installed.into_iter().collect()
}

pub async fn heal_instance_dependencies(data_dir: &Path, instance_id: &str, game_version: &str, modloader: &str) -> Result<Vec<String>> {
    let mods_dir = data_dir.join("instances").join(instance_id).join("mods");
    std::fs::create_dir_all(&mods_dir)
        .with_context(|| format!("Failed to create {}", mods_dir.display()))?;

    let installed_projects = detect_vantage_managed_projects(&mods_dir);
    if installed_projects.is_empty() {
        return Ok(Vec::new());
    }

    let expanded_projects = expand_project_ids(&installed_projects);
    let missing_projects: Vec<String> = expanded_projects
        .into_iter()
        .filter(|project_id| !mods_dir.join(mod_file_name(project_id)).exists())
        .collect();

    if missing_projects.is_empty() {
        return Ok(Vec::new());
    }

    let result = install_projects(data_dir, instance_id, game_version, modloader, &missing_projects).await?;
    Ok(result.installed.into_iter().map(|mod_file| mod_file.project_id).collect())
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
) -> Result<ContentInstallResult> {
    let mods_dir = data_dir.join("instances").join(instance_id).join(content_dir_name(content_type));
    std::fs::create_dir_all(&mods_dir)
        .with_context(|| format!("Failed to create {}", mods_dir.display()))?;

    let client = client()?;
    let mut installed = Vec::new();
    let mut skipped = Vec::new();
    let mut seen = HashSet::new();
    let mut notes = vec![format!(
        "Downloaded files are placed in the selected instance's {} folder.",
        content_dir_name(content_type)
    )];

    if content_type == "mods" {
        notes.push("Automatic updates come from Modrinth's latest compatible version for the chosen Minecraft version.".into());
    }

    let expanded_project_ids = if content_type == "mods" {
        expand_project_ids(project_ids)
    } else {
        project_ids.to_vec()
    };
    if content_type == "mods" && expanded_project_ids.len() > project_ids.len() {
        notes.push("Vantage auto-added shared Fabric dependency mods required by the selected stack.".into());
    }

    for project_id in &expanded_project_ids {
        if !seen.insert(project_id.clone()) {
            continue;
        }

        if content_type == "mods" {
            let (_, alias_note) = canonical_project_id(project_id);
            if let Some(note) = alias_note {
                notes.push(note.into());
            }
        }

        match resolve_project_version_for_type(project_id, game_version, modloader, content_type).await {
            Ok(Some(mut resolved)) => {
                match download_mod(&client, &resolved, &mods_dir).await {
                    Ok(installed_path) => {
                        resolved.installed_path = Some(installed_path.to_string_lossy().to_string());
                        installed.push(resolved);
                    }
                    Err(error) => {
                        skipped.push(project_id.clone());
                        notes.push(format!("{project_id}: {error}"));
                    }
                }
            }
            Ok(None) => skipped.push(project_id.clone()),
            Err(error) => {
                skipped.push(project_id.clone());
                notes.push(format!("{project_id}: {error}"));
            }
        }
    }

    if content_type == "mods" && expanded_project_ids.iter().any(|project_id| project_id == "viafabricplus") {
        notes.push(
            "ViaFabricPlus can help one modern client connect across many server versions, but true join-time automatic protocol switching still depends on ViaFabricPlus and other installed mods supporting that target version."
                .into(),
        );
    }

    Ok(ContentInstallResult {
        installed,
        skipped,
        content_dir: mods_dir.to_string_lossy().to_string(),
        content_type: content_type.to_string(),
        notes,
    })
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
    let Some(project_type) = modrinth_project_type(content_type) else {
        return Ok(Vec::new());
    };

    let client = client()?;
    let attempts = if content_uses_loader(content_type) {
        vec![
            (Some(game_version.trim()), Some(modloader.trim())),
            (Some(game_version.trim()), None),
            (None, Some(modloader.trim())),
            (None, None),
        ]
    } else {
        vec![(Some(game_version.trim()), None), (None, None)]
    };

    let mut last_error = None;

    for (version_filter, loader_filter) in attempts {
        let mut facets = vec![vec![format!("project_type:{project_type}")]];

        if let Some(version) = version_filter.filter(|value| !value.is_empty()) {
            facets.push(vec!["versions:".to_string() + version]);
        }

        if let Some(loader) = loader_filter.filter(|value| !value.is_empty() && value.to_lowercase() != "vanilla" && content_uses_loader(content_type)) {
            facets.push(vec!["categories:".to_string() + loader]);
        }

        let facets = serde_json::to_string(&facets)?;
        let response = client
            .get(format!("{MODRINTH_API_BASE}/search"))
            .query(&[
                ("query", query),
                ("limit", &limit.min(20).max(1).to_string()),
                ("index", "relevance"),
                ("facets", &facets),
            ])
            .send()
            .await
            .with_context(|| format!("Failed to search Modrinth for {query}"))?;

        if !response.status().is_success() {
            last_error = Some(decode_error_body(response, &format!("Modrinth search failed for {query}")).await);
            continue;
        }

        let parsed: SearchResponse = response
            .json()
            .await
            .with_context(|| format!("Failed to decode Modrinth search response for {query}"))?;

        if !parsed.hits.is_empty() || (version_filter.is_none() && loader_filter.is_none()) {
            return Ok(parsed.hits);
        }
    }

    if let Some(error) = last_error {
        anyhow::bail!(error);
    }

    Ok(Vec::new())
}
