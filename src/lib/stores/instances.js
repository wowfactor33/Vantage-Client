import { derived, get, writable } from 'svelte/store';
import { customModPresets, DEFAULT_VERSION_BY_MODE, selectedVersion } from '$lib/stores/app.js';
import { ALL_MODS, MOD_PACKS, enabledMods, expandModSelection, setEnabledMods } from '$lib/stores/mods.js';
import { DEFAULT_PRESET_BY_MODE, choosePreset, pvpMode, selectedPresetId, switchPvpMode } from '$lib/stores/pvp.js';

const INSTANCES_STORAGE_KEY = 'vantage-instances-v1';
const SELECTED_INSTANCE_STORAGE_KEY = 'vantage-selected-instance-v1';

export const MODLOADERS = [
  { id: 'fabric', label: 'Fabric', note: 'Best current match for Vantage presets and full launcher support.', launchable: true },
  { id: 'quilt', label: 'Quilt', note: 'Search and install compatible Quilt mods now. Direct launch support is still in progress.', launchable: false },
  { id: 'forge', label: 'Forge', note: 'Use this instance for Forge-specific browsing and pack planning while launcher support is being built.', launchable: false },
  { id: 'neoforge', label: 'NeoForge', note: 'Use this for modern NeoForge packs and compatibility planning. Direct launch support is still in progress.', launchable: false },
  { id: 'vanilla', label: 'Vanilla', note: 'Launch clean Minecraft while keeping the instance folder and saved mods.', launchable: true },
];

const instances = writable([]);
const selectedInstanceId = writable(null);

let hydratingInstance = false;
const MOD_BY_ID = new Map(ALL_MODS.map((mod) => [mod.id, mod]));
const MOD_BY_PROJECT_ID = new Map(
  ALL_MODS
    .filter((mod) => mod.projectId)
    .map((mod) => [mod.projectId, mod])
);

function canUseStorage() {
  return typeof window !== 'undefined' && typeof window.localStorage !== 'undefined';
}

function readJson(key, fallback) {
  if (!canUseStorage()) {
    return fallback;
  }

  try {
    const raw = window.localStorage.getItem(key);
    return raw ? JSON.parse(raw) : fallback;
  } catch (_) {
    return fallback;
  }
}

function writeJson(key, value) {
  if (!canUseStorage()) {
    return;
  }

  try {
    window.localStorage.setItem(key, JSON.stringify(value));
  } catch (_) {
    // Keep the launcher usable if local storage is unavailable.
  }
}

function modeLabel(mode) {
  return mode === 'modern' ? 'Modern' : 'Legacy';
}

function makeId() {
  return `instance-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 8)}`;
}

function resolvePresetModIds(mode, presetSource, presetId) {
  if (presetSource === 'system') {
    const pack = MOD_PACKS[presetId];
    return pack ? expandModSelection(pack.modIds) : [];
  }

  if (presetSource === 'user') {
    const preset = get(customModPresets).find((entry) => entry.id === presetId && entry.mode === mode);
    return preset ? expandModSelection(preset.modIds || []) : [];
  }

  return [];
}

function defaultPackIdForMode(mode) {
  return mode === 'modern' ? 'modern_core' : 'legacy_core';
}

function buildInstalledModEntries(modIds, timestamp = new Date().toISOString()) {
  return (modIds || [])
    .map((id) => {
      const mod = MOD_BY_ID.get(id);
      if (!mod) {
        return null;
      }

      return {
        key: `mod:${mod.id}`,
        kind: 'mod',
        modId: mod.id,
        projectId: mod.projectId || null,
        provider: mod.projectId ? 'modrinth' : 'curated',
        title: mod.name,
        author: mod.author || 'Curated Stack',
        description: mod.desc,
        iconUrl: null,
        categories: mod.tags || [],
        downloads: null,
        updateDate: null,
        compatibleVersions: [],
        installedAt: timestamp,
        active: true,
        source: 'preset',
      };
    })
    .filter(Boolean);
}

function mergeInstalledMods(existing = [], incoming = []) {
  const merged = new Map();

  for (const entry of existing) {
    const key = entry.key || `${entry.provider || 'mod'}:${entry.projectId || entry.modId || entry.title}`;
    merged.set(key, { ...entry, key });
  }

  for (const entry of incoming) {
    const key = entry.key || `${entry.provider || 'mod'}:${entry.projectId || entry.modId || entry.title}`;
    const current = merged.get(key);
    merged.set(key, {
      ...(current || {}),
      ...entry,
      key,
      installedAt: entry.installedAt || current?.installedAt || new Date().toISOString(),
    });
  }

  return [...merged.values()];
}

function syncInstalledEntriesWithActiveMods(installedMods = [], modIds = []) {
  const now = new Date().toISOString();
  const activeSet = new Set(modIds || []);
  const seeded = mergeInstalledMods(installedMods, buildInstalledModEntries(modIds, now));

  return seeded.map((entry) => {
    if (entry.modId && MOD_BY_ID.has(entry.modId)) {
      return {
        ...entry,
        active: activeSet.has(entry.modId),
      };
    }

    if (entry.projectId) {
      const linkedMod = MOD_BY_PROJECT_ID.get(entry.projectId);
      if (linkedMod) {
        return {
          ...entry,
          modId: entry.modId || linkedMod.id,
          active: activeSet.has(linkedMod.id),
        };
      }
    }

    return entry;
  });
}

function buildInstance(overrides = {}) {
  const mode = overrides.mode || get(pvpMode) || 'legacy';
  const modloader = overrides.modloader || 'fabric';
  const presetSource = overrides.modPresetSource || 'system';
  const modPresetId = overrides.modPresetId || defaultPackIdForMode(mode);
  const modIds = overrides.modIds || resolvePresetModIds(mode, presetSource, modPresetId);

  return {
    id: overrides.id || makeId(),
    name: overrides.name?.trim() || `${modeLabel(mode)} Instance`,
    mode,
    version: overrides.version || DEFAULT_VERSION_BY_MODE[mode] || '1.8.9',
    modloader,
    pvpPresetId: overrides.pvpPresetId || DEFAULT_PRESET_BY_MODE[mode],
    modPresetSource: presetSource,
    modPresetId,
    modIds,
    installedMods: syncInstalledEntriesWithActiveMods(overrides.installedMods || [], modIds),
    installedResourcePacks: overrides.installedResourcePacks || [],
    installedShaderPacks: overrides.installedShaderPacks || [],
    installedDataPacks: overrides.installedDataPacks || [],
    authorName: overrides.authorName || 'You',
    createdAt: overrides.createdAt || new Date().toISOString(),
    updatedAt: overrides.updatedAt || new Date().toISOString(),
    lastPlayedAt: overrides.lastPlayedAt || null,
  };
}

function persistInstances() {
  writeJson(INSTANCES_STORAGE_KEY, get(instances));
  writeJson(SELECTED_INSTANCE_STORAGE_KEY, get(selectedInstanceId));
}

async function hydrateFromInstance(instance) {
  if (!instance) {
    return;
  }

  hydratingInstance = true;
  selectedVersion.set(instance.version);
  setEnabledMods(instance.modIds || []);
  choosePreset(instance.pvpPresetId || DEFAULT_PRESET_BY_MODE[instance.mode] || DEFAULT_PRESET_BY_MODE.legacy);
  await switchPvpMode(instance.mode || 'legacy');
  hydratingInstance = false;
}

function touchInstance(instance, updates) {
  return {
    ...instance,
    ...updates,
    updatedAt: new Date().toISOString(),
  };
}

function updateCurrentInstance(updates) {
  const currentId = get(selectedInstanceId);
  if (!currentId) {
    return;
  }

  instances.update((all) =>
    all.map((instance) =>
      instance.id === currentId
        ? touchInstance(instance, updates)
        : instance
    )
  );
  persistInstances();
}

export const instanceList = instances;
export { selectedInstanceId };

export const activeInstance = derived([instances, selectedInstanceId], ([$instances, $selectedId]) => {
  return $instances.find((instance) => instance.id === $selectedId) || $instances[0] || null;
});

export async function loadInstances() {
  const storedInstances = readJson(INSTANCES_STORAGE_KEY, []);
  const normalized = Array.isArray(storedInstances) && storedInstances.length
    ? storedInstances.map((instance) => buildInstance(instance))
    : [buildInstance()];
  const storedSelected = readJson(SELECTED_INSTANCE_STORAGE_KEY, normalized[0]?.id || null);
  const selected = normalized.some((instance) => instance.id === storedSelected)
    ? storedSelected
    : normalized[0]?.id || null;

  instances.set(normalized);
  selectedInstanceId.set(selected);
  persistInstances();

  const current = normalized.find((instance) => instance.id === selected) || normalized[0] || null;
  await hydrateFromInstance(current);
}

export async function selectInstance(id) {
  const current = get(instances).find((instance) => instance.id === id);
  if (!current) {
    return;
  }

  selectedInstanceId.set(id);
  persistInstances();
  await hydrateFromInstance(current);
}

export async function createInstance({
  name,
  mode = 'legacy',
  version,
  modloader = 'fabric',
  modPresetSource = 'system',
  modPresetId,
} = {}) {
  const next = buildInstance({
    name,
    mode,
    version: version || DEFAULT_VERSION_BY_MODE[mode],
    modloader,
    modPresetSource,
    modPresetId: modPresetId || (modPresetSource === 'system' ? defaultPackIdForMode(mode) : null),
  });

  instances.update((all) => [next, ...all]);
  selectedInstanceId.set(next.id);
  persistInstances();
  await hydrateFromInstance(next);
  return next;
}

export async function duplicateActiveInstance() {
  const current = get(activeInstance);
  if (!current) {
    return null;
  }

  return createInstance({
    ...current,
    id: undefined,
    name: `${current.name} Copy`,
  });
}

export async function deleteInstance(id) {
  const all = get(instances);
  if (all.length <= 1) {
    return false;
  }

  const next = all.filter((instance) => instance.id !== id);
  const nextSelected = get(selectedInstanceId) === id ? next[0]?.id : get(selectedInstanceId);

  instances.set(next);
  selectedInstanceId.set(nextSelected);
  persistInstances();
  await hydrateFromInstance(next.find((instance) => instance.id === nextSelected) || next[0] || null);
  return true;
}

export function renameInstance(id, name) {
  instances.update((all) =>
    all.map((instance) =>
      instance.id === id ? touchInstance(instance, { name: name.trim() || instance.name }) : instance
    )
  );
  persistInstances();
}

export function setActiveInstancePreset({ source, presetId }) {
  const mode = get(pvpMode);
  const modIds = resolvePresetModIds(mode, source, presetId);
  setEnabledMods(modIds);
  updateCurrentInstance({
    modPresetSource: source,
    modPresetId: presetId,
    modIds,
    installedMods: syncInstalledEntriesWithActiveMods(get(activeInstance)?.installedMods || [], modIds),
  });
}

export function setActiveInstanceModloader(modloader) {
  updateCurrentInstance({ modloader });
}

export function markActiveInstanceLaunched() {
  updateCurrentInstance({
    lastPlayedAt: new Date().toISOString(),
  });
}

export function rememberInstalledMods(instanceId, entries) {
  instances.update((all) =>
    all.map((instance) => {
      if (instance.id !== instanceId) {
        return instance;
      }

      return touchInstance(instance, {
        installedMods: mergeInstalledMods(instance.installedMods || [], entries),
      });
    })
  );
  persistInstances();
}

export function rememberInstalledContent(instanceId, contentType, entries) {
  const bucket =
    contentType === 'resourcepacks'
      ? 'installedResourcePacks'
      : contentType === 'shaders'
        ? 'installedShaderPacks'
        : contentType === 'datapacks'
          ? 'installedDataPacks'
          : 'installedMods';

  instances.update((all) =>
    all.map((instance) => {
      if (instance.id !== instanceId) {
        return instance;
      }

      return touchInstance(instance, {
        [bucket]: mergeInstalledMods(instance[bucket] || [], entries),
      });
    })
  );
  persistInstances();
}

export function setInstalledModActiveState(instanceId, key, active) {
  instances.update((all) =>
    all.map((instance) => {
      if (instance.id !== instanceId) {
        return instance;
      }

      return touchInstance(instance, {
        installedMods: (instance.installedMods || []).map((entry) =>
          entry.key === key ? { ...entry, active } : entry
        ),
      });
    })
  );
  persistInstances();
}

export function applySetupToActiveInstance({ mode, starterPack }) {
  const systemPresetId = defaultPackIdForMode(mode);
  let modPresetSource = 'manual';
  let modPresetId = null;
  let modIds = [];

  if (starterPack === 'recommended' || starterPack === 'system') {
    modPresetSource = 'system';
    modPresetId = systemPresetId;
    modIds = resolvePresetModIds(mode, modPresetSource, modPresetId);
  }

  updateCurrentInstance({
    mode,
    version: DEFAULT_VERSION_BY_MODE[mode],
    pvpPresetId: DEFAULT_PRESET_BY_MODE[mode],
    modPresetSource,
    modPresetId,
    modIds,
  });
}

selectedVersion.subscribe((value) => {
  if (hydratingInstance) {
    return;
  }

  updateCurrentInstance({ version: value });
});

pvpMode.subscribe((value) => {
  if (hydratingInstance) {
    return;
  }

  updateCurrentInstance({ mode: value });
});

selectedPresetId.subscribe((value) => {
  if (hydratingInstance) {
    return;
  }

  updateCurrentInstance({ pvpPresetId: value });
});

enabledMods.subscribe((set) => {
  if (hydratingInstance) {
    return;
  }

  const modIds = [...set];
  const current = get(activeInstance);
  updateCurrentInstance({
    modIds,
    installedMods: syncInstalledEntriesWithActiveMods(current?.installedMods || [], modIds),
  });
});
