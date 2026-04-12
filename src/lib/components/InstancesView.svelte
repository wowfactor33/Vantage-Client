<script>
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { currentView, customModPresets, DEFAULT_VERSION_BY_MODE, MC_VERSIONS, notify } from '$lib/stores/app.js';
  import { SUPPORT_EMAIL, account, authRequired, authReason, javaChecked, javaPath, microsoftDeviceAuth, beginMicrosoftDeviceAuth, logoutMicrosoftAccount } from '$lib/stores/app.js';
  import { activeInstance, createInstance, deleteInstance, duplicateActiveInstance, instanceList, MODLOADERS, renameInstance, selectInstance, setActiveInstanceModloader, setActiveInstancePreset, rememberInstalledContent, rememberInstalledMods } from '$lib/stores/instances.js';
  import { ALL_MODS, MOD_PACKS, enabledMods, getProjectIdsByModIds, toggleMod } from '$lib/stores/mods.js';
  import { activePreset, addLog, choosePreset, DEFAULT_PRESET_BY_MODE, isLaunching, PVP_PRESETS, pvpMode, switchPvpMode } from '$lib/stores/pvp.js';
  import { selectedVersion } from '$lib/stores/app.js';

  let showCreateModal = false;
  let instanceName = '';
  let instanceMode = 'legacy';
  let instanceVersion = DEFAULT_VERSION_BY_MODE.legacy;
  let instanceModloader = 'fabric';
  let instancePresetSource = 'system';
  let instancePresetId = 'legacy_core';
  let instanceSearch = '';
  let launching = false;
  let creatingInstance = false;
  let providerStatus = { modrinth: true, curseforge: false };
  let modDiscoverQuery = '';
  let searchingProvider = false;
  let providerError = '';
  let searchResults = [];
  let compatibilitySuggestions = [];
  let installingProjectId = null;
  let installingStatus = '';
  let lastInstanceInstall = null;
  let discoverSection;
  let instanceSection = 'content';
  let contentTab = 'mods';
  let installedModsSearch = '';
  let showAddModsOverlay = false;
  let instanceViewMode = 'library';
  let applyVersionFilter = true;
  let applyLoaderFilter = true;
  let searchTimer;

  const MOD_NAME_BY_ID = new Map(ALL_MODS.map((mod) => [mod.id, mod.name]));
  const MOD_BY_PROJECT_ID = new Map(ALL_MODS.filter((mod) => mod.projectId).map((mod) => [mod.projectId, mod]));
  const CONTENT_LABELS = {
    mods: 'Mods',
    datapacks: 'Data Packs',
    resourcepacks: 'Resource Packs',
    shaders: 'Shaders',
    worlds: 'Worlds',
  };

  $: activeMode = $activeInstance?.mode || $pvpMode || 'legacy';
  $: activeLoader = MODLOADERS.find((loader) => loader.id === ($activeInstance?.modloader || 'fabric')) || MODLOADERS[0];
  $: activeLoaderLabel = activeLoader?.label || 'Fabric';
  $: activeInstanceVersion = $activeInstance?.version || $selectedVersion || DEFAULT_VERSION_BY_MODE[activeMode] || '1.21.11';
  $: createLoader = MODLOADERS.find((loader) => loader.id === instanceModloader) || MODLOADERS[0];
  $: activeVersionChoices = MC_VERSIONS[activeMode] || [];
  $: activeSystemPresets = Object.values(MOD_PACKS).filter((pack) => pack.mode === activeMode);
  $: activeUserPresets = $customModPresets.filter((preset) => preset.mode === activeMode);
  $: activeCombatPresets = PVP_PRESETS[activeMode] || [];
  $: activeModPreset =
    $activeInstance?.modPresetSource === 'system'
      ? MOD_PACKS[$activeInstance?.modPresetId]
      : $customModPresets.find((preset) => preset.id === $activeInstance?.modPresetId);
  $: activePresetModNames = (activeModPreset?.modIds || $activeInstance?.modIds || [])
    .map((id) => MOD_NAME_BY_ID.get(id))
    .filter(Boolean);
  $: filteredInstances = $instanceList.filter((instance) => {
    const query = instanceSearch.trim().toLowerCase();
    if (!query) {
      return true;
    }

    return [
      instance.name,
      instance.version,
      instance.mode,
      instance.modloader,
    ]
      .filter(Boolean)
      .some((value) => String(value).toLowerCase().includes(query));
  });
  $: instanceMods = ALL_MODS
    .filter((mod) => mod.modes.includes(activeMode) || mod.modes.length > 1 || ($activeInstance?.modIds || []).includes(mod.id))
    .sort((left, right) => {
      const leftEnabled = $enabledMods.has(left.id) ? 1 : 0;
      const rightEnabled = $enabledMods.has(right.id) ? 1 : 0;
      if (leftEnabled !== rightEnabled) {
        return rightEnabled - leftEnabled;
      }
      const leftRecommended = left.recommended ? 1 : 0;
      const rightRecommended = right.recommended ? 1 : 0;
      if (leftRecommended !== rightRecommended) {
        return rightRecommended - leftRecommended;
      }
      return left.name.localeCompare(right.name);
    });
  $: installedInstanceMods = ($activeInstance?.installedMods || []).filter((entry) => entry.kind === 'mod');
  $: installedResourcePacks = $activeInstance?.installedResourcePacks || [];
  $: installedShaderPacks = $activeInstance?.installedShaderPacks || [];
  $: installedDataPacks = $activeInstance?.installedDataPacks || [];
  $: activeContentItems =
    contentTab === 'resourcepacks'
      ? installedResourcePacks
      : contentTab === 'shaders'
        ? installedShaderPacks
        : contentTab === 'datapacks'
          ? installedDataPacks
          : installedInstanceMods;
  $: filteredInstalledMods = installedInstanceMods.filter((entry) => {
    const query = installedModsSearch.trim().toLowerCase();
    if (!query) {
      return true;
    }

    return [entry.title, entry.author, entry.description, ...(entry.categories || [])]
      .filter(Boolean)
      .some((value) => String(value).toLowerCase().includes(query));
  });
  $: filteredInstalledContent = activeContentItems.filter((entry) => {
    const query = installedModsSearch.trim().toLowerCase();
    if (!query) {
      return true;
    }

    return [entry.title, entry.author, entry.description, ...(entry.categories || [])]
      .filter(Boolean)
      .some((value) => String(value).toLowerCase().includes(query));
  });
  $: installedProjectKeys = new Set(
    installedInstanceMods
      .filter((entry) => entry.projectId)
      .map((entry) => `${entry.provider || 'modrinth'}:${entry.projectId}`)
  );
  $: {
    const overlayOpen = showAddModsOverlay;
    const query = modDiscoverQuery;
    const versionFilterState = applyVersionFilter;
    const loaderFilterState = applyLoaderFilter;
    const instanceId = $activeInstance?.id;
    const instanceVersion = activeInstanceVersion;
    const instanceLoader = $activeInstance?.modloader || 'fabric';

    clearTimeout(searchTimer);

    if (overlayOpen) {
      searchTimer = setTimeout(() => {
        searchProviderMods();
      }, 220);
    }
  }

  $: createVersionChoices = MC_VERSIONS[instanceMode] || [];
  $: createSystemPresets = Object.values(MOD_PACKS).filter((pack) => pack.mode === instanceMode);
  $: createUserPresets = $customModPresets.filter((preset) => preset.mode === instanceMode);

  $: if (createVersionChoices.length && !createVersionChoices.some((version) => version.id === instanceVersion)) {
    instanceVersion = DEFAULT_VERSION_BY_MODE[instanceMode] || createVersionChoices[0].id;
  }

  $: if (instancePresetSource === 'system' && createSystemPresets.length && !createSystemPresets.some((preset) => preset.id === instancePresetId)) {
    instancePresetId = createSystemPresets[0].id;
  }

  $: if (instancePresetSource === 'user' && createUserPresets.length && !createUserPresets.some((preset) => preset.id === instancePresetId)) {
    instancePresetId = createUserPresets[0]?.id || '';
  }

  function formatDate(value) {
    if (!value) {
      return 'New';
    }

    try {
      return new Date(value).toLocaleDateString();
    } catch (_) {
      return 'New';
    }
  }

  function iconLetter(label) {
    return (label || '?').trim().charAt(0).toUpperCase() || '?';
  }

  function projectInstallKey(provider, projectId) {
    return `${provider || 'modrinth'}:${projectId}`;
  }

  function normalizeSearchText(value) {
    return (value || '')
      .trim()
      .toLowerCase()
      .replaceAll('armour', 'armor')
      .replaceAll('colour', 'color')
      .replaceAll('optimise', 'optimize')
      .replaceAll('optimised', 'optimized')
      .replaceAll('behaviour', 'behavior')
      .replaceAll('favourite', 'favorite')
      .replaceAll('defence', 'defense')
      .replaceAll('centre', 'center')
      .replaceAll('customise', 'customize')
      .replaceAll('customised', 'customized');
  }

  function buildLocalCatalogResults(query) {
    if (contentTab !== 'mods') {
      return [];
    }

    const normalized = normalizeSearchText(query);
    if (!normalized) {
      return [];
    }

    return ALL_MODS
      .filter((mod) => mod.projectId)
      .filter((mod) => mod.modes.includes(activeMode) || mod.modes.length > 1)
      .filter((mod) =>
        [
          mod.name,
          mod.author,
          mod.desc,
          mod.projectId,
          ...(mod.tags || []),
        ]
          .filter(Boolean)
          .some((value) => normalizeSearchText(String(value)).includes(normalized))
      )
      .map((mod) => ({
        provider: 'modrinth',
        projectId: mod.projectId,
        title: mod.name,
        description: mod.desc,
        downloads: 0,
        author: mod.author || 'Vantage Catalog',
        iconUrl: null,
        websiteUrl: mod.url || `https://modrinth.com/mod/${mod.projectId}`,
        categories: mod.tags || [],
        displayCategories: mod.tags || [],
        versions: [],
        fallbackCatalog: true,
      }))
      .slice(0, 12);
  }

  onMount(async () => {
    try {
      providerStatus = await invoke('get_mod_provider_status');
    } catch (_) {
      providerStatus = { modrinth: true, curseforge: false };
    }
  });

  function jumpToDiscover() {
    instanceViewMode = 'detail';
    instanceSection = 'content';
    showAddModsOverlay = true;
    discoverSection?.scrollIntoView({ behavior: 'smooth', block: 'start' });
  }

  function openInstanceProfile(id) {
    instanceViewMode = 'detail';
    instanceSection = 'content';
    pickInstance(id).catch((error) => {
      notify(`Could not open that instance: ${error}`, 'error', 5000);
      instanceViewMode = 'library';
    });
  }

  function returnToLibrary() {
    instanceViewMode = 'library';
    showAddModsOverlay = false;
  }

  function setInstanceSection(section) {
    instanceSection = section;
  }

  function setContentTab(tab) {
    contentTab = tab;
  }

  function open(url) {
    if (!url) {
      notify('No provider page is available for this mod yet.', 'info');
      return;
    }

    window.open(url, '_blank');
  }

  function closeAddModsOverlay() {
    showAddModsOverlay = false;
    providerError = '';
    searchingProvider = false;
    searchResults = [];
    compatibilitySuggestions = [];
    lastInstanceInstall = null;
    installingStatus = '';
  }

  function handleOverlayBackdropClick(event) {
    if (event.target === event.currentTarget) {
      closeAddModsOverlay();
    }
  }

  function handleOverlayBackdropKeydown(event) {
    if (event.key === 'Escape') {
      closeAddModsOverlay();
      return;
    }

    if (
      (event.key === 'Enter' || event.key === ' ') &&
      event.target === event.currentTarget
    ) {
      closeAddModsOverlay();
    }
  }

  function isInstalledProject(result) {
    return installedProjectKeys.has(projectInstallKey(result.provider, result.projectId));
  }

  function mapInstalledEntriesFromResult(result, installedItems, providerHint = 'modrinth') {
    const installedAt = new Date().toISOString();

    return (installedItems || []).map((entry) => {
      const linkedMod = MOD_BY_PROJECT_ID.get(entry.projectId);
      const searchMatch = searchResults.find(
        (resultItem) => resultItem.projectId === entry.projectId && resultItem.provider === providerHint
      );
      return {
        key: `${searchMatch?.provider || providerHint}:${entry.projectId}`,
        kind: 'mod',
        contentType: result.contentType || contentTab,
        modId: linkedMod?.id || null,
        projectId: entry.projectId,
        provider: searchMatch?.provider || providerHint,
        title: searchMatch?.title || linkedMod?.name || entry.versionName,
        author: searchMatch?.author || linkedMod?.author || 'Unknown',
        description: searchMatch?.description || linkedMod?.desc || `${entry.versionName} for ${entry.gameVersion}`,
        iconUrl: searchMatch?.iconUrl || null,
        websiteUrl: searchMatch?.websiteUrl || linkedMod?.url || null,
        categories: searchMatch?.displayCategories || searchMatch?.categories || linkedMod?.tags || [],
        downloads: searchMatch?.downloads || null,
        updateDate: entry.versionName || null,
        compatibleVersions: [entry.gameVersion].filter(Boolean),
        installedAt,
        active: true,
        source: 'provider',
      };
    });
  }

  async function installStarterMods(instance) {
    if (!instance?.id || instance.modloader === 'vanilla' || instance.modloader === 'forge' || instance.modloader === 'neoforge') {
      return;
    }

    const projectIds = getProjectIdsByModIds(instance.modIds || []);
    if (!projectIds.length) {
      return;
    }

    try {
      const result = await invoke('install_modrinth_mods', {
        instanceId: instance.id,
        version: instance.version,
        modloader: instance.modloader || 'fabric',
        projectIds,
      });
      rememberInstalledMods(instance.id, mapInstalledEntriesFromResult(result, result.installed, 'modrinth'));
      notify(`Starter mods installed for ${instance.name}.`, 'success', 4500);
    } catch (error) {
      notify(`Created ${instance.name}, but starter mod install failed: ${error}`, 'info', 7000);
    }
  }

  async function pickInstance(id) {
    await selectInstance(id);
  }

  function updateInstanceName(event) {
    if (!$activeInstance?.id) {
      return;
    }

    renameInstance($activeInstance.id, event.currentTarget.value);
  }

  async function updateInstanceMode(mode) {
    if (!$activeInstance) {
      return;
    }

    await switchPvpMode(mode);
    choosePreset(DEFAULT_PRESET_BY_MODE[mode]);
    selectedVersion.set(DEFAULT_VERSION_BY_MODE[mode] || DEFAULT_VERSION_BY_MODE.legacy);
    const defaultPack = Object.values(MOD_PACKS).find((pack) => pack.mode === mode);
    setActiveInstancePreset({
      source: defaultPack ? 'system' : 'manual',
      presetId: defaultPack?.id || null,
    });
    notify(`Switched ${$activeInstance.name} to ${mode === 'modern' ? 'modern' : 'legacy'} mode.`, 'success');
  }

  function updateInstanceVersion(event) {
    selectedVersion.set(event.currentTarget.value);
  }

  function updateInstanceModloader(event) {
    const modloader = event.currentTarget.value;
    setActiveInstanceModloader(modloader);
    const loader = MODLOADERS.find((entry) => entry.id === modloader);
    notify(`Set this instance to ${loader?.label || modloader}. ${loader?.launchable ? '' : 'Launch support for this loader is still in progress.'}`.trim(), loader?.launchable ? 'success' : 'info');
  }

  function updateCombatPreset(event) {
    choosePreset(event.currentTarget.value);
    notify('Saved combat preset for this instance.', 'success');
  }

  function updatePresetSource(event) {
    const nextSource = event.currentTarget.value;
    if (nextSource === 'manual') {
      setActiveInstancePreset({ source: 'manual', presetId: null });
      return;
    }

    const fallbackPreset =
      nextSource === 'system'
        ? activeSystemPresets[0]?.id
        : activeUserPresets[0]?.id;

    setActiveInstancePreset({
      source: nextSource,
      presetId: fallbackPreset || null,
    });
  }

  function updatePresetSelection(event) {
    setActiveInstancePreset({
      source: $activeInstance?.modPresetSource || 'system',
      presetId: event.currentTarget.value || null,
    });
  }

  async function cloneInstance() {
    const copy = await duplicateActiveInstance();
    if (copy) {
      notify(`Duplicated ${copy.name}`, 'success');
    }
  }

  async function removeActiveInstance() {
    if (!$activeInstance?.id) {
      return;
    }

    const removed = await deleteInstance($activeInstance.id);
    if (!removed) {
      notify('Vantage needs at least one instance.', 'info');
      return;
    }

    notify('Instance removed.', 'info');
  }

  async function createNewInstance() {
    creatingInstance = true;

    try {
      const created = await createInstance({
        name: instanceName,
        mode: instanceMode,
        version: instanceVersion,
        modloader: instanceModloader,
        modPresetSource: instancePresetSource,
        modPresetId: instancePresetSource === 'manual' ? null : instancePresetId,
      });

      showCreateModal = false;
      instanceViewMode = 'detail';
      instanceName = '';
      instanceModloader = 'fabric';
      notify(`Created ${created.name}`, 'success');
      await installStarterMods(created);
    } finally {
      creatingInstance = false;
    }
  }

  async function loginMicrosoft() {
    if ($microsoftDeviceAuth) {
      return;
    }

    try {
      const flow = await invoke('initiate_ms_auth', { clientId: '' });
      beginMicrosoftDeviceAuth(flow);
      addLog('Microsoft sign-in window opened.');
      notify('Microsoft sign-in started. Finish the secure Vantage sign-in window to continue.', 'info', 8000);
    } catch (error) {
      notify(`Microsoft sign-in failed: ${error}`, 'error', 7000);
    }
  }

  async function logoutMicrosoft() {
    if ($microsoftDeviceAuth) {
      return;
    }

    try {
      await logoutMicrosoftAccount();
      addLog('Signed out of Microsoft account. Vantage now requires Microsoft sign-in again.');
      notify('Signed out. Vantage requires Microsoft sign-in before it can launch again.', 'info', 6000);
    } catch (error) {
      notify(`Sign-out failed: ${error}`, 'error', 6000);
    }
  }

  async function launchInstance() {
    if (launching) {
      return;
    }

    if (!$activeInstance?.id) {
      notify('Create or select an instance before launching.', 'error', 5000);
      return;
    }

    if (!$javaPath) {
      notify('Java not found. Install Temurin 17 or 21 before launching Vantage.', 'error', 5000);
      return;
    }

    if ($authRequired) {
      notify($authReason || 'Complete Microsoft authentication before launching.', 'error', 7000);
      return;
    }

    launching = true;
    isLaunching.set(true);

    const version = activeInstanceVersion;
    const mode = $pvpMode;
    const preset = $activePreset?.name || 'Starter Pack';
    const instanceId = $activeInstance.id;
    const instanceName = $activeInstance.name || 'Starter Instance';

    addLog(`Launching instance "${instanceName}" on ${version} in ${mode} mode with preset "${preset}"...`);

    try {
      await invoke('launch_minecraft', {
        instanceId,
        version,
        modloader: $activeInstance?.modloader || 'fabric',
        managedProjectIds: getProjectIdsByModIds($activeInstance?.modIds || []),
        pvpMode: mode,
      });
      notify(`Vantage launched ${instanceName}`, 'success');
    } catch (error) {
      addLog(`Launch error: ${error}`);
      try {
        const report = await invoke('create_error_report', {
          request: {
            feature: 'launch',
            message: String(error),
            minecraftVersion: version,
            pvpMode: mode,
            presetName: preset,
          },
        });

        addLog(`Saved error report to ${report.reportPath}`);
        window.open(report.mailtoUrl, '_blank');
        notify(`Launch failed. Error report draft opened for ${SUPPORT_EMAIL}.`, 'error', 7000);
      } catch (reportError) {
        addLog(`Report system error: ${reportError}`);
        notify(`Launch failed: ${error}`, 'error', 6000);
      }
    } finally {
      launching = false;
      isLaunching.set(false);
    }
  }

  async function searchProviderMods() {
    if (!showAddModsOverlay) {
      return;
    }

    if (!$activeInstance?.id) {
      notify('Select an instance before searching mods.', 'info');
      return;
    }

    if (contentTab === 'mods' && (!$activeInstance?.modloader || $activeInstance.modloader === 'vanilla')) {
      providerError = 'Switch this instance away from Vanilla before browsing installable mods.';
      searchResults = [];
      return;
    }

    if (!modDiscoverQuery.trim()) {
      providerError = '';
      searchResults = [];
      compatibilitySuggestions = [];
      return;
    }

    searchingProvider = true;
    providerError = '';
    compatibilitySuggestions = [];

    const versionFilter = applyVersionFilter ? activeInstanceVersion : '';
    const loaderFilter = contentTab === 'mods' && applyLoaderFilter ? ($activeInstance?.modloader || 'fabric') : '';
    const fallbackResults = buildLocalCatalogResults(modDiscoverQuery);

    try {
      const response = await invoke(contentTab === 'mods' ? 'search_mod_projects' : 'search_instance_content', {
        query: modDiscoverQuery.trim(),
        version: versionFilter,
        modloader: loaderFilter,
        contentType: contentTab,
        limit: 16,
      });

      const merged = [...(response.hits || []), ...fallbackResults];
      const deduped = [];
      const seen = new Set();

      for (const result of merged) {
        const key = `${result.provider || 'modrinth'}:${result.projectId}`;
        if (seen.has(key)) {
          continue;
        }
        seen.add(key);
        deduped.push(result);
      }

      searchResults = deduped;
      providerError = response.warnings?.length ? `Some providers failed: ${response.warnings.join(' | ')}` : '';

      if (!searchResults.length && (applyVersionFilter || applyLoaderFilter)) {
        try {
          const broadResponse = await invoke(contentTab === 'mods' ? 'search_mod_projects' : 'search_instance_content', {
            query: modDiscoverQuery.trim(),
            version: '',
            modloader: '',
            contentType: contentTab,
            limit: 8,
          });

          compatibilitySuggestions = (broadResponse.hits || [])
            .filter((result) => !isInstalledProject(result))
            .slice(0, 6);
        } catch (_) {
          compatibilitySuggestions = [];
        }
      }
    } catch (error) {
      searchResults = fallbackResults;
      providerError = String(error);
      compatibilitySuggestions = [];
    } finally {
      searchingProvider = false;
    }
  }

  async function installSearchResult(result) {
    if (installingProjectId || !$activeInstance?.id) {
      return;
    }

    installingProjectId = result.projectId;
    installingStatus =
      contentTab === 'mods'
        ? result.provider === 'modrinth'
          ? 'Installing prerequisites...'
          : 'Installing mod...'
        : `Installing ${CONTENT_LABELS[contentTab].toLowerCase().slice(0, -1)}...`;

    try {
      const installCommand =
        result.provider === 'curseforge'
          ? contentTab === 'mods'
            ? 'install_curseforge_mods'
            : 'install_curseforge_content'
          : contentTab === 'mods'
            ? 'install_modrinth_mods'
            : 'install_modrinth_content';

      lastInstanceInstall = await invoke(installCommand, {
        instanceId: $activeInstance.id,
        version: activeInstanceVersion,
        modloader: $activeInstance?.modloader || 'fabric',
        contentType: contentTab,
        projectIds: [result.projectId],
      });

      const installedEntries = mapInstalledEntriesFromResult(lastInstanceInstall, lastInstanceInstall.installed, result.provider).map((entry) => ({
        ...entry,
        kind: contentTab === 'mods' ? 'mod' : contentTab.slice(0, -1),
        contentType: contentTab,
        active: contentTab === 'mods' ? entry.active : true,
      }));

      if (contentTab === 'mods') {
        rememberInstalledMods($activeInstance.id, installedEntries);
      } else {
        rememberInstalledContent($activeInstance.id, contentTab, installedEntries);
      }
      notify(`Installed ${result.title || result.slug} into ${$activeInstance.name}.`, 'success', 4500);
    } catch (error) {
      notify(`Install failed for ${result.title || result.slug}: ${error}`, 'error', 6500);
    } finally {
      installingProjectId = null;
      installingStatus = '';
    }
  }

  async function quickLaunchInstance(instanceId) {
    await selectInstance(instanceId);
    await launchInstance();
  }
</script>

<div class="instances-view">
  <section class="library-shell">
    <header class="library-head">
      <div class="library-tabs">
        <button class="tab active">My Instances</button>
        <button class="tab" on:click={jumpToDiscover}>Discover</button>
        <button class="tab" on:click={jumpToDiscover}>Browse</button>
        <button class="tab" on:click={() => currentView.set('pvp')}>Servers</button>
      </div>

      <div class="library-tools">
        {#if instanceViewMode === 'library'}
          <label class="search-shell">
            <span class="search-icon">⌕</span>
            <input bind:value={instanceSearch} placeholder="Search your instances..." />
          </label>
        {:else}
          <button class="back-btn" on:click={returnToLibrary}>← Back to Library</button>
        {/if}

        <div class="account-pill">
          <strong>{$account?.username || 'Offline'}</strong>
          <span>{$account ? 'Microsoft connected' : 'Sign-in needed'}</span>
        </div>
      </div>
    </header>

    {#if instanceViewMode === 'library'}
      <div class="action-row">
        <div class="action-buttons">
          <button class="icon-action-btn" on:click={() => (showCreateModal = true)} title="Create Instance" aria-label="Create Instance">
            +
          </button>
          <button class="action-btn" on:click={cloneInstance} disabled={!$activeInstance}>Duplicate</button>
          <button class="action-btn" on:click={() => currentView.set('mods')}>Preset Lab</button>
        </div>

        <div class="library-stats">
          <span>{$instanceList.length} instances</span>
          <span>{filteredInstances.length} shown</span>
          <span>Unlimited profiles</span>
        </div>
      </div>

      <section class="instance-library">
        {#if filteredInstances.length === 0}
          <div class="empty-library">
            <strong>No instances matched that search.</strong>
            <span>Try another name or create a fresh instance.</span>
          </div>
        {:else}
          <div class="instance-grid">
            {#each filteredInstances as instance}
              <div
                class:selected={$activeInstance?.id === instance.id}
                class="library-card"
                role="button"
                tabindex="0"
                on:click={() => openInstanceProfile(instance.id)}
                on:keydown={(event) => (event.key === 'Enter' || event.key === ' ') && openInstanceProfile(instance.id)}
              >
                <div class="library-card-cover {instance.mode === 'modern' ? 'modern' : 'legacy'}">
                  <div class="cover-mark">{iconLetter(instance.name)}</div>
                  <div class="cover-chips">
                    <span>{MODLOADERS.find((loader) => loader.id === instance.modloader)?.label || instance.modloader}</span>
                    <span>{instance.version}</span>
                  </div>
                  <div class="card-hover-actions">
                    <button class="card-play-btn" on:click|stopPropagation={() => quickLaunchInstance(instance.id)}>Play</button>
                  </div>
                </div>

                <div class="library-card-copy">
                  <strong>{instance.name}</strong>
                  <span>By {instance.authorName || 'You'}</span>
                  <div class="library-card-meta">
                    <span>{instance.installedMods?.length || instance.modIds?.length || 0} installed</span>
                    <span>{formatDate(instance.createdAt)}</span>
                  </div>
                </div>
              </div>
            {/each}
          </div>
        {/if}
      </section>
    {:else}
    <section class="selected-instance detail-mode">
      <div class="selected-overview">
        <div class="selected-cover {$activeInstance?.mode === 'modern' ? 'modern' : 'legacy'}">
          <div class="selected-mark">{iconLetter($activeInstance?.name || 'V')}</div>
          <div class="selected-cover-copy">
            <div class="mini-label">Instance Profile</div>
            <h2>{$activeInstance?.name || 'Starter Instance'}</h2>
            <div class="launch-meta">
                <span>{activeInstanceVersion}</span>
              <span>{activeLoaderLabel}</span>
              <span>{activeMode === 'modern' ? 'Modern PvP' : 'Legacy PvP'}</span>
              <span>{($activeInstance?.installedMods || []).length} installed</span>
            </div>
          </div>
        </div>

        <div class="selected-actions">
          <button class="launch-btn" on:click={launchInstance} disabled={launching}>
            {launching ? 'Launching...' : 'Play'}
          </button>
          <div class="quick-actions">
            <button class="action-btn" on:click={jumpToDiscover}>Add Mods</button>
            <button class="action-btn" on:click={cloneInstance}>Duplicate</button>
            {#if $instanceList.length > 1}
              <button class="action-btn danger" on:click={removeActiveInstance}>Delete</button>
            {/if}
          </div>
        </div>
      </div>

      {#if $microsoftDeviceAuth}
        <div class="status-note">Waiting for Microsoft login to complete in the Vantage window...</div>
      {/if}

      {#if !$javaPath && $javaChecked}
        <div class="status-note warn">Java is not ready yet. Install or refresh it in Settings before launching.</div>
      {/if}

      {#if $authRequired}
        <div class="status-note warn">{$authReason || 'Sign in with your Microsoft account to launch this instance.'}</div>
      {/if}

      <div class="instance-page-tabs">
        <button class:active={instanceSection === 'content'} class="page-tab" on:click={() => setInstanceSection('content')}>Content</button>
        <button class:active={instanceSection === 'settings'} class="page-tab" on:click={() => setInstanceSection('settings')}>Settings</button>
      </div>

      {#if instanceSection === 'content'}
        <section class="content-shell">
          <div class="content-tabs">
            <button class:active={contentTab === 'mods'} class="content-tab" on:click={() => setContentTab('mods')}>Mods ({($activeInstance?.modIds || []).length})</button>
            <button class:active={contentTab === 'datapacks'} class="content-tab" on:click={() => setContentTab('datapacks')}>Data Packs ({installedDataPacks.length})</button>
            <button class:active={contentTab === 'resourcepacks'} class="content-tab" on:click={() => setContentTab('resourcepacks')}>Resource Packs ({installedResourcePacks.length})</button>
            <button class:active={contentTab === 'shaders'} class="content-tab" on:click={() => setContentTab('shaders')}>Shaders ({installedShaderPacks.length})</button>
            <button class:active={contentTab === 'worlds'} class="content-tab" on:click={() => setContentTab('worlds')}>Worlds (0)</button>
          </div>

          {#if contentTab === 'mods' || contentTab === 'datapacks' || contentTab === 'resourcepacks' || contentTab === 'shaders'}
            <section class="panel mods-workspace">
              <div class="mods-toolbar">
                <div class="mods-toolbar-copy">
                  <div class="mini-label">Instance {CONTENT_LABELS[contentTab]}</div>
                  <strong>{filteredInstalledContent.length} {CONTENT_LABELS[contentTab].toLowerCase()} shown</strong>
                </div>

                <div class="mods-toolbar-actions">
                  <label class="search-shell table-search">
                    <span class="search-icon">⌕</span>
                    <input bind:value={installedModsSearch} placeholder={`Search installed ${CONTENT_LABELS[contentTab].toLowerCase()}...`} />
                  </label>

                  <button class="icon-square-btn" on:click={() => (showAddModsOverlay = true)} title={`Add ${CONTENT_LABELS[contentTab]}`} aria-label={`Add ${CONTENT_LABELS[contentTab]}`}>
                    +
                  </button>
                </div>
              </div>

              <div class="mods-table-head">
                <span class="name-col">Name</span>
                <span>Author</span>
                <span>Source</span>
                <span>{contentTab === 'mods' ? 'Active' : 'Action'}</span>
              </div>

              <div class="instance-mod-list table-style-list">
                {#if filteredInstalledContent.length === 0}
                  <div class="inline-empty">
                    <strong>No installed {CONTENT_LABELS[contentTab].toLowerCase()} matched this filter.</strong>
                    <span>Add more content from the plus button, or clear the search.</span>
                  </div>
                {:else}
                  {#each filteredInstalledContent as mod (mod.key)}
                    <article class:selected={mod.active} class="instance-mod-row table-row">
                      <div class="instance-mod-main name-col">
                        {#if mod.iconUrl}
                          <img class="mod-icon-image" src={mod.iconUrl} alt={mod.title || 'Mod icon'} />
                        {:else}
                          <div class="mod-icon-tile">{iconLetter(mod.title)}</div>
                        {/if}
                        <div class="instance-mod-copy">
                          <div class="instance-mod-title">
                            <strong>{mod.title}</strong>
                            {#if mod.source === 'preset'}
                              <span class="status-chip recommended">Default</span>
                            {/if}
                          </div>
                          <p>{mod.description}</p>
                        </div>
                      </div>

                      <div class="table-cell">{mod.author || 'Curated Stack'}</div>
                      <div class="table-cell">{mod.provider === 'curseforge' ? 'CurseForge' : mod.provider === 'modrinth' ? 'Modrinth' : 'Curated'}</div>
                      <div class="table-cell toggle-cell">
                        {#if contentTab === 'mods'}
                          <button class:on={mod.active} class="mod-toggle" disabled={!mod.modId} on:click={() => mod.modId && toggleMod(mod.modId)}>
                            {mod.active ? 'On' : 'Off'}
                          </button>
                        {:else}
                          <button class="action-btn compact" on:click={() => open(mod.websiteUrl || mod.url)}>
                            Open
                          </button>
                        {/if}
                      </div>
                    </article>
                  {/each}
                {/if}
              </div>
            </section>
          {:else}
            <section class="panel placeholder-panel">
              <div class="mini-label">{contentTab}</div>
              <h3>Coming next</h3>
              <p class="panel-copy">This instance page is being expanded so data packs, resource packs, shaders, and worlds follow the same clean per-instance flow.</p>
            </section>
          {/if}
        </section>
      {:else}
        <div class="selected-grid">
          <section class="panel">
            <div class="panel-head">
              <div>
                <div class="mini-label">Instance Setup</div>
                <h3>Profile details</h3>
              </div>
            </div>

            <div class="editor-grid">
              <label class="field wide">
                <span>Name</span>
                <input value={$activeInstance?.name || ''} on:change={updateInstanceName} placeholder="Ranked Legacy" />
              </label>

              <div class="field wide">
                <span>Combat Mode</span>
                <div class="mode-row">
                  <button class:selected={activeMode === 'legacy'} class="mode-pill legacy" on:click={() => updateInstanceMode('legacy')}>Legacy</button>
                  <button class:selected={activeMode === 'modern'} class="mode-pill modern" on:click={() => updateInstanceMode('modern')}>Modern</button>
                </div>
              </div>

              <label class="field">
                <span>Version</span>
                <select value={$selectedVersion} on:change={updateInstanceVersion}>
                  {#each activeVersionChoices as version}
                    <option value={version.id}>{version.label}</option>
                  {/each}
                </select>
              </label>

              <label class="field">
                <span>Modloader</span>
                <select value={$activeInstance?.modloader || 'fabric'} on:change={updateInstanceModloader}>
                  {#each MODLOADERS as loader}
                    <option value={loader.id}>{loader.label}</option>
                  {/each}
                </select>
                <small class="field-note">{activeLoader.note}</small>
              </label>

              <label class="field">
                <span>Combat Preset</span>
                <select value={$activeInstance?.pvpPresetId} on:change={updateCombatPreset}>
                  {#each activeCombatPresets as preset}
                    <option value={preset.id}>{preset.name}</option>
                  {/each}
                </select>
              </label>

              <label class="field">
                <span>Preset Source</span>
                <select value={$activeInstance?.modPresetSource || 'manual'} on:change={updatePresetSource}>
                  <option value="system">System default</option>
                  <option value="user" disabled={!activeUserPresets.length}>User preset</option>
                  <option value="manual">Blank instance</option>
                </select>
              </label>

              {#if ($activeInstance?.modPresetSource || 'manual') !== 'manual'}
                <label class="field">
                  <span>{($activeInstance?.modPresetSource || 'system') === 'system' ? 'System Preset' : 'User Preset'}</span>
                  <select value={$activeInstance?.modPresetId || ''} on:change={updatePresetSelection}>
                    {#if ($activeInstance?.modPresetSource || 'system') === 'system'}
                      {#each activeSystemPresets as preset}
                        <option value={preset.id}>{preset.name}</option>
                      {/each}
                    {:else}
                      {#each activeUserPresets as preset}
                        <option value={preset.id}>{preset.name}</option>
                      {/each}
                    {/if}
                  </select>
                </label>
              {/if}
            </div>
          </section>

          <section class="panel side-panel">
            <div class="panel-head">
              <div>
                <div class="mini-label">Account</div>
                <h3>Minecraft login</h3>
              </div>
            </div>

            <div class="account-box">
              {#if $account}
                <div class="instance-copy">
                  <strong>{$account.username}</strong>
                  <span>Microsoft account ready for authenticated launch.</span>
                </div>
                <button class="action-btn danger" on:click={logoutMicrosoft} disabled={!!$microsoftDeviceAuth}>Sign Out</button>
              {:else}
                <div class="instance-copy">
                  <strong>Microsoft Sign-In</strong>
                  <span>Connect your Minecraft account directly from the instance page.</span>
                </div>
                <button class="action-btn" on:click={loginMicrosoft} disabled={!!$microsoftDeviceAuth}>
                  {$microsoftDeviceAuth ? 'Waiting...' : 'Sign In with Microsoft'}
                </button>
              {/if}
            </div>

            <div class="preset-summary">
              <div class="mini-label">Preset Preview</div>
              <strong>{activeModPreset?.name || 'Manual Queue'}</strong>
              <p>{activeModPreset?.desc || 'This instance is using a manual mod queue.'}</p>
              <div class="tag-list">
                {#each activePresetModNames.slice(0, 6) as modName}
                  <span>{modName}</span>
                {/each}
                {#if activePresetModNames.length > 6}
                  <span>+{activePresetModNames.length - 6} more</span>
                {/if}
              </div>
            </div>
          </section>
        </div>
      {/if}
    </section>
    {/if}
  </section>

  {#if showCreateModal}
    <div class="modal-backdrop">
      <div class="modal">
        <div class="mini-label">New Instance</div>
        <h3>Create a Vantage instance</h3>
        <p>Start from a tuned system preset, your own saved preset, or a blank queue.</p>

        <label class="field wide">
          <span>Name</span>
          <input bind:value={instanceName} placeholder="Shield Duel Practice" />
        </label>

        <div class="editor-grid">
          <label class="field">
            <span>Combat Mode</span>
            <select bind:value={instanceMode}>
              <option value="legacy">Legacy</option>
              <option value="modern">Modern</option>
            </select>
          </label>

          <label class="field">
            <span>Version</span>
            <select bind:value={instanceVersion}>
              {#each createVersionChoices as version}
                <option value={version.id}>{version.label}</option>
              {/each}
            </select>
          </label>

          <label class="field">
            <span>Modloader</span>
            <select bind:value={instanceModloader}>
              {#each MODLOADERS as loader}
                <option value={loader.id}>{loader.label}</option>
              {/each}
            </select>
            <small class="field-note">{createLoader.note}</small>
          </label>

          <label class="field">
            <span>Preset Source</span>
            <select bind:value={instancePresetSource}>
              <option value="system">System default</option>
              <option value="user" disabled={!createUserPresets.length}>User preset</option>
              <option value="manual">Blank instance</option>
            </select>
          </label>

          {#if instancePresetSource !== 'manual'}
            <label class="field">
              <span>{instancePresetSource === 'system' ? 'Preset' : 'User Preset'}</span>
              <select bind:value={instancePresetId}>
                {#if instancePresetSource === 'system'}
                  {#each createSystemPresets as preset}
                    <option value={preset.id}>{preset.name}</option>
                  {/each}
                {:else}
                  {#each createUserPresets as preset}
                    <option value={preset.id}>{preset.name}</option>
                  {/each}
                {/if}
              </select>
            </label>
          {/if}
        </div>

        <div class="modal-actions">
          <button class="ghost" on:click={() => (showCreateModal = false)}>Cancel</button>
          <button class="primary" on:click={createNewInstance} disabled={creatingInstance}>
            {creatingInstance ? 'Creating...' : 'Create Instance'}
          </button>
        </div>
      </div>
    </div>
  {/if}

  {#if showAddModsOverlay}
    <div
      class="modal-backdrop add-content-backdrop"
      role="button"
      tabindex="0"
      aria-label="Close add content overlay"
      on:click={handleOverlayBackdropClick}
      on:keydown={handleOverlayBackdropKeydown}
    >
      <div class="modal add-content-modal" bind:this={discoverSection} role="dialog" aria-modal="true">
        <div class="overlay-head">
          <div>
            <div class="mini-label">Add More Content</div>
            <h3>Search {CONTENT_LABELS[contentTab].toLowerCase()} for {$activeInstance?.name || 'this instance'}</h3>
            <p class="panel-copy">Vantage searches compatible providers for this content type, then keeps compatibility filters tied to this instance by default.</p>
          </div>
          <button class="close-btn" on:click={closeAddModsOverlay} aria-label="Close add content overlay">×</button>
        </div>

        <div class="discover-searchbar">
          <span class="search-mark">⌕</span>
          <input
            bind:value={modDiscoverQuery}
            class="discover-input"
            placeholder={`Search ${CONTENT_LABELS[contentTab].toLowerCase()} across supported providers`}
          />
        </div>

        <div class="overlay-meta">
          <div class="provider-row discover-provider-row">
            <span class="provider-chip provider-readonly active">Modrinth</span>
            <span class:muted={!providerStatus.curseforge} class="provider-chip provider-readonly {providerStatus.curseforge ? 'active' : ''}">
              CurseForge {providerStatus.curseforge ? 'Ready' : 'Unavailable'}
            </span>
          </div>

          <div class="discover-meta-strip">
            {#if contentTab === 'mods' && applyLoaderFilter}
              <button class="filter-chip removable" on:click={() => (applyLoaderFilter = false)}>
                Loader: {activeLoaderLabel} ×
              </button>
            {/if}
            {#if applyVersionFilter}
              <button class="filter-chip removable" on:click={() => (applyVersionFilter = false)}>
                Version: {activeInstanceVersion} ×
              </button>
            {/if}
            {#if !applyLoaderFilter || !applyVersionFilter}
              <button class="filter-chip reset" on:click={() => { applyLoaderFilter = true; applyVersionFilter = true; }}>
                Reset compatibility filters
              </button>
            {/if}
          </div>

          <div class="compatibility-disclaimer">
            Some {CONTENT_LABELS[contentTab].toLowerCase()} are hidden because Vantage is filtering results to match this instance’s current settings. Remove a compatibility chip to broaden the search.
          </div>
        </div>

        {#if installingStatus}
          <div class="status-note">{installingStatus}</div>
        {/if}

        {#if providerError && !searchResults.length}
          <div class="inline-empty error-state">
            <strong>Search failed.</strong>
            <span>{providerError}</span>
          </div>
        {:else if searchingProvider}
          <div class="inline-empty">
            <strong>Searching providers...</strong>
            <span>Updating the {CONTENT_LABELS[contentTab].toLowerCase()} list for this instance.</span>
          </div>
        {:else if modDiscoverQuery.trim() && searchResults.length === 0}
          <div class="inline-empty">
            <strong>No matching {CONTENT_LABELS[contentTab].toLowerCase()} found.</strong>
            <span>Try another keyword or remove a compatibility chip.</span>
          </div>
          {#if compatibilitySuggestions.length}
            <div class="compatibility-callout">
              <strong>Closest matches outside your current compatibility filters</strong>
              <span>These results exist, but not for {activeLoaderLabel} on {activeInstanceVersion}.</span>
            </div>
            <div class="overlay-results">
              {#each compatibilitySuggestions as result (`suggestion:${result.provider}:${result.projectId}`)}
                <article class="overlay-result-card suggestion-card">
                  <div class="instance-mod-main">
                    {#if result.iconUrl}
                      <img class="mod-icon-image" src={result.iconUrl} alt={result.title || result.slug || 'Mod icon'} />
                    {:else}
                      <div class="mod-icon-tile">{iconLetter(result.title || result.slug)}</div>
                    {/if}

                    <div class="instance-mod-copy">
                      <div class="instance-mod-title">
                        <strong>{result.title || result.slug || 'Unnamed Mod'}</strong>
                        <span class="status-chip provider-chip-inline">{result.provider === 'curseforge' ? 'CurseForge' : 'Modrinth'}</span>
                      </div>
                      <span class="instance-mod-author">{result.author || 'Unknown'}</span>
                      <p>{result.description || 'No description provided by the provider.'}</p>
                    </div>
                  </div>

                  <div class="result-actions">
                    <button class="action-btn ghost" on:click={() => open(result.websiteUrl || (result.provider === 'curseforge' ? `https://www.curseforge.com/minecraft/mc-mods/${result.slug || result.projectId}` : `https://modrinth.com/mod/${result.slug || result.projectId}`))}>
                      Open
                    </button>
                  </div>
                </article>
              {/each}
            </div>
          {/if}
        {:else}
          {#if providerError}
            <div class="status-note warn">{providerError}</div>
          {/if}
          <div class="overlay-results">
            {#each searchResults as result (`${result.provider}:${result.projectId}`)}
              <article class="overlay-result-card">
                <div class="instance-mod-main">
                  {#if result.iconUrl}
                    <img class="mod-icon-image" src={result.iconUrl} alt={result.title || result.slug || 'Mod icon'} />
                  {:else}
                    <div class="mod-icon-tile">{iconLetter(result.title || result.slug)}</div>
                  {/if}

                  <div class="instance-mod-copy">
                    <div class="instance-mod-title">
                      <strong>{result.title || result.slug || 'Unnamed Mod'}</strong>
                      <span class="status-chip provider-chip-inline">{result.provider === 'curseforge' ? 'CurseForge' : 'Modrinth'}</span>
                    </div>
                    <span class="instance-mod-author">{result.author || 'Unknown'}</span>
                    <div class="result-chip-row">
                      {#if result.downloads}
                        <span class="context-pill">{result.downloads.toLocaleString()} downloads</span>
                      {/if}
                      {#if result.versions?.length}
                        <span class="context-pill">{result.versions.slice(0, 2).join(', ')}</span>
                      {/if}
                      {#if result.displayCategories?.length}
                        {#each result.displayCategories.slice(0, 2) as category}
                          <span class="context-pill">{category}</span>
                        {/each}
                      {/if}
                    </div>
                    <p>{result.description || 'No description provided by the provider.'}</p>
                  </div>
                </div>

                <div class="result-actions">
                  {#if isInstalledProject(result)}
                    <button class="action-btn installed" disabled>Installed</button>
                  {:else}
                    <button
                      class="action-btn"
                      on:click={() => installSearchResult(result)}
                      disabled={installingProjectId === result.projectId}
                    >
                      {installingProjectId === result.projectId ? 'Installing...' : 'Install'}
                    </button>
                  {/if}
                  <button
                    class="action-btn"
                    on:click={() => open(result.websiteUrl || (result.provider === 'curseforge' ? `https://www.curseforge.com/minecraft/mc-mods/${result.slug || result.projectId}` : `https://modrinth.com/mod/${result.slug || result.projectId}`))}
                  >
                    Open
                  </button>
                </div>
              </article>
            {/each}
          </div>
        {/if}
      </div>
    </div>
  {/if}
</div>

<style>
  .instances-view {
    height: 100%;
    overflow-y: auto;
    padding: 24px;
    background:
      radial-gradient(circle at top left, rgba(77, 166, 255, 0.12), transparent 22%),
      linear-gradient(180deg, rgba(14, 17, 23, 1), rgba(20, 24, 32, 1));
  }

  .library-shell,
  .panel,
  .modal {
    border: 1px solid var(--border);
    border-radius: 22px;
    background: rgba(17, 22, 31, 0.94);
    box-shadow: 0 20px 50px rgba(0, 0, 0, 0.22);
  }

  .library-shell {
    padding: 18px 18px 22px;
    display: flex;
    flex-direction: column;
    gap: 18px;
  }

  .library-head,
  .library-tools,
  .action-row,
  .selected-overview,
  .selected-actions,
  .quick-actions,
  .panel-head,
  .modal-actions {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    align-items: center;
  }

  .library-head {
    flex-direction: column;
    align-items: stretch;
    gap: 14px;
    padding-bottom: 14px;
    border-bottom: 1px solid var(--border2);
  }

  .library-tabs {
    display: flex;
    gap: 10px;
    flex-wrap: wrap;
  }

  .tab,
  .action-btn,
  .launch-btn,
  .primary,
  .ghost,
  .back-btn,
  .icon-action-btn,
  .mode-pill {
    font-family: 'Nunito', sans-serif;
  }

  .tab {
    border: 0;
    background: transparent;
    color: var(--text1);
    padding: 6px 0;
    font-size: 15px;
    font-weight: 700;
    cursor: pointer;
    border-bottom: 2px solid transparent;
  }

  .tab.active {
    color: var(--text0);
    border-bottom-color: var(--accent);
  }

  .library-tools {
    align-items: stretch;
  }

  .search-shell {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 16px;
    border-radius: 14px;
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid var(--border2);
  }

  .back-btn {
    padding: 0 16px;
    border-radius: 14px;
    border: 1px solid var(--border2);
    background: rgba(255, 255, 255, 0.03);
    color: var(--text0);
    min-height: 46px;
    cursor: pointer;
    font-weight: 800;
    text-align: left;
  }

  .search-icon {
    color: var(--text2);
    font-size: 15px;
  }

  .search-shell input,
  .field input,
  .field select {
    width: 100%;
    padding: 13px 0;
    border: 0;
    outline: none;
    background: transparent;
    color: var(--text0);
    font-family: 'Nunito', sans-serif;
    font-size: 14px;
  }

  .account-pill {
    min-width: 220px;
    padding: 12px 14px;
    border-radius: 14px;
    border: 1px solid var(--border2);
    background: rgba(255, 255, 255, 0.03);
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .account-pill strong,
  h2,
  h3,
  .panel strong,
  .library-card strong {
    color: var(--text0);
  }

  .account-pill span,
  .library-card-copy span,
  .instance-copy span,
  .instance-mod-copy p,
  .preset-summary p {
    color: var(--text1);
    line-height: 1.55;
  }

  .mini-label,
  .field span {
    font-size: 10px;
    font-weight: 800;
    letter-spacing: 0.16em;
    text-transform: uppercase;
    color: var(--text2);
  }

  .action-row {
    flex-wrap: wrap;
  }

  .action-buttons,
  .library-stats {
    display: flex;
    gap: 10px;
    flex-wrap: wrap;
    align-items: center;
  }

  .action-btn,
  .launch-btn,
  .primary,
  .ghost,
  .icon-action-btn,
  .mode-pill {
    padding: 11px 14px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.03);
    color: var(--text0);
    cursor: pointer;
  }

  .primary,
  .launch-btn {
    background: linear-gradient(180deg, rgba(77, 166, 255, 0.28), rgba(45, 139, 255, 0.18));
    border-color: rgba(77, 166, 255, 0.24);
  }

  .icon-action-btn {
    width: 44px;
    height: 44px;
    padding: 0;
    display: grid;
    place-items: center;
    font-size: 24px;
    font-weight: 800;
    line-height: 1;
    background: linear-gradient(180deg, rgba(77, 166, 255, 0.28), rgba(45, 139, 255, 0.18));
    border-color: rgba(77, 166, 255, 0.24);
  }

  .action-btn.danger {
    color: #ff9fb0;
  }

  .library-stats span,
  .tag-list span,
  .launch-meta span,
  .status-chip {
    padding: 7px 10px;
    border-radius: 999px;
    background: rgba(77, 166, 255, 0.08);
    color: var(--accent);
    font-size: 11px;
    font-weight: 700;
  }

  .instance-library {
    min-height: 0;
  }

  .instance-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(230px, 1fr));
    gap: 14px;
  }

  .empty-library {
    padding: 28px;
    border-radius: 18px;
    border: 1px dashed var(--border);
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .empty-library strong {
    color: var(--text0);
  }

  .library-card {
    width: 100%;
    text-align: left;
    border: 1px solid var(--border2);
    border-radius: 18px;
    background: rgba(255, 255, 255, 0.025);
    overflow: hidden;
    cursor: pointer;
    transition: transform 0.18s ease, border-color 0.18s ease, background 0.18s ease;
  }

  .library-card:hover {
    transform: translateY(-2px);
    border-color: rgba(77, 166, 255, 0.2);
  }

  .library-card.selected {
    border-color: rgba(77, 166, 255, 0.32);
    background: rgba(77, 166, 255, 0.05);
  }

  .card-hover-actions {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: flex-end;
    justify-content: flex-end;
    padding: 14px;
    background: linear-gradient(180deg, rgba(8, 12, 18, 0), rgba(8, 12, 18, 0.56));
    opacity: 0;
    transition: opacity 0.18s ease;
  }

  .library-card:hover .card-hover-actions,
  .library-card.selected .card-hover-actions {
    opacity: 1;
  }

  .card-play-btn {
    padding: 10px 16px;
    border-radius: 12px;
    border: 1px solid rgba(255, 120, 64, 0.24);
    background: linear-gradient(180deg, rgba(255, 120, 64, 0.96), rgba(230, 87, 33, 0.94));
    color: white;
    font-family: 'Nunito', sans-serif;
    font-weight: 900;
    cursor: pointer;
  }

  .library-card-cover,
  .selected-cover {
    position: relative;
    min-height: 146px;
    padding: 16px;
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    background:
      radial-gradient(circle at top left, rgba(255, 255, 255, 0.1), transparent 40%),
      linear-gradient(135deg, rgba(25, 33, 52, 0.98), rgba(15, 19, 28, 0.96));
  }

  .library-card-cover.legacy,
  .selected-cover.legacy {
    background:
      radial-gradient(circle at top left, rgba(255, 140, 66, 0.18), transparent 42%),
      linear-gradient(135deg, rgba(39, 26, 18, 0.98), rgba(18, 17, 23, 0.96));
  }

  .library-card-cover.modern,
  .selected-cover.modern {
    background:
      radial-gradient(circle at top left, rgba(77, 166, 255, 0.2), transparent 42%),
      linear-gradient(135deg, rgba(17, 35, 62, 0.98), rgba(18, 21, 29, 0.96));
  }

  .cover-mark,
  .selected-mark {
    width: 54px;
    height: 54px;
    border-radius: 16px;
    display: grid;
    place-items: center;
    background: rgba(255, 255, 255, 0.08);
    border: 1px solid rgba(255, 255, 255, 0.08);
    color: var(--text0);
    font-size: 24px;
    font-weight: 900;
  }

  .cover-chips {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    justify-content: flex-end;
  }

  .cover-chips span {
    padding: 6px 9px;
    border-radius: 999px;
    background: rgba(15, 19, 28, 0.72);
    color: var(--text0);
    font-size: 11px;
    font-weight: 700;
  }

  .library-card-copy {
    padding: 14px 16px 16px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .instance-copy {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .library-card-meta {
    margin-top: 4px;
    display: flex;
    justify-content: space-between;
    gap: 10px;
    color: var(--text2);
    font-size: 11px;
  }

  .selected-instance {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .instance-page-tabs,
  .content-tabs,
  .mods-toolbar,
  .mods-toolbar-actions {
    display: flex;
    gap: 10px;
    align-items: center;
    flex-wrap: wrap;
  }

  .instance-page-tabs,
  .content-tabs {
    padding-bottom: 10px;
    border-bottom: 1px solid var(--border2);
  }

  .page-tab,
  .content-tab,
  .icon-square-btn {
    font-family: 'Nunito', sans-serif;
    border: 0;
    background: transparent;
    color: var(--text1);
    cursor: pointer;
  }

  .page-tab,
  .content-tab {
    padding: 8px 0;
    font-size: 15px;
    font-weight: 800;
    border-bottom: 2px solid transparent;
  }

  .page-tab.active,
  .content-tab.active {
    color: var(--text0);
    border-bottom-color: var(--accent);
  }

  .content-shell {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .mods-workspace {
    gap: 14px;
  }

  .mods-toolbar {
    justify-content: space-between;
  }

  .mods-toolbar-copy {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .mods-toolbar-copy strong {
    color: var(--text0);
  }

  .table-search {
    min-width: min(320px, 100%);
  }

  .icon-square-btn {
    width: 42px;
    height: 42px;
    border-radius: 12px;
    display: grid;
    place-items: center;
    border: 1px solid rgba(77, 166, 255, 0.24);
    background: linear-gradient(180deg, rgba(77, 166, 255, 0.24), rgba(45, 139, 255, 0.16));
    color: var(--text0);
    font-size: 24px;
    font-weight: 900;
    line-height: 1;
  }

  .mods-table-head {
    display: grid;
    grid-template-columns: minmax(0, 1.7fr) 0.7fr 0.65fr 0.5fr;
    gap: 14px;
    padding: 0 12px 8px;
    color: var(--text2);
    font-size: 11px;
    font-weight: 800;
    letter-spacing: 0.12em;
    text-transform: uppercase;
  }

  .table-style-list {
    gap: 8px;
  }

  .table-row {
    display: grid;
    grid-template-columns: minmax(0, 1.7fr) 0.7fr 0.65fr 0.5fr;
    gap: 14px;
    align-items: center;
  }

  .table-cell {
    color: var(--text1);
    line-height: 1.5;
    min-width: 0;
  }

  .toggle-cell {
    display: flex;
    justify-content: flex-end;
  }

  .placeholder-panel {
    min-height: 220px;
    justify-content: center;
  }

  .overlay-head,
  .overlay-meta {
    display: flex;
    justify-content: space-between;
    gap: 14px;
    align-items: flex-start;
  }

  .close-btn {
    width: 40px;
    height: 40px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.03);
    color: var(--text0);
    font-size: 22px;
    cursor: pointer;
  }

  .filter-chip {
    padding: 8px 12px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.03);
    color: var(--text1);
    font-size: 12px;
    font-weight: 700;
    cursor: pointer;
  }

  .filter-chip.removable {
    border-color: rgba(77, 166, 255, 0.18);
  }

  .filter-chip.reset {
    border-color: rgba(255, 255, 255, 0.08);
  }

  .selected-overview {
    padding: 18px;
    border-radius: 22px;
    border: 1px solid var(--border2);
    background: rgba(255, 255, 255, 0.03);
  }

  .selected-cover {
    flex: 1;
    min-height: 172px;
    display: flex;
    align-items: flex-end;
    gap: 16px;
    border-radius: 20px;
    overflow: hidden;
  }

  .selected-cover-copy {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .selected-cover-copy h2 {
    font-size: 32px;
    line-height: 1.05;
  }

  .selected-actions {
    min-width: 240px;
    flex-direction: column;
    align-items: stretch;
  }

  .quick-actions {
    flex-wrap: wrap;
    justify-content: flex-end;
  }

  .launch-btn {
    font-size: 18px;
    font-weight: 800;
    min-height: 48px;
  }

  .status-note {
    padding: 12px 14px;
    border-radius: 14px;
    background: rgba(77, 166, 255, 0.08);
    border: 1px solid rgba(77, 166, 255, 0.16);
    color: var(--text1);
    line-height: 1.5;
  }

  .status-note.warn {
    background: rgba(240, 150, 20, 0.08);
    border-color: rgba(240, 150, 20, 0.24);
    color: rgba(255, 210, 130, 0.95);
  }

  .selected-grid {
    display: grid;
    grid-template-columns: minmax(0, 1.4fr) minmax(320px, 0.8fr);
    gap: 16px;
  }

  .panel-copy {
    margin: 6px 0 0;
    color: var(--text1);
    line-height: 1.55;
  }

  .panel {
    padding: 20px;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .side-panel {
    gap: 14px;
  }

  .preset-summary {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .editor-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 12px;
  }

  .field.wide {
    grid-column: 1 / -1;
  }

  .field input,
  .field select {
    padding: 12px 14px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.02);
  }

  .field-note {
    color: var(--text2);
    line-height: 1.45;
    font-size: 12px;
  }

  .mode-row {
    display: flex;
    gap: 10px;
  }

  .launch-meta {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .account-box {
    padding: 14px 16px;
    border-radius: 16px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.02);
    display: flex;
    justify-content: space-between;
    gap: 16px;
    align-items: center;
  }

  .mode-pill {
    flex: 1;
    background: rgba(255, 255, 255, 0.02);
  }

  .mode-pill.selected.legacy {
    background: rgba(255, 140, 66, 0.12);
    border-color: rgba(255, 140, 66, 0.2);
    color: var(--legacy);
  }

  .mode-pill.selected.modern {
    background: rgba(66, 217, 160, 0.12);
    border-color: rgba(66, 217, 160, 0.2);
    color: var(--modern);
  }

  .tag-list {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .provider-row {
    display: flex;
    gap: 10px;
    flex-wrap: wrap;
    align-items: center;
  }

  .provider-chip {
    padding: 10px 14px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.02);
    color: var(--text2);
    font-weight: 800;
    letter-spacing: 0.12em;
    text-transform: uppercase;
    font-size: 11px;
  }

  .provider-readonly.active {
    border-color: rgba(77, 166, 255, 0.28);
    background: rgba(77, 166, 255, 0.12);
    color: var(--accent);
  }

  .provider-readonly.muted {
    opacity: 0.68;
  }

  .discover-searchbar {
    display: flex;
    gap: 10px;
    align-items: center;
    padding: 12px 14px;
    border-radius: 16px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.02);
  }

  .search-mark {
    color: var(--text2);
    font-size: 16px;
  }

  .discover-input {
    flex: 1;
    border: 0;
    outline: none;
    background: transparent;
    color: var(--text0);
    font-family: 'Nunito', sans-serif;
    font-size: 14px;
  }

  .discover-meta-strip {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .context-pill {
    padding: 7px 10px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.04);
    color: var(--text1);
    font-size: 11px;
    font-weight: 700;
  }

  .inline-empty {
    padding: 18px;
    border-radius: 16px;
    border: 1px dashed var(--border);
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .inline-empty strong {
    color: var(--text0);
  }

  .inline-empty span {
    color: var(--text1);
  }

  .error-state {
    border-style: solid;
    border-color: rgba(255, 110, 110, 0.22);
    background: rgba(255, 110, 110, 0.06);
  }

  .overlay-results {
    display: flex;
    flex-direction: column;
    gap: 10px;
    max-height: min(56vh, 620px);
    overflow-y: auto;
    padding-right: 4px;
  }

  .overlay-result-card {
    padding: 14px 16px;
    border-radius: 16px;
    border: 1px solid var(--border2);
    background: rgba(255, 255, 255, 0.02);
    display: flex;
    justify-content: space-between;
    gap: 14px;
    align-items: flex-start;
  }

  .result-chip-row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .status-chip.recommended {
    background: rgba(66, 217, 160, 0.12);
    color: var(--modern);
  }

  .instance-mod-list {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .instance-mod-row {
    padding: 14px 16px;
    border-radius: 16px;
    border: 1px solid var(--border2);
    background: rgba(255, 255, 255, 0.02);
    display: flex;
    justify-content: space-between;
    gap: 14px;
    align-items: center;
  }

  .instance-mod-row.selected {
    border-color: rgba(77, 166, 255, 0.26);
    background: rgba(77, 166, 255, 0.06);
  }

  .mod-icon-image {
    width: 44px;
    height: 44px;
    border-radius: 14px;
    object-fit: cover;
    border: 1px solid rgba(77, 166, 255, 0.18);
    background: rgba(255, 255, 255, 0.04);
    flex-shrink: 0;
  }

  .instance-mod-main {
    display: flex;
    gap: 12px;
    align-items: flex-start;
    min-width: 0;
    flex: 1;
  }

  .mod-icon-tile {
    width: 44px;
    height: 44px;
    border-radius: 14px;
    border: 1px solid rgba(77, 166, 255, 0.18);
    background:
      radial-gradient(circle at top left, rgba(77, 166, 255, 0.2), transparent 60%),
      rgba(255, 255, 255, 0.04);
    color: var(--text0);
    display: grid;
    place-items: center;
    font-size: 16px;
    font-weight: 900;
    flex-shrink: 0;
  }

  .instance-mod-copy {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .instance-mod-title {
    display: flex;
    gap: 8px;
    align-items: center;
    flex-wrap: wrap;
  }

  .instance-mod-author {
    color: var(--text2);
    font-size: 12px;
    font-weight: 700;
  }

  .instance-mod-copy p {
    margin: 0;
  }

  .mod-toggle {
    min-width: 84px;
    padding: 11px 14px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.03);
    color: var(--text1);
    font-family: 'Nunito', sans-serif;
    font-weight: 800;
    cursor: pointer;
    flex-shrink: 0;
  }

  .mod-toggle.on {
    border-color: rgba(66, 217, 160, 0.28);
    background: rgba(66, 217, 160, 0.12);
    color: var(--modern);
  }

  .result-actions {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
    justify-content: flex-end;
  }

  .provider-chip-inline {
    background: rgba(77, 166, 255, 0.1);
    color: var(--accent);
  }

  .action-btn.installed {
    border-color: rgba(66, 217, 160, 0.24);
    background: rgba(66, 217, 160, 0.12);
    color: var(--modern);
    cursor: default;
  }

  .modal-backdrop {
    position: fixed;
    inset: 0;
    display: grid;
    place-items: center;
    background: rgba(4, 8, 14, 0.7);
    backdrop-filter: blur(8px);
    z-index: 80;
  }

  .modal {
    width: min(640px, calc(100vw - 40px));
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 22px;
  }

  .add-content-backdrop {
    z-index: 120;
  }

  .add-content-modal {
    width: min(1120px, calc(100vw - 48px));
    max-height: min(88vh, 940px);
    overflow-y: auto;
  }

  @media (max-width: 1180px) {
    .selected-grid,
    .editor-grid {
      grid-template-columns: 1fr;
    }

    .mods-table-head,
    .table-row {
      grid-template-columns: 1fr;
    }

    .mods-table-head {
      display: none;
    }

    .account-box,
    .panel-head,
    .overlay-head,
    .overlay-meta,
    .library-tools,
    .selected-overview,
    .action-row,
    .selected-actions,
    .quick-actions,
    .discover-searchbar,
    .result-actions {
      flex-direction: column;
      align-items: stretch;
    }

    .instance-mod-row,
    .library-tools,
    .mods-toolbar,
    .mods-toolbar-actions {
      flex-direction: column;
      align-items: stretch;
    }

    .mod-toggle {
      width: 100%;
    }

    .toggle-cell {
      justify-content: stretch;
    }

    .account-pill {
      min-width: 0;
    }
  }

  @media (max-width: 760px) {
    .instances-view {
      padding: 16px;
    }

    .library-shell {
      padding: 14px;
    }

    .selected-cover-copy h2 {
      font-size: 24px;
    }

    .instance-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
