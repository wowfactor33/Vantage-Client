import { writable } from 'svelte/store';

function modUrl(projectId) {
  return `https://modrinth.com/mod/${projectId}`;
}

export const MOD_REGISTRY = {
  combat: {
    label: 'Combat',
    icon: '⚔',
    mods: [
      {
        id: 'oldcombatedit',
        projectId: 'oldcombatedit',
        name: 'Old Combat Edit',
        author: 'Golden Age Combat Team',
        desc: 'Legacy-style combat edits for players who still want a click-heavy feel.',
        url: modUrl('oldcombatedit'),
        modes: ['legacy'],
        tags: ['legacy', 'combat'],
        recommended: true,
        dependsOn: ['fabric-api', 'puzzles-lib', 'forge-config-api-port'],
      },
      {
        id: 'better-combat',
        projectId: 'better-combat',
        name: 'Better Combat',
        author: 'Daedelus',
        desc: 'Modern combat animation and handling upgrade for newer PvP-focused profiles.',
        url: modUrl('better-combat'),
        modes: ['modern'],
        tags: ['modern', 'combat'],
        recommended: true,
        dependsOn: ['fabric-api', 'playeranimator', 'cloth-config'],
      },
      {
        id: 'reach-entity-attributes',
        projectId: 'reach-entity-attributes',
        name: 'Reach Entity Attributes',
        author: 'JamiesWhiteShirt',
        desc: 'Dependency used by combat-focused mods that extend modern combat systems.',
        url: modUrl('reach-entity-attributes'),
        modes: ['modern'],
        tags: ['library', 'combat'],
        recommended: true,
      },
      {
        id: 'combat-roll',
        projectId: 'combat-roll',
        name: 'Combat Roll',
        author: 'Daedelus',
        desc: 'Movement utility for modern builds that want more active PvP mobility.',
        url: modUrl('combat-roll'),
        modes: ['modern'],
        tags: ['movement', 'combat'],
        recommended: false,
        dependsOn: 'reach-entity-attributes',
      },
      {
        id: 'viafabricplus',
        projectId: 'viafabricplus',
        name: 'ViaFabricPlus',
        author: 'EnZaXD',
        desc: 'Compatibility bridge for keeping a 1.21.11-first modern client usable across many slightly older server versions when the installed stack supports it.',
        url: modUrl('viafabricplus'),
        modes: ['legacy', 'modern'],
        tags: ['compatibility', 'protocol'],
        recommended: true,
        dependsOn: ['fabric-api'],
      },
    ],
  },
  performance: {
    label: 'Performance',
    icon: '⚡',
    mods: [
      {
        id: 'sodium',
        projectId: 'sodium',
        name: 'Sodium',
        author: 'JellySquid',
        desc: 'Core FPS upgrade for Vantage. On macOS, Vantage may auto-disable it during launch if native graphics probing is unstable.',
        url: modUrl('sodium'),
        modes: ['legacy', 'modern'],
        tags: ['fps', 'render'],
        recommended: true,
      },
      {
        id: 'lithium',
        projectId: 'lithium',
        name: 'Lithium',
        author: 'JellySquid',
        desc: 'Optimizes game logic to reduce spikes in combat-heavy sessions.',
        url: modUrl('lithium'),
        modes: ['legacy', 'modern'],
        tags: ['fps', 'logic'],
        recommended: true,
      },
      {
        id: 'ferrite-core',
        projectId: 'ferrite-core',
        name: 'FerriteCore',
        author: 'malte0811',
        desc: 'Cuts memory usage and keeps large sessions stable.',
        url: modUrl('ferrite-core'),
        modes: ['legacy', 'modern'],
        tags: ['memory'],
        recommended: true,
      },
      {
        id: 'iris',
        projectId: 'iris',
        name: 'Iris',
        author: 'coderbot',
        desc: 'Shader support for players who want it without abandoning the performance stack. It may be disabled automatically if Sodium is quarantined on macOS.',
        url: modUrl('iris'),
        modes: ['legacy', 'modern'],
        tags: ['shader'],
        recommended: false,
      },
    ],
  },
  hud: {
    label: 'HUD',
    icon: '📊',
    mods: [
      {
        id: 'modmenu',
        projectId: 'modmenu',
        name: 'Mod Menu',
        author: 'TerraformersMC',
        desc: 'Makes a commercial launcher stack easier to inspect and configure.',
        url: modUrl('modmenu'),
        modes: ['legacy', 'modern'],
        tags: ['ui'],
        recommended: true,
      },
      {
        id: 'inventory-hud',
        projectId: 'inventory-hud',
        name: 'Inventory HUD+',
        author: 'dmitrylovin',
        desc: 'Keeps armor and inventory data visible while fighting.',
        url: modUrl('inventory-hud'),
        modes: ['legacy', 'modern'],
        tags: ['hud', 'inventory'],
        recommended: true,
        dependsOn: ['fabric-api'],
      },
      {
        id: 'not-enough-animations',
        projectId: 'not-enough-animations',
        name: 'Not Enough Animations',
        author: 'tr7zw',
        desc: 'Adds player animation feedback that makes PvP motion easier to read.',
        url: modUrl('not-enough-animations'),
        modes: ['legacy', 'modern'],
        tags: ['animation', 'hud'],
        recommended: true,
        dependsOn: ['fabric-api'],
      },
      {
        id: 'appleskin',
        projectId: 'appleskin',
        name: 'AppleSkin',
        author: 'squeek502',
        desc: 'Food and saturation visibility for UHC, SMP, and longer fights.',
        url: modUrl('appleskin'),
        modes: ['legacy', 'modern'],
        tags: ['food', 'hud'],
        recommended: true,
        dependsOn: ['fabric-api'],
      },
    ],
  },
  capture: {
    label: 'Capture',
    icon: '⏺',
    mods: [
      {
        id: 'replaymod',
        projectId: 'replaymod',
        name: 'Replay Mod',
        author: 'CrushedPixel and contributors',
        desc: 'Record matches and clips from inside Vantage so highlights and review sessions stay tied to the instance you played on.',
        url: modUrl('replaymod'),
        modes: ['modern'],
        tags: ['replay', 'capture', 'video'],
        recommended: false,
        dependsOn: ['fabric-api'],
      },
    ],
  },
  support: {
    label: 'Libraries',
    icon: '🧩',
    mods: [
      {
        id: 'fabric-api',
        projectId: 'fabric-api',
        name: 'Fabric API',
        author: 'FabricMC',
        desc: 'Core compatibility library required by a large part of the Vantage Fabric stack.',
        url: modUrl('fabric-api'),
        modes: ['legacy', 'modern'],
        tags: ['library', 'fabric'],
        recommended: true,
      },
      {
        id: 'cloth-config',
        projectId: 'cloth-config',
        name: 'Cloth Config API',
        author: 'shedaniel',
        desc: 'Configuration library required by Better Combat and a lot of Fabric-side utility mods.',
        url: modUrl('cloth-config'),
        modes: ['modern'],
        tags: ['library', 'config'],
        recommended: false,
        dependsOn: ['fabric-api'],
      },
      {
        id: 'playeranimator',
        projectId: 'playeranimator',
        name: 'Player Animator',
        author: 'KosmX',
        desc: 'Animation library required by Better Combat and related motion mods. Vantage can fall back to the newer Player Animation Library listing on recent Minecraft builds.',
        url: modUrl('player-animation-library'),
        modes: ['modern'],
        tags: ['library', 'animation'],
        recommended: false,
        dependsOn: ['fabric-api'],
      },
      {
        id: 'puzzles-lib',
        projectId: 'puzzles-lib',
        name: 'Puzzles Lib',
        author: 'Fuzs',
        desc: 'Shared library required by Golden Age Combat and similar utility mods.',
        url: modUrl('puzzles-lib'),
        modes: ['modern'],
        tags: ['library'],
        recommended: false,
        dependsOn: ['fabric-api', 'forge-config-api-port'],
      },
      {
        id: 'forge-config-api-port',
        projectId: 'forge-config-api-port',
        name: 'Forge Config API Port',
        author: 'Fuzs',
        desc: 'Config compatibility layer required by some Fabric libraries in the Vantage stack.',
        url: modUrl('forge-config-api-port'),
        modes: ['modern'],
        tags: ['library', 'config'],
        recommended: false,
        dependsOn: ['fabric-api'],
      },
    ],
  },
};

export const MOD_PACKS = {
  legacy_core: {
    id: 'legacy_core',
    mode: 'legacy',
    name: 'Legacy Core',
    desc: 'Your exact legacy Vantage baseline with compatibility and HUD coverage.',
    modIds: [
      'viafabricplus',
      'oldcombatedit',
      'fabric-api',
      'sodium',
      'lithium',
      'ferrite-core',
      'modmenu',
      'inventory-hud',
      'not-enough-animations',
      'appleskin',
    ],
  },
  modern_core: {
    id: 'modern_core',
    mode: 'modern',
    name: 'Modern Core',
    desc: 'Modern combat baseline aimed at 1.21.11 first, with ViaFabricPlus ready for slightly older servers.',
    modIds: [
      'viafabricplus',
      'better-combat',
      'playeranimator',
      'reach-entity-attributes',
      'combat-roll',
      'fabric-api',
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
};

export const ALL_MODS = Object.values(MOD_REGISTRY).flatMap((category) => category.mods);
const MOD_MAP = new Map(ALL_MODS.map((mod) => [mod.id, mod]));

function collectDependencies(ids) {
  const resolved = new Set();
  const queue = [...ids];

  while (queue.length) {
    const id = queue.shift();
    if (!id || resolved.has(id)) {
      continue;
    }

    resolved.add(id);

    const mod = MOD_MAP.get(id);
    if (mod?.dependsOn) {
      const dependencies = Array.isArray(mod.dependsOn) ? mod.dependsOn : [mod.dependsOn];
      queue.push(...dependencies);
    }
  }

  return resolved;
}

export function expandModSelection(ids) {
  return [...collectDependencies(ids)];
}

function collectDependents(id) {
  const dependents = new Set([id]);
  let changed = true;

  while (changed) {
    changed = false;

    for (const mod of ALL_MODS) {
      const dependencies = mod.dependsOn
        ? Array.isArray(mod.dependsOn)
          ? mod.dependsOn
          : [mod.dependsOn]
        : [];
      if (dependencies.some((dependency) => dependents.has(dependency)) && !dependents.has(mod.id)) {
        dependents.add(mod.id);
        changed = true;
      }
    }
  }

  return dependents;
}

export const enabledMods = writable(
  collectDependencies([
    'viafabricplus',
    'oldcombatedit',
    'fabric-api',
    'sodium',
    'lithium',
    'ferrite-core',
    'modmenu',
    'inventory-hud',
    'not-enough-animations',
    'appleskin',
  ])
);

export function setEnabledMods(ids) {
  enabledMods.set(collectDependencies(ids));
}

export function toggleMod(id) {
  enabledMods.update((set) => {
    const next = new Set(set);
    const mod = MOD_MAP.get(id);

    if (!mod) {
      return next;
    }

    if (next.has(id)) {
      if (mod.required) {
        return next;
      }

      const removeIds = collectDependents(id);
      for (const removeId of removeIds) {
        const candidate = MOD_MAP.get(removeId);
        if (!candidate?.required) {
          next.delete(removeId);
        }
      }

      return next;
    }

    const addIds = collectDependencies([id]);
    for (const addId of addIds) {
      next.add(addId);
    }

    return next;
  });
}

export function enableAll(ids) {
  enabledMods.update((set) => {
    const next = new Set(set);
    const expanded = collectDependencies(ids);

    for (const id of expanded) {
      next.add(id);
    }

    return next;
  });
}

export function enablePack(packId) {
  const pack = MOD_PACKS[packId];
  if (!pack) {
    return 0;
  }

  const expanded = [...collectDependencies(pack.modIds)];
  enableAll(expanded);
  return expanded.length;
}

export function enableRecommendedForMode(mode) {
  const ids = ALL_MODS
    .filter((mod) => mod.modes.includes(mode) && mod.recommended)
    .map((mod) => mod.id);

  enableAll(ids);
  return ids.length;
}

export function getProjectIdsByModIds(ids) {
  const projects = [];
  const seen = new Set();

  for (const id of ids) {
    const mod = MOD_MAP.get(id);
    if (!mod?.projectId || seen.has(mod.projectId)) {
      continue;
    }

    seen.add(mod.projectId);
    projects.push(mod.projectId);
  }

  return projects;
}

export function getModsForMode(mode) {
  return ALL_MODS.filter((mod) => mod.modes.includes(mode));
}
