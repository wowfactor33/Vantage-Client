// java.rs — Vantage Client Java Detection / Managed Runtime

use anyhow::{anyhow, bail, Context, Result};
use flate2::read::GzDecoder;
use reqwest::Client;
use std::{
    collections::HashSet,
    fs::File,
    path::{Path, PathBuf},
};
use tar::Archive;
use tokio::process::Command;
use zip::ZipArchive;

const MANAGED_JAVA_FEATURE_VERSION: u32 = 21;

pub async fn detect_java() -> Option<PathBuf> {
    detect_best_java(None).await.map(|candidate| candidate.path)
}

pub async fn detect_java_with_minimum(min_major: u32) -> Option<PathBuf> {
    detect_best_java(Some(min_major))
        .await
        .map(|candidate| candidate.path)
}

pub async fn java_major_version(path: &Path) -> Option<u32> {
    let output = Command::new(path).arg("-version").output().await.ok()?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);

    parse_java_major(&stderr).or_else(|| parse_java_major(&stdout))
}

pub fn find_managed_java(data_dir: &Path) -> Option<PathBuf> {
    find_managed_java_with_minimum(data_dir, None)
}

pub fn find_managed_java_with_minimum(data_dir: &Path, min_major: Option<u32>) -> Option<PathBuf> {
    let runtime_root = managed_runtime_root(data_dir);
    let java_path = find_java_binary(&runtime_root)?;
    let major = java_major_version_blocking(&java_path)?;

    if min_major.is_some_and(|minimum| major < minimum) {
        return None;
    }

    Some(java_path)
}

pub async fn ensure_managed_java(data_dir: &Path, min_major: u32) -> Result<PathBuf> {
    if min_major > MANAGED_JAVA_FEATURE_VERSION {
        bail!(
            "Vantage's managed runtime currently installs Java {}, but Java {} is required.",
            MANAGED_JAVA_FEATURE_VERSION,
            min_major
        );
    }

    if let Some(existing) = find_managed_java_with_minimum(data_dir, Some(min_major)) {
        return Ok(existing);
    }

    let downloads_dir = data_dir.join("downloads");
    let archive_path = downloads_dir.join(managed_archive_name());
    let runtime_root = managed_runtime_root(data_dir);

    std::fs::create_dir_all(&downloads_dir)?;
    std::fs::create_dir_all(data_dir.join("java-runtimes"))?;

    let bytes = Client::builder()
        .user_agent(format!("VantageClient/{}", env!("CARGO_PKG_VERSION")))
        .build()
        .context("Failed to build Java download client")?
        .get(managed_java_download_url())
        .send()
        .await
        .context("Failed to request Vantage managed Java runtime")?
        .error_for_status()
        .context("Java runtime download failed")?
        .bytes()
        .await
        .context("Failed to read Java runtime bytes")?;

    std::fs::write(&archive_path, bytes.as_ref())
        .with_context(|| format!("Failed to write {}", archive_path.display()))?;

    if runtime_root.exists() {
        std::fs::remove_dir_all(&runtime_root)
            .with_context(|| format!("Failed to clean {}", runtime_root.display()))?;
    }
    std::fs::create_dir_all(&runtime_root)
        .with_context(|| format!("Failed to create {}", runtime_root.display()))?;

    extract_archive(&archive_path, &runtime_root)?;

    let java_path = find_java_binary(&runtime_root)
        .ok_or_else(|| anyhow!("Managed Java install completed, but no java binary was found."))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        let mut permissions = std::fs::metadata(&java_path)?.permissions();
        permissions.set_mode(0o755);
        std::fs::set_permissions(&java_path, permissions)?;
    }

    Ok(java_path)
}

struct JavaCandidate {
    path: PathBuf,
    major: u32,
}

async fn detect_best_java(min_major: Option<u32>) -> Option<JavaCandidate> {
    let mut seen = HashSet::new();
    let mut candidates = Vec::new();

    if let Ok(java_home) = std::env::var("JAVA_HOME") {
        candidates.push(PathBuf::from(java_home).join("bin").join(java_bin()));
    }

    candidates.push(PathBuf::from(java_bin()));
    candidates.extend(platform_java_candidates());

    let mut best: Option<JavaCandidate> = None;

    for candidate in candidates {
        let key = candidate.to_string_lossy().to_string();
        if !seen.insert(key) {
            continue;
        }

        if !is_valid_java(&candidate).await {
            continue;
        }

        let Some(major) = java_major_version(&candidate).await else {
            continue;
        };

        if min_major.is_some_and(|minimum| major < minimum) {
            continue;
        }

        let should_replace = best
            .as_ref()
            .map(|current| major > current.major)
            .unwrap_or(true);

        if should_replace {
            best = Some(JavaCandidate {
                path: candidate,
                major,
            });
        }
    }

    best
}

async fn is_valid_java(path: &PathBuf) -> bool {
    Command::new(path)
        .arg("-version")
        .output()
        .await
        .map(|output| output.status.success() || !output.stderr.is_empty())
        .unwrap_or(false)
}

fn java_major_version_blocking(path: &Path) -> Option<u32> {
    let output = std::process::Command::new(path).arg("-version").output().ok()?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);

    parse_java_major(&stderr).or_else(|| parse_java_major(&stdout))
}

fn parse_java_major(output: &str) -> Option<u32> {
    for line in output.lines() {
        if let Some(start) = line.find('"') {
            if let Some(rest) = line.get(start + 1..) {
                if let Some(end) = rest.find('"') {
                    if let Some(major) = parse_java_version_string(&rest[..end]) {
                        return Some(major);
                    }
                }
            }
        }
    }

    output
        .split_whitespace()
        .find_map(parse_java_version_string)
}

fn parse_java_version_string(version: &str) -> Option<u32> {
    if let Some(rest) = version.strip_prefix("1.") {
        return rest.split('.').next()?.parse().ok();
    }

    let digits: String = version.chars().take_while(|char| char.is_ascii_digit()).collect();
    if digits.is_empty() {
        return None;
    }

    digits.parse().ok()
}

fn java_bin() -> &'static str {
    if cfg!(windows) { "java.exe" } else { "java" }
}

fn platform_java_candidates() -> Vec<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        vec![
            PathBuf::from(r"C:\Program Files\Java\jdk-21\bin\java.exe"),
            PathBuf::from(r"C:\Program Files\Java\jre-21\bin\java.exe"),
            PathBuf::from(r"C:\Program Files\Java\jre1.8.0_381\bin\java.exe"),
            PathBuf::from(r"C:\Program Files\Eclipse Adoptium\jdk-21\bin\java.exe"),
            PathBuf::from(r"C:\Program Files\Eclipse Adoptium\jdk-17\bin\java.exe"),
        ]
    }
    #[cfg(target_os = "macos")]
    {
        vec![
            PathBuf::from("/Library/Java/JavaVirtualMachines/temurin-21.jdk/Contents/Home/bin/java"),
            PathBuf::from("/Library/Java/JavaVirtualMachines/temurin-17.jdk/Contents/Home/bin/java"),
            PathBuf::from("/Library/Java/JavaVirtualMachines/openjdk-21.jdk/Contents/Home/bin/java"),
            PathBuf::from("/Library/Java/JavaVirtualMachines/openjdk-17.jdk/Contents/Home/bin/java"),
            PathBuf::from("/usr/local/opt/openjdk@21/bin/java"),
            PathBuf::from("/usr/local/opt/openjdk@17/bin/java"),
            PathBuf::from("/opt/homebrew/opt/openjdk@21/bin/java"),
            PathBuf::from("/opt/homebrew/opt/openjdk@17/bin/java"),
        ]
    }
    #[cfg(target_os = "linux")]
    {
        vec![
            PathBuf::from("/usr/lib/jvm/java-21-openjdk-amd64/bin/java"),
            PathBuf::from("/usr/lib/jvm/java-17-openjdk-amd64/bin/java"),
            PathBuf::from("/usr/lib/jvm/temurin-21/bin/java"),
            PathBuf::from("/usr/lib/jvm/temurin-17/bin/java"),
        ]
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        vec![]
    }
}

fn managed_runtime_root(data_dir: &Path) -> PathBuf {
    data_dir
        .join("java-runtimes")
        .join(format!("temurin-{MANAGED_JAVA_FEATURE_VERSION}"))
}

fn managed_archive_name() -> &'static str {
    if cfg!(windows) {
        "temurin-21.zip"
    } else {
        "temurin-21.tar.gz"
    }
}

fn managed_java_download_url() -> String {
    format!(
        "https://api.adoptium.net/v3/binary/latest/{}/ga/{}/{}/jdk/hotspot/normal/eclipse",
        MANAGED_JAVA_FEATURE_VERSION,
        adoptium_os(),
        adoptium_arch()
    )
}

fn adoptium_os() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "mac"
    } else {
        "linux"
    }
}

fn adoptium_arch() -> &'static str {
    if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else {
        "x64"
    }
}

fn extract_archive(archive_path: &Path, destination: &Path) -> Result<()> {
    if cfg!(windows) {
        let file = File::open(archive_path)
            .with_context(|| format!("Failed to open {}", archive_path.display()))?;
        let mut archive = ZipArchive::new(file)
            .with_context(|| format!("Failed to read zip archive {}", archive_path.display()))?;

        for index in 0..archive.len() {
            let mut entry = archive.by_index(index)?;
            let Some(safe_path) = entry.enclosed_name().map(|path| path.to_path_buf()) else {
                continue;
            };

            let output_path = destination.join(safe_path);
            if entry.name().ends_with('/') {
                std::fs::create_dir_all(&output_path)?;
                continue;
            }

            if let Some(parent) = output_path.parent() {
                std::fs::create_dir_all(parent)?;
            }

            let mut output = File::create(&output_path)?;
            std::io::copy(&mut entry, &mut output)?;
        }
    } else {
        let file = File::open(archive_path)
            .with_context(|| format!("Failed to open {}", archive_path.display()))?;
        let decoder = GzDecoder::new(file);
        let mut archive = Archive::new(decoder);
        archive
            .unpack(destination)
            .with_context(|| format!("Failed to unpack {}", archive_path.display()))?;
    }

    Ok(())
}

fn find_java_binary(root: &Path) -> Option<PathBuf> {
    let mut stack = vec![root.to_path_buf()];

    while let Some(path) = stack.pop() {
        let entries = std::fs::read_dir(&path).ok()?;
        for entry in entries.flatten() {
            let candidate = entry.path();

            if candidate.is_dir() {
                stack.push(candidate);
                continue;
            }

            let is_java_binary = candidate
                .file_name()
                .and_then(|value| value.to_str())
                .map(|value| value == java_bin())
                .unwrap_or(false);
            let inside_bin = candidate
                .parent()
                .and_then(|parent| parent.file_name())
                .and_then(|value| value.to_str())
                .map(|value| value == "bin")
                .unwrap_or(false);

            if is_java_binary && inside_bin {
                return Some(candidate);
            }
        }
    }

    None
}
