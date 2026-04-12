import { writable, derived, get } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';

export const PVP_MODE_DETAILS = {
  legacy: {
    label: 'Legacy PvP',
    badge: '1.7-1.8 via bridge',
    accent: 'legacy',
    summary: 'Fast rod fights, boxing, bridge, and pure CPS-heavy combat on a supported runtime with ViaFabricPlus handling older server compatibility.',
    highlights: ['No cooldown', 'Sword blocking feel', 'ViaFabricPlus bridge'],
  },
  modern: {
    label: 'Modern PvP',
    badge: '1.9+',
    accent: 'modern',
    summary: 'Cooldown-aware duels, shields, crystals, anchors, and modern utility.',
    highlights: ['Shield tracking', 'Cooldown timing', 'Cleaner modern HUDs'],
  },
};

export const PVP_PRESETS = {
  legacy: [
    {
      id: 'ranked',
      name: 'Ranked Grind',
      tagline: 'Lean legacy-combat setup for duels, boxing, nodebuff, and pot ladders through ViaFabricPlus.',
      focus: 'Low input delay, stable FPS, and a minimal HUD while using a supported bridged runtime.',
      assists: ['CPS / FPS overlay', 'Ping + debug strip', 'Old animations', 'Toggle sprint'],
      versions: ['1.8.9'],
      recommendedMods: [
        'viafabricplus',
        'oldcombatedit',
        'sodium',
        'lithium',
        'ferrite-core',
        'modmenu',
        'inventory-hud',
        'not-enough-animations',
        'appleskin',
      ],
    },
    {
      id: 'bridge',
      name: 'Bridge Drill',
      tagline: 'Built around quick resets, movement visibility, and spam-click practice.',
      focus: 'Same legacy baseline with more movement readability and stronger ViaFabricPlus compatibility emphasis.',
      assists: ['ViaFabricPlus', 'Inventory HUD', 'Animation feedback', 'AppleSkin'],
      versions: ['1.8.9', '1.7.10'],
      recommendedMods: [
        'viafabricplus',
        'oldcombatedit',
        'sodium',
        'lithium',
        'ferrite-core',
        'modmenu',
        'inventory-hud',
        'not-enough-animations',
        'appleskin',
      ],
    },
    {
      id: 'uhc',
      name: 'UHC Utility',
      tagline: 'More information on-screen without turning the client into clutter.',
      focus: 'Armor, potion, and food awareness while keeping combat smooth on the bridged legacy stack.',
      assists: ['AppleSkin', 'Inventory HUD', 'ViaFabricPlus', 'Modern launcher compatibility'],
      versions: ['1.8.9', '1.7.10'],
      recommendedMods: [
        'viafabricplus',
        'oldcombatedit',
        'sodium',
        'lithium',
        'ferrite-core',
        'appleskin',
        'inventory-hud',
        'modmenu',
        'not-enough-animations',
      ],
    },
  ],
  modern: [
    {
      id: 'shield',
      name: 'Shield Duel',
      tagline: 'Clean modern sword + axe setup with shield timing front and center.',
      focus: 'Cooldown visibility, shield info, and consistent modern FPS.',
      assists: ['Cooldown ring', 'Shield status', 'No hurt cam', 'Zoom'],
      versions: ['1.21.11', '1.21.1', '1.20.4', '1.20.1'],
      recommendedMods: [
        'viafabricplus',
        'better-combat',
        'reach-entity-attributes',
        'combat-roll',
        'sodium',
        'lithium',
        'ferrite-core',
        'iris',
        'modmenu',
        'inventory-hud',
        'not-enough-animations',
        'appleskin',
      ],
    },
    {
      id: 'crystal',
      name: 'Crystal / SMP',
      tagline: 'HUD-heavy modern pack for totems, anchors, durability, and replay review.',
      focus: 'Situational awareness and information density without killing FPS.',
      assists: ['Totem / armor HUD', 'AppleSkin', 'Replay', 'Detailed debug panel'],
      versions: ['1.21.11', '1.21.1', '1.20.4', '1.20.1', '1.16.5'],
      recommendedMods: [
        'viafabricplus',
        'better-combat',
        'reach-entity-attributes',
        'sodium',
        'lithium',
        'ferrite-core',
        'iris',
        'appleskin',
        'inventory-hud',
        'not-enough-animations',
        'modmenu',
      ],
    },
    {
      id: 'clickspam',
      name: 'Spam-Click Hybrid',
      tagline: 'For bridge-style or hybrid servers where fast clicking still matters.',
      focus: 'Modern combat base with click telemetry and comfort helpers layered on top.',
      assists: ['Spam-click helper', 'CPS / keystrokes', 'Toggle sprint', 'Hit shake removal'],
      versions: ['1.21.11', '1.21.1', '1.20.1', '1.16.5'],
      recommendedMods: [
        'viafabricplus',
        'better-combat',
        'reach-entity-attributes',
        'combat-roll',
        'sodium',
        'lithium',
        'ferrite-core',
        'modmenu',
        'inventory-hud',
        'not-enough-animations',
        'appleskin',
      ],
    },
  ],
};

export const DEFAULT_PRESET_BY_MODE = {
  legacy: 'ranked',
  modern: 'shield',
};

export const pvpMode = writable('legacy');
export const selectedPresetId = writable(DEFAULT_PRESET_BY_MODE.legacy);
export const pvpProfile = writable(null);
export const isLaunching = writable(false);
export const launchLog = writable([]);

export const isLegacy = derived(pvpMode, ($mode) => $mode === 'legacy');
export const modePresets = derived(pvpMode, ($mode) => PVP_PRESETS[$mode] || []);
export const activePreset = derived(
  [pvpMode, selectedPresetId],
  ([$mode, $presetId]) => {
    const presets = PVP_PRESETS[$mode] || [];
    return presets.find((preset) => preset.id === $presetId) || presets[0] || null;
  }
);
export const modeDetail = derived(pvpMode, ($mode) => PVP_MODE_DETAILS[$mode]);

function syncPresetForMode(mode) {
  const presets = PVP_PRESETS[mode] || [];
  const currentPresetId = get(selectedPresetId);

  if (presets.some((preset) => preset.id === currentPresetId)) {
    return;
  }

  selectedPresetId.set(DEFAULT_PRESET_BY_MODE[mode] || presets[0]?.id || null);
}

function applyLocalMode(mode) {
  pvpMode.set(mode);
  syncPresetForMode(mode);
}

export function choosePreset(id) {
  selectedPresetId.set(id);
}

export async function loadPvpProfile() {
  try {
    const profile = await invoke('get_pvp_profile');
    pvpProfile.set(profile);
    applyLocalMode(profile.mode);
  } catch (error) {
    console.error('Failed to load PvP profile:', error);
    applyLocalMode(get(pvpMode));
  }
}

export async function switchPvpMode(mode) {
  applyLocalMode(mode);

  try {
    await invoke('set_pvp_mode', { mode });
  } catch (error) {
    console.error('Failed to set PvP mode:', error);
  }
}

export function addLog(msg) {
  launchLog.update((log) => [
    ...log.slice(-199),
    { time: new Date().toLocaleTimeString(), msg },
  ]);
}
