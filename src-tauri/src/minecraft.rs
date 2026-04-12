use crate::{auth::Account, java, modrinth, pvp::{PvpMode, PvpProfile}};
use anyhow::{anyhow, bail, Context, Result};
use reqwest::{Client, StatusCode};
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::Write,
    path::{Path, PathBuf},
};
use tauri::AppHandle;
use tokio::process::Command;
use tokio::task::JoinSet;
use zip::ZipArchive;

const VERSION_MANIFEST_URL: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
const FABRIC_LOADER_VERSIONS_URL: &str = "https://meta.fabricmc.net/v2/versions/loader/{game_version}";
const FABRIC_PROFILE_JSON_URL: &str = "https://meta.fabricmc.net/v2/versions/loader/{game_version}/{loader_version}/profile/json";
const DEFAULT_LIBRARIES_URL: &str = "https://libraries.minecraft.net/";
const MAVEN_CENTRAL_URL: &str = "https://repo1.maven.org/maven2";
const RESOURCES_URL: &str = "https://resources.download.minecraft.net";
const ASSET_DOWNLOAD_CONCURRENCY: usize = 16;
const JNA_TMP_ROOT: &str = "/tmp/vantage-jna";
const JAVA_TMP_ROOT: &str = "/tmp/vantage-java";
const MACOS_JNA_OVERRIDE_VERSION: &str = "5.17.0";
const FABRIC_BRIDGE_CANDIDATES: &[&str] = &["1.21.11", "1.21.1", "1.20.4", "1.20.1"];

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct VersionManifest {
    versions: Vec<VersionSummary>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct VersionSummary {
    id: String,
    url: String,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct VersionMetadata {
    id: String,
    #[serde(default)]
    inherits_from: Option<String>,
    #[serde(default)]
    main_class: Option<String>,
    #[serde(default)]
    assets: Option<String>,
    #[serde(default)]
    asset_index: Option<AssetIndexRef>,
    #[serde(default)]
    downloads: Option<VersionDownloads>,
    #[serde(default)]
    libraries: Vec<Library>,
    #[serde(default)]
    arguments: Option<LaunchArguments>,
    #[serde(default)]
    minecraft_arguments: Option<String>,
    #[serde(default)]
    java_version: Option<JavaVersion>,
    #[serde(rename = "type", default)]
    version_type: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct AssetIndexRef {
    id: String,
    url: String,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct VersionDownloads {
    #[serde(default)]
    client: Option<DownloadArtifact>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct DownloadArtifact {
    url: String,
    #[serde(default)]
    path: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct JavaVersion {
    #[serde(default)]
    major_version: u32,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct LaunchArguments {
    #[serde(default)]
    game: Vec<LaunchArgument>,
    #[serde(default)]
    jvm: Vec<LaunchArgument>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
enum LaunchArgument {
    String(String),
    Conditional(ConditionalArgument),
}

#[derive(Debug, Clone, Deserialize)]
struct ConditionalArgument {
    #[serde(default)]
    rules: Vec<Rule>,
    value: ArgumentValue,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
enum ArgumentValue {
    String(String),
    List(Vec<String>),
}

#[derive(Debug, Clone, Deserialize, Default)]
struct Rule {
    action: String,
    #[serde(default)]
    os: Option<RuleOs>,
    #[serde(default)]
    features: Option<HashMap<String, Value>>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct RuleOs {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    arch: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct Library {
    name: String,
    #[serde(default)]
    downloads: Option<LibraryDownloads>,
    #[serde(default)]
    rules: Option<Vec<Rule>>,
    #[serde(default)]
    natives: Option<HashMap<String, String>>,
    #[serde(default)]
    extract: Option<LibraryExtract>,
    #[serde(default)]
    url: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct LibraryDownloads {
    #[serde(default)]
    artifact: Option<LibraryArtifact>,
    #[serde(default)]
    classifiers: Option<HashMap<String, LibraryArtifact>>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct LibraryArtifact {
    #[serde(default)]
    path: Option<String>,
    url: String,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct LibraryExtract {
    #[serde(default)]
    exclude: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct AssetIndex {
    #[serde(default)]
    objects: HashMap<String, AssetObject>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct AssetObject {
    hash: String,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct FabricLoaderEntry {
    loader: FabricLoaderVersion,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct FabricLoaderVersion {
    version: String,
    stable: bool,
}

#[derive(Debug, Clone)]
struct LaunchBundle {
    metadata: VersionMetadata,
    client_jar: PathBuf,
}

fn http_client() -> Result<Client> {
    Client::builder()
        .user_agent(format!("VantageClient/{}", env!("CARGO_PKG_VERSION")))
        .build()
        .context("Failed to build HTTP client")
}

async fn fetch_json<T: for<'de> Deserialize<'de>>(client: &Client, url: &str) -> Result<T> {
    client
        .get(url)
        .send()
        .await
        .with_context(|| format!("Failed to request {url}"))?
        .error_for_status()
        .with_context(|| format!("Server returned an error for {url}"))?
        .json()
        .await
        .with_context(|| format!("Failed to decode JSON from {url}"))
}

async fn fetch_bytes(client: &Client, url: &str) -> Result<Vec<u8>> {
    Ok(client
        .get(url)
        .send()
        .await
        .with_context(|| format!("Failed to request {url}"))?
        .error_for_status()
        .with_context(|| format!("Server returned an error for {url}"))?
        .bytes()
        .await
        .with_context(|| format!("Failed to read bytes from {url}"))?
        .to_vec())
}

fn write_file(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut file = File::create(path)?;
    file.write_all(bytes)?;
    Ok(())
}

async fn ensure_downloaded(client: &Client, url: &str, path: &Path) -> Result<()> {
    if path.exists() {
        return Ok(());
    }

    let bytes = fetch_bytes(client, url).await?;
    write_file(path, &bytes)?;
    Ok(())
}

async fn ensure_base_version_installed(client: &Client, data_dir: &Path, version: &str) -> Result<LaunchBundle> {
    let version_dir = data_dir.join("versions").join(version);
    let version_json_path = version_dir.join(format!("{version}.json"));
    let version_jar_path = version_dir.join(format!("{version}.jar"));

    std::fs::create_dir_all(&version_dir)?;

    if !version_json_path.exists() || !version_jar_path.exists() {
        let manifest: VersionManifest = fetch_json(client, VERSION_MANIFEST_URL).await?;
        let summary = manifest
            .versions
            .into_iter()
            .find(|candidate| candidate.id == version)
            .ok_or_else(|| anyhow!("Minecraft version {version} is not present in Mojang's official manifest."))?;

        let version_json_bytes = fetch_bytes(client, &summary.url).await?;
        write_file(&version_json_path, &version_json_bytes)?;

        let metadata: VersionMetadata = serde_json::from_slice(&version_json_bytes)?;
        let client_download = metadata
            .downloads
            .as_ref()
            .and_then(|downloads| downloads.client.as_ref())
            .ok_or_else(|| anyhow!("Minecraft version {version} does not expose a client download."))?;
        ensure_downloaded(client, &client_download.url, &version_jar_path).await?;
    }

    let metadata: VersionMetadata = serde_json::from_slice(&std::fs::read(&version_json_path)?)?;
    Ok(LaunchBundle {
        metadata,
        client_jar: version_jar_path,
    })
}

async fn maybe_fetch_fabric_profile(
    client: &Client,
    data_dir: &Path,
    game_version: &str,
) -> Result<Option<VersionMetadata>> {
    let cache_dir = data_dir.join("fabric-cache");
    let cache_path = cache_dir.join(format!("{game_version}.json"));

    if let Ok(bytes) = std::fs::read(&cache_path) {
        if let Ok(profile) = serde_json::from_slice::<VersionMetadata>(&bytes) {
            return Ok(Some(profile));
        }
    }

    let url = FABRIC_LOADER_VERSIONS_URL.replace("{game_version}", game_version);
    let response = client
        .get(&url)
        .send()
        .await
        .with_context(|| format!("Failed to request {url}"))?;

    if response.status() == StatusCode::NOT_FOUND {
        return Ok(None);
    }

    let entries: Vec<FabricLoaderEntry> = response
        .error_for_status()
        .with_context(|| format!("Server returned an error for {url}"))?
        .json()
        .await
        .with_context(|| format!("Failed to decode Fabric loader versions for {game_version}"))?;

    let loader = entries
        .iter()
        .find(|entry| entry.loader.stable)
        .or_else(|| entries.first())
        .map(|entry| entry.loader.version.clone());

    let Some(loader_version) = loader else {
        return Ok(None);
    };

    let profile_url = FABRIC_PROFILE_JSON_URL
        .replace("{game_version}", game_version)
        .replace("{loader_version}", &loader_version);
    let profile_response = client
        .get(&profile_url)
        .send()
        .await
        .with_context(|| format!("Failed to request {profile_url}"))?;

    if profile_response.status() == StatusCode::NOT_FOUND {
        return Ok(None);
    }

    let profile_bytes = profile_response
        .error_for_status()
        .with_context(|| format!("Server returned an error for {profile_url}"))?
        .bytes()
        .await
        .with_context(|| format!("Failed to download Fabric profile for {game_version}"))?
        .to_vec();
    let profile: VersionMetadata = serde_json::from_slice(&profile_bytes)?;
    std::fs::create_dir_all(&cache_dir)?;
    write_file(&cache_path, &profile_bytes)?;
    Ok(Some(profile))
}

async fn resolve_fabric_runtime_version(
    client: &Client,
    data_dir: &Path,
    requested_version: &str,
) -> Result<(String, VersionMetadata)> {
    let needs_bridge = fabric_version_needs_bridge(requested_version);

    if !needs_bridge {
        if let Some(profile) = maybe_fetch_fabric_profile(client, data_dir, requested_version).await? {
            return Ok((requested_version.to_string(), profile));
        }
    } else {
        println!(
            "Vantage detected that Minecraft {} predates official Fabric support and will use a supported bridge runtime instead.",
            requested_version
        );
    }

    for candidate in FABRIC_BRIDGE_CANDIDATES {
        if *candidate == requested_version {
            continue;
        }

        if let Some(profile) = maybe_fetch_fabric_profile(client, data_dir, candidate).await? {
            return Ok((candidate.to_string(), profile));
        }
    }

    bail!(
        "Fabric is not available for Minecraft {} and Vantage could not find a supported bridge client version.",
        requested_version
    );
}

fn merge_metadata(parent: VersionMetadata, child: VersionMetadata) -> VersionMetadata {
    let mut libraries = Vec::new();
    let mut seen = HashSet::new();

    for library in parent
        .libraries
        .iter()
        .chain(child.libraries.iter())
        .rev()
    {
        if seen.insert(library.name.clone()) {
            libraries.push(library.clone());
        }
    }
    libraries.reverse();

    let arguments = match (parent.arguments, child.arguments) {
        (Some(parent_args), Some(child_args)) => Some(LaunchArguments {
            game: parent_args
                .game
                .into_iter()
                .chain(child_args.game.into_iter())
                .collect(),
            jvm: parent_args
                .jvm
                .into_iter()
                .chain(child_args.jvm.into_iter())
                .collect(),
        }),
        (Some(parent_args), None) => Some(parent_args),
        (None, Some(child_args)) => Some(child_args),
        (None, None) => None,
    };

    VersionMetadata {
        id: if child.id.is_empty() { parent.id } else { child.id },
        inherits_from: None,
        main_class: child.main_class.or(parent.main_class),
        assets: child.assets.or(parent.assets),
        asset_index: child.asset_index.or(parent.asset_index),
        downloads: child.downloads.or(parent.downloads),
        libraries,
        arguments,
        minecraft_arguments: child.minecraft_arguments.or(parent.minecraft_arguments),
        java_version: child.java_version.or(parent.java_version),
        version_type: child.version_type.or(parent.version_type),
    }
}

fn current_os_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "osx"
    } else {
        "linux"
    }
}

fn current_os_tags() -> &'static [&'static str] {
    if cfg!(target_os = "windows") {
        &["windows"]
    } else if cfg!(target_os = "macos") {
        &["osx", "macos"]
    } else {
        &["linux"]
    }
}

fn current_arch_bits() -> &'static str {
    if cfg!(target_pointer_width = "64") { "64" } else { "32" }
}

fn current_arch_name() -> &'static str {
    if cfg!(target_arch = "aarch64") {
        "arm64"
    } else if cfg!(target_arch = "x86_64") {
        "x86_64"
    } else {
        std::env::consts::ARCH
    }
}

fn rule_matches(rule: &Rule) -> bool {
    if let Some(os) = &rule.os {
        if let Some(name) = &os.name {
            let matches = current_os_tags().iter().any(|tag| tag == name);
            if !matches {
                return false;
            }
        }

        if let Some(arch) = &os.arch {
            if arch != current_arch_name() && arch != current_arch_bits() {
                return false;
            }
        }
    }

    if let Some(features) = &rule.features {
        if !features.is_empty() {
            return false;
        }
    }

    true
}

fn rules_allow(rules: &Option<Vec<Rule>>) -> bool {
    let Some(rules) = rules else {
        return true;
    };

    let mut allowed = false;
    for rule in rules {
        if rule_matches(rule) {
            allowed = rule.action == "allow";
        }
    }

    allowed
}

fn replace_tokens(input: &str, replacements: &HashMap<&str, String>) -> String {
    let mut output = input.to_string();
    for (key, value) in replacements {
        output = output.replace(&format!("${{{key}}}"), value);
    }
    output
}

fn resolve_argument_values(args: &[LaunchArgument], replacements: &HashMap<&str, String>) -> Vec<String> {
    let mut resolved = Vec::new();

    for arg in args {
        match arg {
            LaunchArgument::String(value) => resolved.push(replace_tokens(value, replacements)),
            LaunchArgument::Conditional(conditional) => {
                let allow = if conditional.rules.is_empty() {
                    true
                } else {
                    let mut current = false;
                    for rule in &conditional.rules {
                        if rule_matches(rule) {
                            current = rule.action == "allow";
                        }
                    }
                    current
                };

                if !allow {
                    continue;
                }

                match &conditional.value {
                    ArgumentValue::String(value) => resolved.push(replace_tokens(value, replacements)),
                    ArgumentValue::List(values) => {
                        for value in values {
                            resolved.push(replace_tokens(value, replacements));
                        }
                    }
                }
            }
        }
    }

    resolved
}

fn split_legacy_arguments(arguments: &str) -> Vec<String> {
    arguments.split_whitespace().map(|value| value.to_string()).collect()
}

fn maven_artifact_path(name: &str, classifier: Option<&str>) -> Result<String> {
    let mut parts = name.split(':');
    let group = parts.next().ok_or_else(|| anyhow!("Invalid maven coordinate: {name}"))?;
    let artifact = parts.next().ok_or_else(|| anyhow!("Invalid maven coordinate: {name}"))?;
    let version = parts.next().ok_or_else(|| anyhow!("Invalid maven coordinate: {name}"))?;
    let extension = "jar";
    let file_name = match classifier {
        Some(classifier) => format!("{artifact}-{version}-{classifier}.{extension}"),
        None => format!("{artifact}-{version}.{extension}"),
    };

    Ok(format!(
        "{}/{}/{}/{}",
        group.replace('.', "/"),
        artifact,
        version,
        file_name
    ))
}

fn choose_native_classifier(library: &Library) -> Option<String> {
    if let Some(natives) = &library.natives {
        if let Some(value) = natives.get(current_os_name()) {
            return Some(value.replace("${arch}", current_arch_bits()));
        }
    }

    let classifiers = library.downloads.as_ref()?.classifiers.as_ref()?;
    let mut candidates: Vec<String> = classifiers.keys().cloned().collect();
    candidates.sort();

    if cfg!(target_arch = "aarch64") {
        if let Some(value) = candidates.iter().find(|key| {
            current_os_tags().iter().any(|tag| key.contains(tag)) && key.contains("arm64")
        }) {
            return Some(value.clone());
        }
    }

    candidates
        .into_iter()
        .find(|key| current_os_tags().iter().any(|tag| key.contains(tag)))
}

fn macos_library_override(library: &Library) -> Option<(String, LibraryArtifact)> {
    if !cfg!(target_os = "macos") {
        return None;
    }

    let (artifact_id, version) = if library.name.starts_with("net.java.dev.jna:jna:") {
        ("jna", MACOS_JNA_OVERRIDE_VERSION)
    } else if library.name.starts_with("net.java.dev.jna:jna-platform:") {
        ("jna-platform", MACOS_JNA_OVERRIDE_VERSION)
    } else {
        return None;
    };

    let coordinate = format!("net.java.dev.jna:{artifact_id}:{version}");
    let relative_path = format!("net/java/dev/jna/{artifact_id}/{version}/{artifact_id}-{version}.jar");
    let url = format!("{MAVEN_CENTRAL_URL}/{relative_path}");

    Some((
        coordinate,
        LibraryArtifact {
            path: Some(relative_path),
            url,
        },
    ))
}

async fn ensure_library_artifact(
    client: &Client,
    libraries_dir: &Path,
    artifact: &LibraryArtifact,
    fallback_name: Option<&str>,
    classifier: Option<&str>,
    fallback_url: Option<&str>,
) -> Result<PathBuf> {
    let relative_path = match (&artifact.path, fallback_name) {
        (Some(path), _) => path.clone(),
        (None, Some(name)) => maven_artifact_path(name, classifier)?,
        (None, None) => bail!("Library artifact is missing a path."),
    };

    let url = if artifact.url.is_empty() {
        let base = fallback_url.unwrap_or(DEFAULT_LIBRARIES_URL).trim_end_matches('/');
        format!("{base}/{relative_path}")
    } else {
        artifact.url.clone()
    };

    let target_path = libraries_dir.join(&relative_path);
    ensure_downloaded(client, &url, &target_path).await?;
    Ok(target_path)
}

fn should_extract(entry_name: &str, exclude: &[String]) -> bool {
    if entry_name.ends_with('/') {
        return false;
    }

    if entry_name.starts_with("META-INF/") {
        return false;
    }

    !exclude.iter().any(|pattern| entry_name.starts_with(pattern))
}

fn extract_native_jar(jar_path: &Path, natives_dir: &Path, exclude: &[String]) -> Result<()> {
    let file = File::open(jar_path)?;
    let mut archive = ZipArchive::new(file)?;

    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        let name = entry.name().to_string();
        if !should_extract(&name, exclude) {
            continue;
        }

        let output_path = natives_dir.join(&name);
        if let Some(parent) = output_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let mut output_file = File::create(output_path)?;
        std::io::copy(&mut entry, &mut output_file)?;
    }

    Ok(())
}

fn native_cache_key(native_archives: &[(PathBuf, Vec<String>)]) -> Result<String> {
    let mut hasher = Sha256::new();

    for (jar_path, exclude) in native_archives {
        let metadata = std::fs::metadata(jar_path)
            .with_context(|| format!("Failed to read metadata for {}", jar_path.display()))?;
        hasher.update(jar_path.to_string_lossy().as_bytes());
        hasher.update(metadata.len().to_le_bytes());

        for pattern in exclude {
            hasher.update(pattern.as_bytes());
        }
    }

    Ok(hex::encode(hasher.finalize()))
}

async fn ensure_libraries_and_natives(
    client: &Client,
    data_dir: &Path,
    game_dir: &Path,
    metadata: &VersionMetadata,
) -> Result<Vec<PathBuf>> {
    let libraries_dir = data_dir.join("libraries");
    let natives_dir = game_dir.join("natives");

    let mut classpath_entries = Vec::new();
    let mut seen = HashSet::new();
    let mut native_archives: Vec<(PathBuf, Vec<String>)> = Vec::new();

    for library in &metadata.libraries {
        if !rules_allow(&library.rules) {
            continue;
        }

        if let Some((override_name, override_artifact)) = macos_library_override(library) {
            let path = ensure_library_artifact(
                client,
                &libraries_dir,
                &override_artifact,
                Some(&override_name),
                None,
                Some(MAVEN_CENTRAL_URL),
            )
            .await?;

            if seen.insert(path.clone()) {
                classpath_entries.push(path);
            }

            continue;
        }

        if let Some(downloads) = &library.downloads {
            if let Some(artifact) = &downloads.artifact {
                let path = ensure_library_artifact(
                    client,
                    &libraries_dir,
                    artifact,
                    Some(&library.name),
                    None,
                    library.url.as_deref(),
                )
                .await?;

                if seen.insert(path.clone()) {
                    classpath_entries.push(path);
                }
            }

            if let Some(classifiers) = &downloads.classifiers {
                if let Some(classifier) = choose_native_classifier(library) {
                    if let Some(artifact) = classifiers.get(&classifier) {
                        let native_path = ensure_library_artifact(
                            client,
                            &libraries_dir,
                            artifact,
                            Some(&library.name),
                            Some(&classifier),
                            library.url.as_deref(),
                        )
                        .await?;

                        let exclude = library
                            .extract
                            .as_ref()
                            .and_then(|extract| extract.exclude.clone())
                            .unwrap_or_default();
                        native_archives.push((native_path, exclude));
                    }
                }
            }

            continue;
        }

        let relative_path = maven_artifact_path(&library.name, None)?;
        let url = format!(
            "{}/{}",
            library.url.as_deref().unwrap_or(DEFAULT_LIBRARIES_URL).trim_end_matches('/'),
            relative_path
        );
        let path = libraries_dir.join(relative_path);
        ensure_downloaded(client, &url, &path).await?;
        if seen.insert(path.clone()) {
            classpath_entries.push(path);
        }
    }

    if !native_archives.is_empty() {
        let marker_path = natives_dir.join(".vantage-cache");
        let cache_key = native_cache_key(&native_archives)?;
        let cached_key = std::fs::read_to_string(&marker_path).ok();
        let cache_hit = natives_dir.exists() && cached_key.as_deref() == Some(cache_key.as_str());

        if !cache_hit {
            if natives_dir.exists() {
                std::fs::remove_dir_all(&natives_dir)?;
            }
            std::fs::create_dir_all(&natives_dir)?;

            for (native_path, exclude) in &native_archives {
                extract_native_jar(native_path, &natives_dir, exclude)?;
            }

            std::fs::write(marker_path, cache_key)?;
        }
    }

    Ok(classpath_entries)
}

async fn ensure_assets(client: &Client, data_dir: &Path, metadata: &VersionMetadata) -> Result<()> {
    let asset_index = metadata
        .asset_index
        .as_ref()
        .ok_or_else(|| anyhow!("Minecraft version {} does not define an asset index.", metadata.id))?;

    let indexes_dir = data_dir.join("assets").join("indexes");
    let objects_dir = data_dir.join("assets").join("objects");
    let asset_index_path = indexes_dir.join(format!("{}.json", asset_index.id));
    ensure_downloaded(client, &asset_index.url, &asset_index_path).await?;

    let asset_index: AssetIndex = serde_json::from_slice(&std::fs::read(&asset_index_path)?)?;
    let mut pending_downloads = Vec::new();

    for object in asset_index.objects.values() {
        let prefix = &object.hash[..2];
        let asset_path = objects_dir.join(prefix).join(&object.hash);
        if asset_path.exists() {
            continue;
        }

        let url = format!("{RESOURCES_URL}/{prefix}/{}", object.hash);
        pending_downloads.push((url, asset_path));
    }

    if pending_downloads.is_empty() {
        return Ok(());
    }

    let mut join_set = JoinSet::new();
    let mut pending = pending_downloads.into_iter();

    for _ in 0..ASSET_DOWNLOAD_CONCURRENCY {
        let Some((url, path)) = pending.next() else {
            break;
        };

        let client = client.clone();
        join_set.spawn(async move { ensure_downloaded(&client, &url, &path).await });
    }

    while let Some(result) = join_set.join_next().await {
        result.context("Asset download task failed to run.")??;

        if let Some((url, path)) = pending.next() {
            let client = client.clone();
            join_set.spawn(async move { ensure_downloaded(&client, &url, &path).await });
        }
    }

    Ok(())
}

fn build_replacements(
    data_dir: &Path,
    game_dir: &Path,
    client_jar: &Path,
    metadata: &VersionMetadata,
    classpath_entries: &[PathBuf],
    account: &Account,
) -> HashMap<&'static str, String> {
    let classpath_separator = if cfg!(target_os = "windows") { ";" } else { ":" };
    let mut classpath_parts: Vec<String> = classpath_entries
        .iter()
        .map(|path| path.to_string_lossy().to_string())
        .collect();
    classpath_parts.push(client_jar.to_string_lossy().to_string());

    let version_type = metadata
        .version_type
        .clone()
        .unwrap_or_else(|| "release".to_string());
    let assets_index_name = metadata
        .asset_index
        .as_ref()
        .map(|index| index.id.clone())
        .or_else(|| metadata.assets.clone())
        .unwrap_or_else(|| "legacy".into());
    let auth_session = format!("token:{}:{}", account.access_token.clone().unwrap_or_else(|| "0".into()), account.uuid);

    HashMap::from([
        ("auth_player_name", account.username.clone()),
        ("version_name", metadata.id.clone()),
        ("game_directory", game_dir.to_string_lossy().to_string()),
        ("assets_root", data_dir.join("assets").to_string_lossy().to_string()),
        ("assets_index_name", assets_index_name),
        ("auth_uuid", account.uuid.clone()),
        ("auth_access_token", account.access_token.clone().unwrap_or_else(|| "0".into())),
        ("auth_session", auth_session),
        ("user_type", "legacy".into()),
        ("version_type", version_type),
        ("user_properties", "{}".into()),
        ("launcher_name", "Vantage".into()),
        ("launcher_version", env!("CARGO_PKG_VERSION").into()),
        ("classpath_separator", classpath_separator.into()),
        ("classpath", classpath_parts.join(classpath_separator)),
        ("natives_directory", game_dir.join("natives").to_string_lossy().to_string()),
        ("library_directory", data_dir.join("libraries").to_string_lossy().to_string()),
        ("game_assets", data_dir.join("assets").to_string_lossy().to_string()),
        ("clientid", "".into()),
        ("xuid", "0".into()),
    ])
}

fn prepare_runtime_temp_dirs(version: &str) -> Result<(PathBuf, PathBuf)> {
    let jna_tmp_dir = PathBuf::from(JNA_TMP_ROOT).join(version);
    let java_tmp_dir = PathBuf::from(JAVA_TMP_ROOT).join(version);
    std::fs::create_dir_all(&jna_tmp_dir)?;
    std::fs::create_dir_all(&java_tmp_dir)?;
    Ok((jna_tmp_dir, java_tmp_dir))
}

fn quarantine_risky_macos_mods(game_dir: &Path) -> Result<Vec<String>> {
    if !cfg!(target_os = "macos") {
        return Ok(Vec::new());
    }

    let mods_dir = game_dir.join("mods");
    let disabled_dir = game_dir.join("mods-disabled");
    let risky_mod_stems = ["sodium", "iris"];
    let mut quarantined = Vec::new();

    if !mods_dir.exists() {
        return Ok(quarantined);
    }

    for entry in std::fs::read_dir(&mods_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("jar") {
            continue;
        }

        let Some(stem) = path.file_stem().and_then(|value| value.to_str()) else {
            continue;
        };

        if !risky_mod_stems.iter().any(|candidate| stem == *candidate) {
            continue;
        }

        std::fs::create_dir_all(&disabled_dir)?;
        let target_path = disabled_dir.join(
            path.file_name()
                .ok_or_else(|| anyhow!("Failed to determine mod file name for {}", path.display()))?,
        );

        if target_path.exists() {
            std::fs::remove_file(&target_path)?;
        }

        std::fs::rename(&path, &target_path)?;
        quarantined.push(stem.to_string());
    }

    Ok(quarantined)
}

fn build_command_arguments(
    metadata: &VersionMetadata,
    replacements: &HashMap<&str, String>,
    pvp_mode: PvpMode,
    pvp_profile: &PvpProfile,
    jna_tmp_dir: &Path,
    java_tmp_dir: &Path,
) -> Result<Vec<String>> {
    let mut args = vec![
        "-Xmx2G".into(),
        "-Xms512M".into(),
        "-XX:+UseG1GC".into(),
        "-XX:+ParallelRefProcEnabled".into(),
        "-XX:MaxGCPauseMillis=200".into(),
        "-XX:+UnlockExperimentalVMOptions".into(),
        "-XX:+DisableExplicitGC".into(),
        "-XX:G1NewSizePercent=30".into(),
        "-XX:G1MaxNewSizePercent=40".into(),
        "-XX:G1HeapRegionSize=8M".into(),
        "-XX:G1ReservePercent=20".into(),
        "-XX:G1HeapWastePercent=5".into(),
        "-XX:G1MixedGCCountTarget=4".into(),
        "-XX:InitiatingHeapOccupancyPercent=15".into(),
        "-XX:G1MixedGCLiveThresholdPercent=90".into(),
        "-XX:G1RSetUpdatingPauseTimePercent=5".into(),
        "-XX:SurvivorRatio=32".into(),
        "-XX:+PerfDisableSharedMem".into(),
        "-XX:MaxTenuringThreshold=1".into(),
        format!("-Dvantage.client.version={}", env!("CARGO_PKG_VERSION")),
        format!(
            "-Dvantage.client.pvp={}",
            match pvp_mode {
                PvpMode::Legacy => "legacy",
                PvpMode::Modern => "modern",
            }
        ),
    ];

    args.extend(pvp_profile.active_jvm_args());

    if let Some(launch_args) = &metadata.arguments {
        args.extend(resolve_argument_values(&launch_args.jvm, replacements));
    } else {
        args.push(format!(
            "-Djava.library.path={}",
            replacements
                .get("natives_directory")
                .cloned()
                .unwrap_or_default()
        ));
        args.push("-cp".into());
        args.push(
            replacements
                .get("classpath")
                .cloned()
                .ok_or_else(|| anyhow!("Missing classpath replacement."))?,
        );
    }

    args.push(format!("-Djna.tmpdir={}", jna_tmp_dir.to_string_lossy()));
    args.push(format!("-Djava.io.tmpdir={}", java_tmp_dir.to_string_lossy()));
    args.push(format!(
        "-Dorg.lwjgl.system.SharedLibraryExtractPath={}",
        java_tmp_dir.to_string_lossy()
    ));
    args.push(format!(
        "-Dio.netty.native.workdir={}",
        java_tmp_dir.to_string_lossy()
    ));
    args.push(format!(
        "-Djna.boot.library.path={}",
        jna_tmp_dir.to_string_lossy()
    ));

    let main_class = metadata
        .main_class
        .clone()
        .ok_or_else(|| anyhow!("Minecraft metadata for {} is missing a main class.", metadata.id))?;
    args.push(main_class);

    if let Some(launch_args) = &metadata.arguments {
        args.extend(resolve_argument_values(&launch_args.game, replacements));
    } else if let Some(game_args) = &metadata.minecraft_arguments {
        for arg in split_legacy_arguments(game_args) {
            args.push(replace_tokens(&arg, replacements));
        }
    } else {
        bail!("Minecraft metadata for {} has no launch arguments.", metadata.id);
    }

    Ok(args)
}

fn required_java_major(metadata: &VersionMetadata, version: &str) -> u32 {
    if let Some(required) = metadata
        .java_version
        .as_ref()
        .map(|java_version| java_version.major_version)
        .filter(|major| *major > 0)
    {
        return required;
    }

    let mut parts = version.split('.');
    let Some(major) = parts.next() else {
        return 17;
    };
    let Some(minor) = parts.next() else {
        return 17;
    };

    if major == "1" {
        if let Ok(minor) = minor.parse::<u32>() {
            return if minor >= 17 { 17 } else { 8 };
        }
    }

    17
}

fn fabric_version_needs_bridge(game_version: &str) -> bool {
    let mut parts = game_version.split('.');
    let Some(major) = parts.next() else {
        return false;
    };
    let Some(minor) = parts.next() else {
        return false;
    };

    if major != "1" {
        return false;
    }

    minor.parse::<u32>().map(|value| value < 14).unwrap_or(false)
}

pub async fn launch(
    _app: &AppHandle,
    java_path: Option<PathBuf>,
    data_dir: PathBuf,
    instance_id: String,
    version: String,
    modloader: String,
    managed_project_ids: Vec<String>,
    pvp_mode: PvpMode,
    pvp_profile: PvpProfile,
    account: Account,
) -> Result<PathBuf> {
    let game_dir = data_dir.join("instances").join(&instance_id);
    std::fs::create_dir_all(&game_dir)?;
    let mods_dir = game_dir.join("mods");
    std::fs::create_dir_all(&mods_dir)?;
    let mut selected_java_path = java_path;
    let requested_version = version.clone();
    let mut runtime_version = version.clone();

    let client = http_client()?;
    let quarantined_mods = quarantine_risky_macos_mods(&game_dir)?;
    if !quarantined_mods.is_empty() {
        println!(
            "Vantage disabled macOS-incompatible render mods before launch: {}",
            quarantined_mods.join(", ")
        );
    }
    let has_mods = std::fs::read_dir(&mods_dir)?
        .flatten()
        .any(|entry| entry.path().extension().and_then(|ext| ext.to_str()) == Some("jar"));

    let normalized_loader = modloader.trim().to_lowercase();
    let mut launch_bundle;

    match normalized_loader.as_str() {
        "forge" | "neoforge" | "quilt" => {
            bail!(
                "Vantage can manage {} instances already, but direct {} launching is still under construction. Use this loader for pack setup or switch the instance to Fabric or Vanilla for launch right now.",
                normalized_loader,
                normalized_loader
            );
        }
        "fabric" => {
            let (resolved_version, fabric_profile) =
                resolve_fabric_runtime_version(&client, &data_dir, &requested_version).await?;
            if resolved_version != requested_version {
                println!(
                    "Vantage is bridging requested Minecraft {} through supported Fabric runtime {} so ViaFabricPlus can handle older server protocols.",
                    requested_version,
                    resolved_version
                );
            }
            runtime_version = resolved_version;
            if !managed_project_ids.is_empty() {
                let sync_result = modrinth::install_projects(
                    &data_dir,
                    &instance_id,
                    &runtime_version,
                    &normalized_loader,
                    &managed_project_ids,
                )
                .await?;
                if !sync_result.installed.is_empty() {
                    println!(
                        "Vantage synced {} managed mods into instance {} for Fabric runtime {}.",
                        sync_result.installed.len(),
                        instance_id,
                        runtime_version
                    );
                }
            }
            let _ = modrinth::heal_instance_dependencies(
                &data_dir,
                &instance_id,
                &runtime_version,
                &normalized_loader,
            )
            .await;
            launch_bundle = ensure_base_version_installed(&client, &data_dir, &runtime_version).await?;
            launch_bundle.metadata = merge_metadata(launch_bundle.metadata, fabric_profile);
        }
        "vanilla" => {
            launch_bundle = ensure_base_version_installed(&client, &data_dir, &runtime_version).await?;
            if has_mods {
                println!(
                    "Vantage is launching {} in vanilla mode. Mods stored in this instance are being left untouched but will not load until the instance uses Fabric again.",
                    instance_id
                );
            }
        }
        other => {
            bail!(
                "The selected loader '{}' is not recognized by this build of Vantage yet. Choose Fabric or Vanilla for launch, or use Quilt, Forge, or NeoForge for setup-only profiles.",
                other
            );
        }
    }

    let required_java = required_java_major(&launch_bundle.metadata, &runtime_version);
    let detected_java = if let Some(path) = selected_java_path.as_ref() {
        java::java_major_version(path).await.unwrap_or(0)
    } else {
        0
    };
    if detected_java < required_java {
        if let Some(managed_java) = java::find_managed_java_with_minimum(&data_dir, Some(required_java)) {
            selected_java_path = Some(managed_java);
        } else if let Some(better_java) = java::detect_java_with_minimum(required_java).await {
            selected_java_path = Some(better_java);
        } else if required_java >= 17 {
            selected_java_path = Some(
                java::ensure_managed_java(&data_dir, required_java)
                    .await
                    .context("Vantage could not install its managed Java runtime automatically.")?,
            );
        } else {
            bail!(
                "Minecraft {} requires Java {} or later, but Vantage found Java {}. Install Eclipse Temurin {}+ and refresh the runtime in Settings.",
                runtime_version,
                required_java,
                if detected_java == 0 { "unknown".to_string() } else { detected_java.to_string() },
                required_java
            );
        }
    }
    let selected_java_path = selected_java_path
        .ok_or_else(|| anyhow!("Java runtime was not found and Vantage could not resolve a usable one."))?;

    ensure_assets(&client, &data_dir, &launch_bundle.metadata).await?;
    let classpath_entries =
        ensure_libraries_and_natives(&client, &data_dir, &game_dir, &launch_bundle.metadata).await?;

    let replacements = build_replacements(
        &data_dir,
        &game_dir,
        &launch_bundle.client_jar,
        &launch_bundle.metadata,
        &classpath_entries,
        &account,
    );
    let (jna_tmp_dir, java_tmp_dir) = prepare_runtime_temp_dirs(&runtime_version)?;
    let command_args = build_command_arguments(
        &launch_bundle.metadata,
        &replacements,
        pvp_mode,
        &pvp_profile,
        &jna_tmp_dir,
        &java_tmp_dir,
    )?;

    let mut child = Command::new(&selected_java_path)
        .args(&command_args)
        .current_dir(&game_dir)
        .spawn()
        .with_context(|| format!("Failed to start Java for Minecraft {}.", runtime_version))?;

    tokio::spawn(async move {
        let _ = child.wait().await;
    });

    Ok(selected_java_path)
}
