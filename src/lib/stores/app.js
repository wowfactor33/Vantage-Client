import { writable } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';

const BUNDLED_MICROSOFT_CLIENT_ID = (import.meta.env.VITE_MICROSOFT_CLIENT_ID || '').trim();
const UPDATER_ENABLED = (import.meta.env.VITE_ENABLE_UPDATER || 'true').trim().toLowerCase() !== 'false';

export const currentView = writable('home');
export const launcherVersion = writable('1.0.0');
export const javaPath = writable(null);
export const javaChecked = writable(false);
export const selectedVersion = writable('1.8.9');
export const notification = writable(null);
export const account = writable(null);
export const microsoftClientId = writable(BUNDLED_MICROSOFT_CLIENT_ID);
export const launcherUpdate = writable({
  configured: false,
  available: false,
  checking: false,
  installing: false,
  currentVersion: null,
  version: null,
  date: null,
  body: null,
  status: UPDATER_ENABLED ? 'Check for updates any time from Settings.' : 'Updater is disabled for this build.',
});
export const authRequired = writable(false);
export const authReason = writable('');
export const microsoftDeviceAuth = writable(null);
export const SUPPORT_EMAIL = 'wsong32@pupils.nlcsjeju.kr';
export const COMMUNITY_DISCORD_URL = 'https://discord.gg/ECh5ekQdqs';
const PREFS_STORAGE_KEY = 'vantage-launcher-preferences';
const CUSTOM_PRESETS_STORAGE_KEY = 'vantage-custom-mod-presets';
const SERVER_PROFILES_STORAGE_KEY = 'vantage-server-profiles';
const KEYBINDS_STORAGE_KEY = 'vantage-keybinds';
const PRESET_SHARE_CODE_PREFIX = 'VP1';
const PRESET_SHARE_CODE_LENGTH_WIDTH = 4;
const PRESET_SHARE_CODE_CHECKSUM_WIDTH = 4;
const ALPHANUMERIC = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789';

export const DEFAULT_LAUNCHER_PREFERENCES = {
  licenseAccepted: false,
  licenseAcceptedAt: null,
  setupComplete: false,
  preferredMode: 'legacy',
  starterPack: 'recommended',
  autoInstallJava: true,
  autoRepairMods: true,
  enableModrinth: true,
  enableCurseForge: false,
  compactHudLayout: true,
  showWaypointDistance: true,
  showWaypointVerticalCue: true,
  showCompassRing: true,
  setupFinishedAt: null,
  creatorSupportUrl: '',
};

export const DEFAULT_SERVER_FEATURES = {
  instanceMods: true,
  coordsHud: true,
  waypointCompass: true,
  pingArrow3d: true,
  inventorySort: false,
  chestSort: false,
};

export const DEFAULT_KEYBINDS = {
  toggleCoordsHud: 'F6',
  placeWaypointPing: 'V',
  cycleWaypointTarget: 'B',
  toggleWaypointCompass: 'C',
  inventorySort: 'R',
  chestSort: 'T',
};

export const MC_VERSIONS = {
  legacy: [
    { id: '1.8.9', label: '1.8.9', note: 'Best default for ranked legacy PvP', recommended: true },
    { id: '1.8', label: '1.8', note: 'Close to the competitive standard' },
    { id: '1.7.10', label: '1.7.10', note: 'Good for bridge nostalgia and mod-heavy legacy setups' },
    { id: '1.7.2', label: '1.7.2', note: 'Very old-school compatibility pick' },
  ],
  modern: [
    { id: '1.21.11', label: '1.21.11', note: 'Best default for current modern servers and the main Vantage target', recommended: true },
    { id: '1.21.1', label: '1.21.1', note: 'Slightly older modern fallback if a mod stack is still catching up' },
    { id: '1.20.4', label: '1.20.4', note: 'Reliable fallback when you need broader Fabric mod support' },
    { id: '1.20.1', label: '1.20.1', note: 'Older compatibility branch for setups that still need it' },
    { id: '1.16.5', label: '1.16.5', note: 'Good crystal and utility-focused fallback' },
    { id: '1.12.2', label: '1.12.2', note: 'Classic modded modern-era baseline' },
    { id: '1.9.4', label: '1.9.4', note: 'Earliest mainstream cooldown-combat branch' },
  ],
};

export const DEFAULT_VERSION_BY_MODE = {
  legacy: '1.8.9',
  modern: '1.21.11',
};

export const OFFICIAL_OWNERSHIP_NOTICE = {
  title: 'Minecraft Ownership',
  summary:
    'Minecraft is owned by Microsoft through Mojang. Vantage is an unofficial commercial launcher and is not affiliated with Microsoft or Mojang.',
  links: [
    {
      label: 'Microsoft acquisition announcement',
      url: 'https://news.microsoft.com/2014/09/15/microsoft-to-acquire-mojang-and-minecraft/',
    },
    {
      label: 'Mojang joining Microsoft',
      url: 'https://www.minecraft.net/en-us/article/mojang-join-microsoft',
    },
  ],
};

function canUseStorage() {
  return typeof window !== 'undefined' && typeof window.localStorage !== 'undefined';
}

function readStorageJson(key, fallback) {
  if (!canUseStorage()) {
    return fallback;
  }

  try {
    const raw = window.localStorage.getItem(key);
    if (!raw) {
      return fallback;
    }
    return { ...fallback, ...JSON.parse(raw) };
  } catch (_) {
    return fallback;
  }
}

function writeStorageJson(key, value) {
  if (!canUseStorage()) {
    return;
  }

  try {
    window.localStorage.setItem(key, JSON.stringify(value));
  } catch (_) {
    // Ignore storage write failures and keep the launcher usable.
  }
}

function readCustomPresets() {
  if (!canUseStorage()) {
    return [];
  }

  try {
    const raw = window.localStorage.getItem(CUSTOM_PRESETS_STORAGE_KEY);
    if (!raw) {
      return [];
    }

    const parsed = JSON.parse(raw);
    return Array.isArray(parsed) ? parsed.map((preset) => normalizeCustomPreset(preset)).filter(Boolean) : [];
  } catch (_) {
    return [];
  }
}

function randomAlphanumeric(length = 16) {
  const pick = (value) => ALPHANUMERIC[value % ALPHANUMERIC.length];
  const chars = [];

  if (typeof crypto !== 'undefined' && typeof crypto.getRandomValues === 'function') {
    const values = new Uint8Array(length);
    crypto.getRandomValues(values);
    for (const value of values) {
      chars.push(pick(value));
    }
    return chars.join('');
  }

  for (let index = 0; index < length; index += 1) {
    chars.push(ALPHANUMERIC[Math.floor(Math.random() * ALPHANUMERIC.length)]);
  }

  return chars.join('');
}

function encodeBytesToBody(bytes) {
  return [...bytes].map((value) => value.toString(16).padStart(2, '0')).join('').toUpperCase();
}

function decodeBodyToBytes(value, byteLength) {
  const normalized = value.toUpperCase();
  if (!/^[0-9A-F]+$/.test(normalized) || normalized.length !== byteLength * 2) {
    throw new Error('Share code contains unsupported characters.');
  }

  const bytes = new Uint8Array(byteLength);

  for (let index = 0; index < byteLength; index += 1) {
    bytes[index] = Number.parseInt(normalized.slice(index * 2, index * 2 + 2), 16);
  }

  return bytes;
}

function checksumBytes(bytes) {
  let checksum = 0;

  for (const value of bytes) {
    checksum = (checksum * 131 + value) % 1679616;
  }

  return checksum.toString(36).toUpperCase().padStart(PRESET_SHARE_CODE_CHECKSUM_WIDTH, '0');
}

function buildPresetSharePayload(preset) {
  return {
    n: preset.name?.trim() || 'Custom Preset',
    m: preset.mode || 'legacy',
    mods: [...new Set(preset.modIds || [])],
    s: (preset.shareSeed || randomAlphanumeric()).toUpperCase(),
  };
}

function buildPresetShareCode(preset) {
  const payload = buildPresetSharePayload(preset);
  const json = JSON.stringify(payload);
  const bytes = new TextEncoder().encode(json);
  const length = bytes.length.toString(36).toUpperCase().padStart(PRESET_SHARE_CODE_LENGTH_WIDTH, '0');
  const checksum = checksumBytes(bytes);
  const body = encodeBytesToBody(bytes);
  return `${PRESET_SHARE_CODE_PREFIX}${payload.s}${length}${checksum}${body}`;
}

function parsePresetShareCode(code) {
  const normalized = (code || '').trim().toUpperCase();
  if (!normalized) {
    throw new Error('Enter a preset code first.');
  }

  if (!normalized.startsWith(PRESET_SHARE_CODE_PREFIX)) {
    throw new Error('That preset code is not a Vantage preset code.');
  }

  const lengthStart = PRESET_SHARE_CODE_PREFIX.length;
  const seedStart = lengthStart;
  const lengthValueStart = seedStart + 16;
  const checksumStart = lengthValueStart + PRESET_SHARE_CODE_LENGTH_WIDTH;
  const bodyStart = checksumStart + PRESET_SHARE_CODE_CHECKSUM_WIDTH;
  const encodedSeed = normalized.slice(seedStart, lengthValueStart);
  const encodedLength = normalized.slice(lengthValueStart, checksumStart);
  const encodedChecksum = normalized.slice(checksumStart, bodyStart);
  const encodedBody = normalized.slice(bodyStart);

  if (!encodedSeed || encodedSeed.length !== 16 || !encodedBody) {
    throw new Error('That preset code is incomplete.');
  }

  const byteLength = Number.parseInt(encodedLength, 36);
  if (!Number.isFinite(byteLength) || byteLength <= 0) {
    throw new Error('That preset code has an invalid payload length.');
  }

  const bytes = decodeBodyToBytes(encodedBody, byteLength);
  const checksum = checksumBytes(bytes);
  if (checksum !== encodedChecksum) {
    throw new Error('That preset code looks corrupted or incomplete.');
  }

  const payload = JSON.parse(new TextDecoder().decode(bytes));
  return {
    name: payload?.n || 'Shared Preset',
    mode: payload?.m || 'legacy',
    modIds: Array.isArray(payload?.mods) ? [...new Set(payload.mods)] : [],
    shareSeed: (payload?.s || encodedSeed || randomAlphanumeric()).toUpperCase(),
    shareCode: normalized,
  };
}

function normalizeCustomPreset(preset) {
  if (!preset || typeof preset !== 'object') {
    return null;
  }

  const payload = buildPresetSharePayload(preset);
  const normalized = {
    id: preset.id || `preset-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 8)}`,
    name: payload.n,
    mode: payload.m,
    modIds: payload.mods,
    createdAt: preset.createdAt || new Date().toISOString(),
    shareSeed: payload.s,
  };

  normalized.shareCode = preset.shareCode || buildPresetShareCode(normalized);
  return normalized;
}

function readArrayStorage(key) {
  if (!canUseStorage()) {
    return [];
  }

  try {
    const raw = window.localStorage.getItem(key);
    if (!raw) {
      return [];
    }

    const parsed = JSON.parse(raw);
    return Array.isArray(parsed) ? parsed : [];
  } catch (_) {
    return [];
  }
}

export const launcherPreferences = writable(readStorageJson(PREFS_STORAGE_KEY, DEFAULT_LAUNCHER_PREFERENCES));
export const customModPresets = writable(readCustomPresets());
export const serverProfiles = writable(
  readArrayStorage(SERVER_PROFILES_STORAGE_KEY).map((profile) => ({
    ...DEFAULT_SERVER_FEATURES,
    ...profile,
  }))
);
export const keybinds = writable(readStorageJson(KEYBINDS_STORAGE_KEY, DEFAULT_KEYBINDS));

launcherPreferences.subscribe((value) => writeStorageJson(PREFS_STORAGE_KEY, value));
customModPresets.subscribe((value) => writeStorageJson(CUSTOM_PRESETS_STORAGE_KEY, value));
serverProfiles.subscribe((value) => writeStorageJson(SERVER_PROFILES_STORAGE_KEY, value));
keybinds.subscribe((value) => writeStorageJson(KEYBINDS_STORAGE_KEY, value));

export function notify(msg, type = 'info', duration = 3000) {
  notification.set({ msg, type });
  setTimeout(() => notification.set(null), duration);
}

export async function loadVersion() {
  try {
    const version = await invoke('get_launcher_version');
    launcherVersion.set(version);
  } catch (_) {
    // Ignore version lookup failures in the UI.
  }
}

export function finishSetupWizard(updates = {}) {
  launcherPreferences.update((current) => ({
    ...current,
    ...updates,
    setupComplete: true,
    setupFinishedAt: new Date().toISOString(),
  }));
}

export function acceptLauncherLicense() {
  launcherPreferences.update((current) => ({
    ...current,
    licenseAccepted: true,
    licenseAcceptedAt: current.licenseAcceptedAt || new Date().toISOString(),
  }));
}

export function updateLauncherPreferences(updates = {}) {
  launcherPreferences.update((current) => ({
    ...current,
    ...updates,
  }));
}

export function saveCustomModPreset(preset) {
  const id = preset.id || `preset-${Date.now().toString(36)}`;
  const normalized = normalizeCustomPreset({
    ...preset,
    id,
    createdAt: preset.createdAt || new Date().toISOString(),
  });

  customModPresets.update((presets) => {
    const remaining = presets.filter((entry) => entry.id !== id);
    return [normalized, ...remaining].slice(0, 24);
  });

  return normalized;
}

export function removeCustomModPreset(id) {
  customModPresets.update((presets) => presets.filter((preset) => preset.id !== id));
}

export function importCustomModPreset(shareCode) {
  const decoded = parsePresetShareCode(shareCode);
  const imported = normalizeCustomPreset({
    id: `preset-${Date.now().toString(36)}-${decoded.shareSeed.toLowerCase().slice(0, 6)}`,
    name: decoded.name,
    mode: decoded.mode,
    modIds: decoded.modIds,
    createdAt: new Date().toISOString(),
    shareSeed: decoded.shareSeed,
    shareCode: decoded.shareCode,
  });

  customModPresets.update((presets) => {
    const remaining = presets.filter((entry) => entry.shareCode !== imported.shareCode && entry.id !== imported.id);
    return [imported, ...remaining].slice(0, 24);
  });

  return imported;
}

export function normalizeServerAddress(value) {
  return value.trim().toLowerCase().replace(/^https?:\/\//, '').replace(/\/+$/, '');
}

export function saveServerProfile(profile) {
  const address = normalizeServerAddress(profile.address || '');
  if (!address) {
    return null;
  }

  const normalized = {
    address,
    ...DEFAULT_SERVER_FEATURES,
    ...(profile.features || {}),
    updatedAt: new Date().toISOString(),
  };

  serverProfiles.update((profiles) => {
    const remaining = profiles.filter((entry) => entry.address !== address);
    return [normalized, ...remaining].slice(0, 64);
  });

  return normalized;
}

export function removeServerProfile(address) {
  const normalized = normalizeServerAddress(address);
  serverProfiles.update((profiles) => profiles.filter((entry) => entry.address !== normalized));
}

export function updateKeybind(action, key) {
  keybinds.update((current) => ({
    ...current,
    [action]: (key || '').trim().toUpperCase(),
  }));
}

export function resetKeybinds() {
  keybinds.set(DEFAULT_KEYBINDS);
}

export function keybindConflicts(bindMap) {
  const buckets = new Map();

  for (const [action, key] of Object.entries(bindMap || {})) {
    const normalized = (key || '').trim().toUpperCase();
    if (!normalized) {
      continue;
    }

    const existing = buckets.get(normalized) || [];
    existing.push(action);
    buckets.set(normalized, existing);
  }

  return [...buckets.entries()]
    .filter(([, actions]) => actions.length > 1)
    .map(([key, actions]) => ({ key, actions }));
}

export async function loadAccount() {
  try {
    const current = await invoke('get_account');
    account.set(current);
    updateAuthRequirement(current);
    return current;
  } catch (_) {
    account.set(null);
    updateAuthRequirement(null);
    return null;
  }
}

export async function detectJava() {
  try {
    const path = await invoke('check_java');
    javaPath.set(path);
    javaChecked.set(true);
    return path;
  } catch (_) {
    javaChecked.set(true);
    return null;
  }
}

export function loadMicrosoftClientId() {
  microsoftClientId.set(BUNDLED_MICROSOFT_CLIENT_ID);
  return BUNDLED_MICROSOFT_CLIENT_ID;
}

export function saveMicrosoftClientId() {
  microsoftClientId.set(BUNDLED_MICROSOFT_CLIENT_ID);
  return BUNDLED_MICROSOFT_CLIENT_ID;
}

export function hasBundledMicrosoftClientId() {
  return !!BUNDLED_MICROSOFT_CLIENT_ID;
}

export async function logoutMicrosoftAccount() {
  await invoke('logout_account');
  account.set(null);
  clearMicrosoftDeviceAuth();
  updateAuthRequirement(null);
}

export function updateAuthRequirement(current) {
  if (!current) {
    authRequired.set(true);
    authReason.set('Sign in with your Microsoft account to use Vantage.');
    return true;
  }

  if (current.manualCheckDue) {
    authRequired.set(true);
    authReason.set('Your Vantage account check is due. Re-verify this Microsoft account to keep launching.');
    return true;
  }

  authRequired.set(false);
  authReason.set('');
  return false;
}

export async function checkForLauncherUpdates() {
  if (!UPDATER_ENABLED) {
    launcherUpdate.set({
      configured: false,
      available: false,
      checking: false,
      installing: false,
      currentVersion: null,
      version: null,
      date: null,
      body: null,
      status: 'Updater is disabled for this build.',
    });
    return null;
  }

  launcherUpdate.update((current) => ({
    ...current,
    checking: true,
    status: 'Checking for updates...',
  }));

  try {
    const result = await invoke('check_for_launcher_updates');
    launcherUpdate.set({
      ...result,
      checking: false,
      installing: false,
    });
    return result;
  } catch (error) {
    launcherUpdate.update((current) => ({
      ...current,
      checking: false,
      installing: false,
      status: String(error),
    }));
    throw error;
  }
}

export async function installLauncherUpdate() {
  launcherUpdate.update((current) => ({
    ...current,
    installing: true,
    status: current.available ? `Installing Vantage ${current.version || ''}...`.trim() : 'Checking for update before install...',
  }));

  try {
    const result = await invoke('install_launcher_update');
    launcherUpdate.set({
      ...result,
      checking: false,
      installing: false,
    });
    return result;
  } catch (error) {
    launcherUpdate.update((current) => ({
      ...current,
      installing: false,
      status: String(error),
    }));
    throw error;
  }
}

export function beginMicrosoftDeviceAuth(flow) {
  microsoftDeviceAuth.set({
    userCode: flow.userCode || '',
    deviceCode: flow.deviceCode || '',
    verificationUri: flow.verificationUri || '',
    verificationUriComplete: flow.verificationUriComplete || flow.verificationUri || '',
    expiresIn: flow.expiresIn || 300,
    interval: flow.interval || 0,
    message: flow.message || 'Complete Microsoft sign-in in the Vantage window and keep the launcher open while it finishes.',
    startedAt: Date.now(),
  });
}

export function clearMicrosoftDeviceAuth() {
  microsoftDeviceAuth.set(null);
}
