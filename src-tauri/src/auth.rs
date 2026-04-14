use anyhow::{anyhow, bail, Context, Result};
use chrono::{DateTime, Duration, Utc};
use keyring::{Entry, Error as KeyringError};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    env,
    path::Path,
    path::PathBuf,
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::Duration as StdDuration,
};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use tokio::{
    sync::mpsc,
    time::sleep,
    time::timeout,
};
use url::Url;

const LOCAL_AUTH_SERVICE_URL: &str = "http://localhost:8787";
const BUNDLED_AUTH_SERVICE_URL: Option<&str> = option_env!("VANTAGE_AUTH_SERVICE_URL");
const DEFAULT_AUTH_SERVICE_COMPLETE_URL: &str = "https://auth.vantage.local/complete";
const BUNDLED_AUTH_SERVICE_COMPLETE_URL: Option<&str> = option_env!("VANTAGE_AUTH_SERVICE_COMPLETE_URL");
const MANUAL_VERIFICATION_WINDOW_DAYS: i64 = 90;
const AUTH_SUCCESS_EVENT: &str = "ms-auth-success";
const AUTH_ERROR_EVENT: &str = "ms-auth-error";
const AUTH_WINDOW_LABEL: &str = "microsoft-auth";
const AUTH_TIMEOUT_SECONDS: u64 = 300;
const AUTH_SERVICE_BOOT_ATTEMPTS: usize = 12;
const AUTH_SERVICE_BOOT_WAIT_MS: u64 = 500;
const KEYRING_SERVICE: &str = "net.vantageclient.launcher.auth";
const ACCESS_TOKEN_SECRET_KEY: &str = "minecraft-access-token";
const REFRESH_TOKEN_SECRET_KEY: &str = "microsoft-refresh-token";

static AUTH_SERVICE_START_ATTEMPTED: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub username: String,
    pub uuid: String,
    pub access_token: Option<String>,
    pub account_type: AccountType,
    #[serde(default)]
    pub refresh_token: Option<String>,
    #[serde(default)]
    pub microsoft_client_id: Option<String>,
    #[serde(default)]
    pub last_refreshed_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub last_verified_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum AccountType {
    Microsoft,
    Offline,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoredAccount {
    username: String,
    uuid: String,
    account_type: AccountType,
    #[serde(default)]
    microsoft_client_id: Option<String>,
    #[serde(default)]
    last_refreshed_at: Option<DateTime<Utc>>,
    #[serde(default)]
    last_verified_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PersistedAccount {
    username: String,
    uuid: String,
    account_type: AccountType,
    #[serde(default)]
    access_token: Option<String>,
    #[serde(default)]
    refresh_token: Option<String>,
    #[serde(default)]
    microsoft_client_id: Option<String>,
    #[serde(default)]
    last_refreshed_at: Option<DateTime<Utc>>,
    #[serde(default)]
    last_verified_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountSummary {
    pub username: String,
    pub uuid: String,
    pub account_type: AccountType,
    pub authenticated: bool,
    #[serde(default)]
    pub manual_check_due: bool,
    #[serde(default)]
    pub last_verified_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OAuthAuthResult {
    pub access_token: String,
    pub uuid: String,
    pub username: String,
    pub account: AccountSummary,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceCodeFlowStart {
    pub user_code: String,
    pub device_code: String,
    pub verification_uri: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verification_uri_complete: Option<String>,
    pub expires_in: u64,
    pub interval: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BackendLauncherSession {
    session_id: String,
    username: String,
    uuid: String,
    access_token: String,
    #[serde(default)]
    refresh_token: Option<String>,
    #[serde(default)]
    verified_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AuthServiceHealth {
    ok: bool,
    configured: bool,
    #[allow(dead_code)]
    persistent_session_storage: bool,
    #[serde(default)]
    message: Option<String>,
}

impl Account {
    pub fn is_authenticated(&self) -> bool {
        self.account_type == AccountType::Microsoft && self.access_token.is_some()
    }

    pub fn summary(&self) -> AccountSummary {
        AccountSummary {
            username: self.username.clone(),
            uuid: self.uuid.clone(),
            account_type: self.account_type.clone(),
            authenticated: self.is_authenticated(),
            manual_check_due: manual_verification_due(self),
            last_verified_at: self.last_verified_at,
        }
    }
}

fn http_client() -> Result<Client> {
    Client::builder()
        .user_agent(format!("VantageClient/{}", env!("CARGO_PKG_VERSION")))
        .build()
        .context("Failed to build authentication HTTP client")
}

fn account_path(data_dir: &Path) -> std::path::PathBuf {
    data_dir.join("account.json")
}

pub fn load_account(data_dir: &Path) -> Result<Option<Account>> {
    let path = account_path(data_dir);
    if !path.exists() {
        return Ok(None);
    }

    let bytes = std::fs::read(&path).with_context(|| format!("Failed to read {}", path.display()))?;
    let persisted: PersistedAccount = serde_json::from_slice(&bytes)
        .with_context(|| format!("Failed to decode {}", path.display()))?;
    let mut account = Account::from(persisted.clone());

    let legacy_tokens_found = persisted.access_token.is_some() || persisted.refresh_token.is_some();
    if account.account_type == AccountType::Microsoft {
        if let Some(access_token) = persisted.access_token.as_deref().filter(|value| !value.trim().is_empty()) {
            write_secret(&account.uuid, ACCESS_TOKEN_SECRET_KEY, Some(access_token))?;
        }
        if let Some(refresh_token) = persisted.refresh_token.as_deref().filter(|value| !value.trim().is_empty()) {
            write_secret(&account.uuid, REFRESH_TOKEN_SECRET_KEY, Some(refresh_token))?;
        }

        account.access_token = read_secret(&account.uuid, ACCESS_TOKEN_SECRET_KEY)?;
        account.refresh_token = read_secret(&account.uuid, REFRESH_TOKEN_SECRET_KEY)?;
    } else if legacy_tokens_found {
        purge_account_secrets(&account.uuid)?;
    }

    if legacy_tokens_found {
        write_stored_account(&path, &StoredAccount::from(&account))?;
    }

    Ok(Some(account))
}

pub fn save_account(data_dir: &Path, account: Option<&Account>) -> Result<()> {
    let path = account_path(data_dir);
    match account {
        Some(account) => {
            std::fs::create_dir_all(data_dir)
                .with_context(|| format!("Failed to create {}", data_dir.display()))?;
            sync_account_secrets(account)?;
            write_stored_account(&path, &StoredAccount::from(account))?;
        }
        None => {
            if let Some(existing) = read_persisted_account(&path)? {
                purge_account_secrets(&existing.uuid)?;
            }
            if path.exists() {
                std::fs::remove_file(&path).with_context(|| format!("Failed to remove {}", path.display()))?;
            }
        }
    }

    Ok(())
}

pub async fn initiate_ms_auth(app: AppHandle, data_dir: PathBuf, _client_id: &str) -> Result<DeviceCodeFlowStart> {
    ensure_auth_service_ready().await?;
    close_auth_window(&app);

    let launcher_state = uuid::Uuid::new_v4().to_string();
    let auth_url = build_service_start_url(&launcher_state)?;
    let (tx, rx) = mpsc::unbounded_channel::<Result<String, String>>();
    let redirect_prefix = auth_service_complete_url();
    let expected_state = launcher_state.clone();
    let sent = Arc::new(Mutex::new(false));
    let sent_flag = Arc::clone(&sent);

    WebviewWindowBuilder::new(
        &app,
        AUTH_WINDOW_LABEL,
        WebviewUrl::External(auth_url),
    )
    .title("Sign in with Microsoft")
    .inner_size(520.0, 720.0)
    .resizable(true)
    .on_navigation(move |url| {
        if !url.as_str().starts_with(&redirect_prefix) {
            return true;
        }

        let mut already_sent = sent_flag.lock().expect("auth redirect mutex poisoned");
        if *already_sent {
            return false;
        }
        *already_sent = true;

        let result = parse_redirect_result(url, &expected_state).map_err(|error| error.to_string());
        let _ = tx.send(result);
        false
    })
    .build()
    .context("Failed to open the Microsoft sign-in window.")?;

    let poll_data_dir = data_dir.clone();
    let poll_app = app.clone();
    tokio::spawn(async move {
        if let Err(error) = finish_interactive_login(
            poll_app.clone(),
            poll_data_dir,
            rx,
            launcher_state,
        )
        .await
        {
            close_auth_window(&poll_app);
            let _ = emit_auth_error(&poll_app, &error.to_string());
        }
    });

    Ok(DeviceCodeFlowStart {
        user_code: String::new(),
        device_code: String::new(),
        verification_uri: String::new(),
        verification_uri_complete: None,
        expires_in: AUTH_TIMEOUT_SECONDS,
        interval: 0,
        message: Some("Sign in with Microsoft in the Vantage sign-in window. Vantage will verify Minecraft ownership automatically.".into()),
    })
}

pub async fn prepare_account_for_launch(data_dir: &Path, current: Option<Account>) -> Result<Account> {
    let Some(account) = current else {
        bail!("No Minecraft account is signed in. Complete Microsoft authentication before launching.");
    };

    if account.account_type != AccountType::Microsoft {
        bail!("Vantage requires a Microsoft account before launch. Sign in with Microsoft to continue.");
    }

    if manual_verification_due(&account) {
        bail!("This account needs to be reconnected before launch. Sign in with Microsoft again to continue.");
    }

    let recently_refreshed = account
        .last_refreshed_at
        .map(|timestamp| Utc::now() - timestamp < Duration::minutes(30))
        .unwrap_or(false);

    if recently_refreshed && account.access_token.is_some() {
        return Ok(account);
    }

    let Some(refresh_token) = account.refresh_token.clone() else {
        if account.access_token.is_some() {
            return Ok(account);
        }
        bail!("This Microsoft session cannot be refreshed. Sign in again from Vantage.");
    };

    if let Some(session_id) = refresh_token.strip_prefix("backend:") {
        match refresh_backend_account(session_id, account.last_verified_at).await {
            Ok(refreshed) => {
                save_account(data_dir, Some(&refreshed))?;
                return Ok(refreshed);
            }
            Err(error) => {
                if account.access_token.is_some() {
                    return Ok(account);
                }
                return Err(error);
            }
        }
    }

    match refresh_direct_account(&refresh_token, account.last_verified_at).await {
        Ok(refreshed) => {
            save_account(data_dir, Some(&refreshed))?;
            Ok(refreshed)
        }
        Err(error) => {
            if account.access_token.is_some() {
                Ok(account)
            } else {
                Err(error)
            }
        }
    }
}

async fn finish_interactive_login(
    app: AppHandle,
    data_dir: PathBuf,
    mut redirect_rx: mpsc::UnboundedReceiver<Result<String, String>>,
    launcher_state: String,
) -> Result<()> {
    let grant = wait_for_auth_code(&mut redirect_rx).await?;
    let session = exchange_launcher_grant(&grant, &launcher_state).await?;
    let account = build_backend_account(session);
    save_account(&data_dir, Some(&account))?;
    close_auth_window(&app);
    emit_auth_success(&app, &account)?;
    Ok(())
}

async fn refresh_backend_account(
    session_id: &str,
    last_verified_at: Option<DateTime<Utc>>,
) -> Result<Account> {
    let session = refresh_launcher_session(session_id).await?;
    let mut account = build_backend_account(session);
    account.last_verified_at = last_verified_at;
    Ok(account)
}

async fn refresh_direct_account(
    refresh_token: &str,
    last_verified_at: Option<DateTime<Utc>>,
) -> Result<Account> {
    let response = http_client()?
        .post(format!("{}/api/launcher/refresh", auth_service_base_url()))
        .json(&json!({
            "refreshToken": refresh_token,
        }))
        .send()
        .await
        .context("Failed to refresh the Vantage Microsoft session.")?;

    let session = decode_backend_session(response, "launcher session refresh").await?;
    let mut account = build_backend_account(session);
    account.last_verified_at = last_verified_at.or(account.last_verified_at);
    Ok(account)
}

pub async fn logout_backend_session(account: Option<&Account>) -> Result<()> {
    let Some(session_id) = account
        .and_then(|value| value.refresh_token.as_deref())
        .and_then(|token| token.strip_prefix("backend:"))
    else {
        return Ok(());
    };

    let _ = http_client()?
        .post(format!("{}/api/launcher/logout", auth_service_base_url()))
        .json(&json!({
            "sessionId": session_id,
        }))
        .send()
        .await;

    Ok(())
}

fn auth_service_base_url() -> String {
    std::env::var("VANTAGE_AUTH_SERVICE_URL")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .or_else(|| {
            BUNDLED_AUTH_SERVICE_URL
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(ToOwned::to_owned)
        })
        .unwrap_or_else(|| LOCAL_AUTH_SERVICE_URL.to_string())
        .trim_end_matches('/')
        .to_string()
}

fn auth_service_complete_url() -> String {
    std::env::var("VANTAGE_AUTH_SERVICE_COMPLETE_URL")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .or_else(|| {
            BUNDLED_AUTH_SERVICE_COMPLETE_URL
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(ToOwned::to_owned)
        })
        .unwrap_or_else(|| DEFAULT_AUTH_SERVICE_COMPLETE_URL.to_string())
        .trim_end_matches('/')
        .to_string()
}

async fn ensure_auth_service_ready() -> Result<()> {
    let (status, health) = ensure_auth_service_listener().await?;

    if !status || !health.ok {
        bail!(
            "{}",
            health
                .message
                .unwrap_or_else(|| "Vantage sign-in is temporarily unavailable right now.".into())
        );
    }

    if !health.configured {
        bail!(
            "{}",
            health
                .message
                .unwrap_or_else(|| "Vantage sign-in is not ready on this build yet.".into())
        );
    }

    Ok(())
}

pub async fn warm_auth_service() {
    let _ = ensure_auth_service_listener().await;
}

async fn ensure_auth_service_listener() -> Result<(bool, AuthServiceHealth)> {
    if let Ok(health) = fetch_auth_service_health().await {
        return Ok(health);
    }

    if !using_local_auth_service() {
        bail!(
            "Vantage could not reach the hosted sign-in service at {}. Check that your deployed auth service is online and that VANTAGE_AUTH_SERVICE_URL points to it.",
            auth_service_base_url()
        );
    }

    try_start_local_auth_service()?;

    for _ in 0..AUTH_SERVICE_BOOT_ATTEMPTS {
        sleep(StdDuration::from_millis(AUTH_SERVICE_BOOT_WAIT_MS)).await;
        if let Ok(health) = fetch_auth_service_health().await {
            return Ok(health);
        }
    }

    bail!(
        "Vantage could not reach the sign-in service. For local development, run `npm run auth:dev`. For packaged builds, set VANTAGE_AUTH_SERVICE_URL to your hosted auth service."
    )
}

async fn fetch_auth_service_health() -> Result<(bool, AuthServiceHealth)> {
    let response = http_client()?
        .get(format!("{}/health", auth_service_base_url()))
        .send()
        .await
        .context("Vantage could not connect to the sign-in service.")?;

    let status_ok = response.status().is_success();
    let health = response
        .json::<AuthServiceHealth>()
        .await
        .context("Vantage received an invalid sign-in service response.")?;

    Ok((status_ok, health))
}

fn try_start_local_auth_service() -> Result<()> {
    if !using_local_auth_service() {
        bail!("Vantage could not reach the configured sign-in service.");
    }

    if AUTH_SERVICE_START_ATTEMPTED.swap(true, Ordering::SeqCst) {
        return Ok(());
    }

    let (script_path, working_dir) = resolve_local_auth_service_script()?;
    let node_binary = env::var("VANTAGE_AUTH_NODE").unwrap_or_else(|_| "node".to_string());

    Command::new(&node_binary)
        .arg(&script_path)
        .current_dir(working_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .with_context(|| {
            format!(
                "Failed to start the bundled Vantage sign-in service from {} using '{}'.",
                script_path.display(),
                node_binary
            )
        })?;

    Ok(())
}

fn resolve_local_auth_service_script() -> Result<(PathBuf, PathBuf)> {
    if let Ok(script) = env::var("VANTAGE_AUTH_SERVICE_SCRIPT") {
        let script_path = PathBuf::from(script);
        if script_path.exists() {
            let workdir = script_path
                .parent()
                .map(Path::to_path_buf)
                .ok_or_else(|| anyhow!("Invalid Vantage auth service script path."))?;
            return Ok((script_path, workdir));
        }
    }

    let manifest_candidate = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("services")
        .join("vantage-auth-service")
        .join("server.mjs");
    if manifest_candidate.exists() {
        let workdir = manifest_candidate
            .parent()
            .map(Path::to_path_buf)
            .ok_or_else(|| anyhow!("Invalid Vantage auth service source path."))?;
        return Ok((manifest_candidate, workdir));
    }

    if let Ok(current_dir) = env::current_dir() {
        let current_candidate = current_dir
            .join("services")
            .join("vantage-auth-service")
            .join("server.mjs");
        if current_candidate.exists() {
            let workdir = current_candidate
                .parent()
                .map(Path::to_path_buf)
                .ok_or_else(|| anyhow!("Invalid local Vantage auth service path."))?;
            return Ok((current_candidate, workdir));
        }
    }

    if let Ok(exe_path) = env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            let packaged_candidate = exe_dir
                .join("services")
                .join("vantage-auth-service")
                .join("server.mjs");
            if packaged_candidate.exists() {
                let workdir = packaged_candidate
                    .parent()
                    .map(Path::to_path_buf)
                    .ok_or_else(|| anyhow!("Invalid packaged Vantage auth service path."))?;
                return Ok((packaged_candidate, workdir));
            }

            if let Some(contents_dir) = exe_dir.parent() {
                let resources_candidate = contents_dir
                    .join("Resources")
                    .join("services")
                    .join("vantage-auth-service")
                    .join("server.mjs");
                if resources_candidate.exists() {
                    let workdir = resources_candidate
                        .parent()
                        .map(Path::to_path_buf)
                        .ok_or_else(|| anyhow!("Invalid bundled Vantage auth service resource path."))?;
                    return Ok((resources_candidate, workdir));
                }
            }
        }
    }

    bail!("Vantage could not find the bundled sign-in service to start automatically.")
}

fn using_local_auth_service() -> bool {
    auth_service_base_url() == LOCAL_AUTH_SERVICE_URL
}

fn build_service_start_url(launcher_state: &str) -> Result<Url> {
    let mut url = Url::parse(&format!("{}/auth/microsoft/start", auth_service_base_url()))
        .context("Failed to build the Vantage auth service URL.")?;
    url.query_pairs_mut()
        .append_pair("launcher_state", launcher_state);
    Ok(url)
}

async fn wait_for_auth_code(redirect_rx: &mut mpsc::UnboundedReceiver<Result<String, String>>) -> Result<String> {
    match timeout(StdDuration::from_secs(AUTH_TIMEOUT_SECONDS), redirect_rx.recv())
        .await
        .context("Microsoft sign-in timed out before it returned to Vantage.")?
    {
        Some(Ok(code)) => Ok(code),
        Some(Err(error)) => Err(anyhow!(error)),
        None => bail!("Microsoft sign-in window closed before Vantage received the login result."),
    }
}

fn close_auth_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(AUTH_WINDOW_LABEL) {
        let _ = window.close();
    }
}

fn parse_redirect_result(url: &Url, expected_state: &str) -> Result<String> {
    let values = url.query_pairs().into_owned().collect::<Vec<(String, String)>>();

    if let Some(error) = values
        .iter()
        .find_map(|(key, value)| (key == "error").then(|| value.clone()))
    {
        bail!("Microsoft sign-in did not complete: {error}");
    }

    let returned_state = values
        .iter()
        .find_map(|(key, value)| (key == "state").then(|| value.clone()))
        .ok_or_else(|| anyhow!("Microsoft sign-in callback did not include a valid state."))?;

    if returned_state != expected_state {
        bail!("Microsoft sign-in returned an unexpected state.");
    }

    values
        .iter()
        .find_map(|(key, value)| (key == "grant").then(|| value.clone()))
        .ok_or_else(|| anyhow!("Microsoft sign-in callback did not include a launcher grant."))
}

async fn exchange_launcher_grant(grant_token: &str, launcher_state: &str) -> Result<BackendLauncherSession> {
    let response = http_client()?
        .post(format!("{}/api/launcher/exchange", auth_service_base_url()))
        .json(&json!({
            "grantToken": grant_token,
            "launcherState": launcher_state,
        }))
        .send()
        .await
        .context("Failed to exchange the Vantage launcher grant.")?;

    decode_backend_session(response, "launcher grant exchange").await
}

async fn refresh_launcher_session(session_id: &str) -> Result<BackendLauncherSession> {
    let response = http_client()?
        .post(format!("{}/api/launcher/refresh", auth_service_base_url()))
        .json(&json!({
            "sessionId": session_id,
        }))
        .send()
        .await
        .context("Failed to refresh the Vantage backend session.")?;

    decode_backend_session(response, "launcher session refresh").await
}

async fn decode_backend_session(response: reqwest::Response, label: &str) -> Result<BackendLauncherSession> {
    if response.status().is_success() {
        return response
            .json::<BackendLauncherSession>()
            .await
            .with_context(|| format!("Failed to decode the Vantage auth service {label} response."));
    }

    let status = response.status();
    let body = response.text().await.unwrap_or_default();
    let snippet = body.chars().take(220).collect::<String>();
    bail!("Vantage auth service {label} failed ({status}): {snippet}");
}

fn build_backend_account(session: BackendLauncherSession) -> Account {
    Account {
        username: session.username,
        uuid: session.uuid,
        access_token: Some(session.access_token),
        account_type: AccountType::Microsoft,
        refresh_token: session
            .refresh_token
            .filter(|value| !value.trim().is_empty())
            .or_else(|| Some(format!("backend:{}", session.session_id))),
        microsoft_client_id: Some("backend-service".to_string()),
        last_refreshed_at: Some(Utc::now()),
        last_verified_at: Some(session.verified_at.unwrap_or_else(Utc::now)),
    }
}

fn emit_auth_success(app: &AppHandle, account: &Account) -> Result<()> {
    let payload = OAuthAuthResult {
        access_token: account
            .access_token
            .clone()
            .ok_or_else(|| anyhow!("Minecraft authentication did not return an access token."))?,
        uuid: account.uuid.clone(),
        username: account.username.clone(),
        account: account.summary(),
    };

    app.emit(AUTH_SUCCESS_EVENT, payload.clone())
        .context("Failed to notify the frontend about Microsoft authentication success.")?;
    let _ = app.emit("microsoft-auth-success", payload);
    Ok(())
}

fn emit_auth_error(app: &AppHandle, message: &str) -> Result<()> {
    let payload = json!({ "message": message });
    app.emit(AUTH_ERROR_EVENT, payload.clone())
        .context("Failed to notify the frontend about Microsoft authentication failure.")?;
    let _ = app.emit("microsoft-auth-error", payload);
    Ok(())
}

fn manual_verification_due(account: &Account) -> bool {
    account
        .last_verified_at
        .map(|timestamp| Utc::now() - timestamp >= Duration::days(MANUAL_VERIFICATION_WINDOW_DAYS))
        .unwrap_or(true)
}

impl From<PersistedAccount> for Account {
    fn from(value: PersistedAccount) -> Self {
        Self {
            username: value.username,
            uuid: value.uuid,
            access_token: value.access_token,
            account_type: value.account_type,
            refresh_token: value.refresh_token,
            microsoft_client_id: value.microsoft_client_id,
            last_refreshed_at: value.last_refreshed_at,
            last_verified_at: value.last_verified_at,
        }
    }
}

impl From<&Account> for StoredAccount {
    fn from(value: &Account) -> Self {
        Self {
            username: value.username.clone(),
            uuid: value.uuid.clone(),
            account_type: value.account_type.clone(),
            microsoft_client_id: value.microsoft_client_id.clone(),
            last_refreshed_at: value.last_refreshed_at,
            last_verified_at: value.last_verified_at,
        }
    }
}

fn write_stored_account(path: &Path, account: &StoredAccount) -> Result<()> {
    let bytes = serde_json::to_vec_pretty(account)?;
    std::fs::write(path, bytes).with_context(|| format!("Failed to write {}", path.display()))?;
    Ok(())
}

fn read_persisted_account(path: &Path) -> Result<Option<PersistedAccount>> {
    if !path.exists() {
        return Ok(None);
    }

    let bytes = std::fs::read(path).with_context(|| format!("Failed to read {}", path.display()))?;
    let account = serde_json::from_slice(&bytes)
        .with_context(|| format!("Failed to decode {}", path.display()))?;
    Ok(Some(account))
}

fn sync_account_secrets(account: &Account) -> Result<()> {
    write_secret(
        &account.uuid,
        ACCESS_TOKEN_SECRET_KEY,
        account.access_token.as_deref(),
    )?;
    write_secret(
        &account.uuid,
        REFRESH_TOKEN_SECRET_KEY,
        account.refresh_token.as_deref(),
    )?;
    Ok(())
}

fn purge_account_secrets(account_uuid: &str) -> Result<()> {
    write_secret(account_uuid, ACCESS_TOKEN_SECRET_KEY, None)?;
    write_secret(account_uuid, REFRESH_TOKEN_SECRET_KEY, None)?;
    Ok(())
}

fn read_secret(account_uuid: &str, key: &str) -> Result<Option<String>> {
    let entry = secret_entry(account_uuid, key)?;
    match entry.get_password() {
        Ok(value) => Ok(Some(value)),
        Err(KeyringError::NoEntry) => Ok(None),
        Err(error) => Err(anyhow!(
            "Failed to read {key} from the system credential store: {error}"
        )),
    }
}

fn write_secret(account_uuid: &str, key: &str, value: Option<&str>) -> Result<()> {
    let entry = secret_entry(account_uuid, key)?;
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        Some(secret) => entry
            .set_password(secret)
            .map_err(|error| anyhow!("Failed to store {key} in the system credential store: {error}"))?,
        None => match entry.delete_password() {
            Ok(()) | Err(KeyringError::NoEntry) => {}
            Err(error) => {
                return Err(anyhow!(
                    "Failed to remove {key} from the system credential store: {error}"
                ))
            }
        },
    }
    Ok(())
}

fn secret_entry(account_uuid: &str, key: &str) -> Result<Entry> {
    let account_id = normalized_secret_account_id(account_uuid, key);
    Entry::new(KEYRING_SERVICE, &account_id)
        .map_err(|error| anyhow!("Failed to initialize secure storage for {key}: {error}"))
}

fn normalized_secret_account_id(account_uuid: &str, key: &str) -> String {
    let normalized_uuid = account_uuid
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>();

    format!("{normalized_uuid}:{key}")
}
