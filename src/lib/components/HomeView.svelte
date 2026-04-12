<script>
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import {
    currentView,
    selectedVersion,
    MC_VERSIONS,
    DEFAULT_VERSION_BY_MODE,
    javaPath,
    javaChecked,
    notify,
    detectJava,
    SUPPORT_EMAIL,
    account,
    authRequired,
    authReason,
    microsoftDeviceAuth,
    logoutMicrosoftAccount,
    beginMicrosoftDeviceAuth,
    launcherPreferences,
  } from '$lib/stores/app.js';
  import {
    pvpMode,
    switchPvpMode,
    modeDetail,
    activePreset,
    isLaunching,
    addLog,
  } from '$lib/stores/pvp.js';
  import {
    activeInstance,
    markActiveInstanceLaunched,
  } from '$lib/stores/instances.js';
  import { getProjectIdsByModIds } from '$lib/stores/mods.js';

  let launching = false;
  let showPicker = false;
  let authAttempted = false;

  $: versionList = MC_VERSIONS[$pvpMode] || [];
  $: activeVersion = versionList.find((version) => version.id === $selectedVersion) || versionList[0];
  $: quickStats = [
    { label: 'Instance', value: $activeInstance?.name || 'Starter Instance' },
    { label: 'Combat', value: $modeDetail?.label || 'Legacy PvP' },
    { label: 'Version', value: activeVersion?.id || $selectedVersion },
  ];

  $: if (versionList.length && !versionList.some((version) => version.id === $selectedVersion)) {
    selectedVersion.set(DEFAULT_VERSION_BY_MODE[$pvpMode] || versionList[0].id);
  }
  $: if ($authRequired && !$microsoftDeviceAuth && !authAttempted) {
    authAttempted = true;
    loginMicrosoft();
  }
  $: if (!$authRequired) {
    authAttempted = false;
  }

  onMount(async () => {
    if (!$javaChecked) {
      await detectJava();
    }
  });

  async function setMode(mode) {
    if (mode === $pvpMode) {
      return;
    }

    await switchPvpMode(mode);
    selectedVersion.set(DEFAULT_VERSION_BY_MODE[mode]);
  }

  async function launch() {
    if (launching) {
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

    const version = $selectedVersion;
    const mode = $pvpMode;
    const preset = $activePreset?.name || 'Starter Pack';
    const instanceId = $activeInstance?.id;
    const instanceName = $activeInstance?.name || 'Starter Instance';

    if (!instanceId) {
      notify('Create or select an instance before launching.', 'error', 5000);
      launching = false;
      isLaunching.set(false);
      return;
    }

    addLog(`Launching instance "${instanceName}" on ${version} in ${mode} mode with preset "${preset}"...`);

    try {
      await invoke('launch_minecraft', {
        instanceId,
        version,
        modloader: $activeInstance?.modloader || 'fabric',
        managedProjectIds: getProjectIdsByModIds($activeInstance?.modIds || []),
        pvpMode: mode,
      });
      markActiveInstanceLaunched();
      addLog('Minecraft process started.');
      notify(`Vantage launched ${version}`, 'success');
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
      authAttempted = false;
      addLog('Signed out of Microsoft account. Vantage now requires Microsoft sign-in again.');
      notify('Signed out. Vantage requires Microsoft sign-in before it can launch again.', 'info', 6000);
    } catch (error) {
      notify(`Sign-out failed: ${error}`, 'error', 6000);
    }
  }

  function clickOutside(node) {
    const handler = (event) => {
      if (!node.contains(event.target)) {
        showPicker = false;
      }
    };

    document.addEventListener('mousedown', handler);

    return {
      destroy() {
        document.removeEventListener('mousedown', handler);
      },
    };
  }
</script>

<div class="home">
  <section class="hero">
    <div class="hero-copy">
      <div class="eyebrow">Vantage PvP Launcher</div>
      <h1>One launcher for legacy click-fights and modern cooldown PvP.</h1>
      <p>
        Build a fast client for ranked 1.8, bridge practice, shield duels, or modern crystal/SMP combat without
        rebuilding your stack every time.
      </p>

      <div class="stats">
        {#each quickStats as stat}
          <div class="stat">
            <span class="stat-label">{stat.label}</span>
            <strong>{stat.value}</strong>
          </div>
        {/each}
      </div>
    </div>

    <div class="hero-card">
      <div class="card-top">
        <div>
          <div class="card-label">Active Preset</div>
          <div class="card-name">{$activePreset?.name || 'Starter Pack'}</div>
        </div>
        <span class="pill {$modeDetail?.accent}">{$modeDetail?.badge}</span>
      </div>

      <p class="card-copy">{$activePreset?.tagline}</p>

      <div class="assist-list">
        {#each $activePreset?.assists || [] as assist}
          <span>{assist}</span>
        {/each}
      </div>

      <div class="card-actions">
        <button class="secondary" on:click={() => currentView.set('pvp')}>Tune Presets</button>
        <button class="secondary" on:click={() => currentView.set('mods')}>Open Mods</button>
      </div>

      {#if $launcherPreferences.creatorSupportUrl}
        <a class="quiet-support" href={$launcherPreferences.creatorSupportUrl} target="_blank">Support Vantage</a>
      {/if}
    </div>
  </section>

  <section class="launch-grid">
    <div class="play-card">
      <div class="section-head">
        <div>
          <div class="section-kicker">Play</div>
          <h2>Quick Launch</h2>
        </div>
      </div>

      <div class="field">
        <div class="field-label">Instance</div>
        <div class="instance-shell compact">
          <div class="instance-main compact">
            <div class="instance-copy">
              <strong>{$activeInstance?.name || 'Starter Instance'}</strong>
              <span>{activeVersion?.id || $selectedVersion} · {$activeInstance?.modloader === 'vanilla' ? 'Vanilla' : 'Fabric'} · {$modeDetail?.label || 'Legacy PvP'}</span>
            </div>
            <div class="instance-summary">
              <span>{$activeInstance?.modIds?.length || 0} mods</span>
              <span>{$activeInstance?.lastPlayedAt ? new Date($activeInstance.lastPlayedAt).toLocaleDateString() : 'New'}</span>
            </div>
          </div>
          <button class="instance-manage" on:click={() => currentView.set('instances')}>Manage Instances</button>
        </div>
      </div>

      <div class="field">
        <div class="field-label">Account</div>
        <div class="account-card">
          {#if $account}
            <div class="account-copy">
              <strong>{$account.username}</strong>
              <span>{$account.accountType === 'microsoft' ? 'Microsoft account connected and ready to launch' : 'Offline account active'}</span>
            </div>
            <button class="mini danger" on:click={logoutMicrosoft} disabled={!!$microsoftDeviceAuth}>Sign Out</button>
          {:else}
            <div class="account-copy">
              <strong>Microsoft Sign-In</strong>
              <span>Connect your real Minecraft account in one quick step.</span>
            </div>

            <div class="account-actions">
              <button class="mini" on:click={loginMicrosoft} disabled={!!$microsoftDeviceAuth}>
                {$microsoftDeviceAuth ? 'Waiting...' : 'Sign In with Microsoft'}
              </button>
            </div>
          {/if}
        </div>

        {#if $microsoftDeviceAuth}
          <div class="device-flow">
            <strong>Microsoft Sign-In In Progress</strong>
            <span>Your secure Microsoft sign-in window is open.</span>
            <span>Finish the login there and Vantage will connect your Minecraft account automatically.</span>
          </div>
        {/if}
      </div>

      <div class="field">
        <div class="field-label">Combat Mode</div>
        <div class="mode-row">
          <button class:active={$pvpMode === 'legacy'} class="mode legacy" on:click={() => setMode('legacy')}>
            <span class="mode-title">Legacy</span>
            <span>Older servers via ViaFabricPlus</span>
          </button>
          <button class:active={$pvpMode === 'modern'} class="mode modern" on:click={() => setMode('modern')}>
            <span class="mode-title">Modern</span>
            <span>1.9 and newer</span>
          </button>
        </div>
      </div>

      <div class="field">
        <div class="field-label">Version</div>
        <div class="picker" use:clickOutside>
          <button class="picker-btn" on:click={() => (showPicker = !showPicker)}>
            <div>
              <strong>{activeVersion?.label || $selectedVersion}</strong>
              <span>{activeVersion?.note || 'Custom version selection'}</span>
            </div>
            <span class:flip={showPicker} class="chev">⌄</span>
          </button>

          {#if showPicker}
            <div class="menu">
              {#each versionList as version}
                <button
                  class:selected={$selectedVersion === version.id}
                  class="menu-item"
                  on:click={() => {
                    selectedVersion.set(version.id);
                    showPicker = false;
                  }}
                >
                  <div>
                    <strong>{version.label}</strong>
                    <span>{version.note}</span>
                  </div>
                  {#if version.recommended}
                    <span class="tiny">REC</span>
                  {/if}
                </button>
              {/each}
            </div>
          {/if}
        </div>
      </div>

      <div class="field quick-note">
        <div class="field-label">Preset Stack</div>
        <div class="compact-stack">
          <strong>
            {$activeInstance?.modPresetSource === 'user'
              ? 'Custom preset active'
              : $activeInstance?.modPresetSource === 'system'
                ? 'System preset active'
                : 'Manual mod queue'}
          </strong>
          <span>Fine-tune system and user presets from the new Instances page or the Mods preset lab.</span>
        </div>
      </div>

      <div class="java-bar">
        {#if !$javaChecked}
          <span class="dot pulse"></span>
          <span>Detecting Java runtime...</span>
        {:else if $javaPath}
          <span class="dot ok"></span>
          <span class="mono">{$javaPath}</span>
        {:else}
          <span class="dot err"></span>
          <span>Java not found. Install Temurin 17 or 21 and refresh in Settings.</span>
        {/if}
      </div>

      <button class="launch {$modeDetail?.accent} {launching ? 'busy' : ''}" on:click={launch} disabled={launching}>
        {#if launching}
          <span class="spinner"></span>
          <span>Launching Vantage...</span>
        {:else}
          <span>Launch {$modeDetail?.label}</span>
        {/if}
      </button>

      {#if $authRequired}
        <div class="auth-overlay">
          <div class="auth-overlay-card">
            <div class="field-label">Authentication Required</div>
            <strong>{$authReason || 'Sign in with your Microsoft account to continue.'}</strong>
            <span>
              Sign in once and Vantage will connect your real Minecraft account for authenticated play.
            </span>
            <div class="auth-overlay-actions">
              <button class="overlay-action primary" on:click={loginMicrosoft} disabled={!!$microsoftDeviceAuth}>
                {$microsoftDeviceAuth ? 'Waiting...' : 'Sign In with Microsoft'}
              </button>
            </div>
          </div>
        </div>
      {/if}
    </div>

    <div class="info-column">
      <div class="info-card">
        <div class="section-kicker">Why It Fits</div>
        <h3>{$modeDetail?.label}</h3>
        <p>{$modeDetail?.summary}</p>
        <div class="chip-row">
          {#each $modeDetail?.highlights || [] as highlight}
            <span class="chip">#{highlight}</span>
          {/each}
        </div>
      </div>

      <div class="info-card">
        <div class="section-kicker">Recommended Versions</div>
        <div class="version-stack">
          {#each versionList.slice(0, 3) as version}
            <div class="version-row">
              <strong>{version.id}</strong>
              <span>{version.note}</span>
            </div>
          {/each}
        </div>
      </div>
    </div>
  </section>

</div>

<style>
  .home {
    height: 100%;
    overflow-y: auto;
    padding: 24px;
    display: flex;
    flex-direction: column;
    gap: 20px;
    background:
      radial-gradient(circle at top right, rgba(77, 166, 255, 0.16), transparent 28%),
      radial-gradient(circle at left center, rgba(255, 140, 66, 0.1), transparent 30%),
      linear-gradient(180deg, rgba(20, 24, 32, 0.98), rgba(14, 17, 23, 1));
  }

  .hero {
    display: grid;
    grid-template-columns: 1.5fr 1fr;
    gap: 18px;
  }

  .hero-copy,
  .hero-card,
  .play-card,
  .info-card {
    background: rgba(20, 24, 32, 0.92);
    border: 1px solid var(--border);
    border-radius: 18px;
    box-shadow: 0 20px 50px rgba(0, 0, 0, 0.22);
  }

  .hero-copy {
    padding: 28px;
  }

  .eyebrow,
  .section-kicker,
  .card-label {
    font-size: 10px;
    font-weight: 800;
    letter-spacing: 0.16em;
    text-transform: uppercase;
    color: var(--text2);
  }

  h1 {
    margin: 10px 0 10px;
    font-size: 38px;
    line-height: 1.06;
    max-width: 12ch;
  }

  .hero-copy p {
    max-width: 58ch;
    color: var(--text1);
    line-height: 1.6;
  }

  .stats {
    margin-top: 22px;
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 10px;
  }

  .stat {
    padding: 14px;
    border-radius: 14px;
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid var(--border2);
  }

  .stat-label {
    display: block;
    font-size: 10px;
    color: var(--text2);
    margin-bottom: 6px;
    text-transform: uppercase;
    letter-spacing: 0.1em;
  }

  .stat strong {
    font-size: 14px;
    color: var(--text0);
  }

  .hero-card {
    padding: 22px;
    display: flex;
    flex-direction: column;
    gap: 14px;
    justify-content: space-between;
  }

  .card-top,
  .card-actions {
    display: flex;
    justify-content: space-between;
    gap: 10px;
    align-items: center;
  }

  .card-name {
    margin-top: 6px;
    font-size: 20px;
    font-weight: 800;
  }

  .pill {
    padding: 6px 10px;
    border-radius: 999px;
    font-size: 10px;
    font-weight: 800;
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }

  .pill.legacy {
    background: rgba(255, 140, 66, 0.14);
    color: var(--legacy);
  }

  .pill.modern {
    background: rgba(66, 217, 160, 0.14);
    color: var(--modern);
  }

  .card-copy,
  .info-card p,
  .version-row span,
  .mode span,
  .picker-btn span,
  .menu-item span {
    color: var(--text1);
  }

  .assist-list,
  .chip-row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .assist-list span,
  .chip {
    padding: 7px 10px;
    border-radius: 999px;
    background: rgba(77, 166, 255, 0.08);
    color: var(--accent);
    font-size: 11px;
    font-weight: 700;
  }

  .secondary,
  .picker-btn,
  .menu-item,
  .mode,
  .launch {
    font-family: 'Nunito', sans-serif;
  }

  .secondary {
    padding: 10px 12px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.02);
    color: var(--text0);
    cursor: pointer;
  }

  .quiet-support {
    width: fit-content;
    color: var(--text1);
    text-decoration: none;
    font-size: 12px;
    font-weight: 700;
  }

  .launch-grid {
    display: grid;
    grid-template-columns: 1.2fr 0.8fr;
    gap: 18px;
    min-height: 0;
  }

  .play-card,
  .info-card {
    padding: 22px;
  }

  .play-card {
    position: relative;
  }

  .section-head {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    margin-bottom: 18px;
  }

  h2,
  h3 {
    margin-top: 6px;
    font-size: 24px;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 10px;
    margin-bottom: 16px;
  }

  .instance-shell {
    border-radius: 18px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.02);
  }

  .instance-shell {
    padding: 14px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .instance-shell.compact {
    gap: 10px;
  }

  .instance-main,
  .instance-copy {
    display: flex;
    gap: 10px;
  }

  .instance-main {
    justify-content: space-between;
    align-items: center;
  }

  .instance-main.compact {
    align-items: flex-start;
  }

  .instance-copy {
    flex-direction: column;
  }

  .instance-summary {
    display: flex;
    flex-direction: column;
    gap: 4px;
    align-items: flex-end;
    color: var(--text2);
    font-size: 11px;
    white-space: nowrap;
  }

  .instance-manage {
    width: 100%;
    padding: 11px 14px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.03);
    color: var(--text0);
    cursor: pointer;
    font-family: 'Nunito', sans-serif;
    font-weight: 700;
  }

  .instance-copy strong {
    color: var(--text0);
  }

  .instance-copy span,
  .instance-meta {
    color: var(--text1);
  }

  .compact-stack {
    padding: 14px 16px;
    border-radius: 16px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.02);
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .compact-stack strong {
    color: var(--text0);
  }

  .compact-stack span {
    color: var(--text1);
    line-height: 1.5;
  }

  .instance-meta {
    font-size: 11px;
    white-space: nowrap;
  }

  .account-card,
  .device-flow {
    border-radius: 16px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.02);
  }

  .account-card {
    padding: 14px 16px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
  }

  .account-copy {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .account-copy strong,
  .device-flow strong {
    color: var(--text0);
  }

  .account-copy span,
  .device-flow span {
    color: var(--text1);
    line-height: 1.5;
  }

  .account-actions {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .mini {
    padding: 11px 14px;
    border: none;
    border-radius: 12px;
    background: rgba(77, 166, 255, 0.18);
    color: var(--text0);
    font-weight: 800;
    cursor: pointer;
    font-family: 'Nunito', sans-serif;
  }

  .mini.danger {
    background: rgba(255, 79, 109, 0.18);
  }

  .mini:disabled {
    opacity: 0.65;
    cursor: default;
  }

  .mini.primary {
    background: linear-gradient(180deg, rgba(77, 166, 255, 0.28), rgba(45, 139, 255, 0.18));
    border: 1px solid rgba(77, 166, 255, 0.22);
  }

  .device-flow {
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .field-label {
    font-size: 11px;
    font-weight: 800;
    text-transform: uppercase;
    letter-spacing: 0.12em;
    color: var(--text2);
  }

  .mode-row {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 10px;
  }

  .mode {
    padding: 14px;
    border-radius: 14px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.02);
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 5px;
    cursor: pointer;
    transition: transform 0.18s ease, border-color 0.18s ease, background 0.18s ease;
  }

  .mode.active {
    transform: translateY(-1px);
  }

  .mode.legacy.active {
    border-color: rgba(255, 140, 66, 0.45);
    background: rgba(255, 140, 66, 0.08);
  }

  .mode.modern.active {
    border-color: rgba(66, 217, 160, 0.45);
    background: rgba(66, 217, 160, 0.08);
  }

  .mode-title,
  .picker-btn strong,
  .menu-item strong,
  .version-row strong {
    font-size: 15px;
    color: var(--text0);
  }

  .picker {
    position: relative;
  }

  .picker-btn {
    width: 100%;
    padding: 14px;
    border-radius: 14px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.02);
    display: flex;
    justify-content: space-between;
    align-items: center;
    cursor: pointer;
  }

  .picker-btn div,
  .menu-item div {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 3px;
  }

  .chev {
    font-size: 20px;
    color: var(--text2);
    transition: transform 0.18s ease;
  }

  .chev.flip {
    transform: rotate(180deg);
  }

  .menu {
    position: absolute;
    top: calc(100% + 8px);
    left: 0;
    right: 0;
    z-index: 10;
    padding: 8px;
    border-radius: 16px;
    background: var(--bg2);
    border: 1px solid var(--border);
    box-shadow: 0 20px 40px rgba(0, 0, 0, 0.35);
  }

  .menu-item {
    width: 100%;
    padding: 12px;
    border: none;
    border-radius: 12px;
    background: transparent;
    display: flex;
    justify-content: space-between;
    align-items: center;
    cursor: pointer;
    text-align: left;
  }

  .menu-item:hover,
  .menu-item.selected {
    background: rgba(77, 166, 255, 0.1);
  }

  .tiny {
    padding: 4px 7px;
    border-radius: 999px;
    background: rgba(77, 166, 255, 0.14);
    color: var(--accent);
    font-size: 10px;
    font-weight: 800;
  }

  .java-bar {
    display: flex;
    gap: 10px;
    align-items: center;
    padding: 13px 14px;
    border-radius: 14px;
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid var(--border2);
    font-size: 12px;
    color: var(--text1);
  }

  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .dot.ok {
    background: var(--modern);
    box-shadow: 0 0 12px rgba(66, 217, 160, 0.5);
  }

  .dot.err {
    background: var(--danger);
  }

  .dot.pulse {
    background: #f0a020;
    animation: pulse 1s ease-in-out infinite;
  }

  .mono {
    font-family: 'JetBrains Mono', monospace;
    font-size: 11px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .launch {
    margin-top: 18px;
    width: 100%;
    padding: 16px;
    border: none;
    border-radius: 16px;
    font-size: 15px;
    font-weight: 800;
    color: white;
    cursor: pointer;
    display: flex;
    justify-content: center;
    align-items: center;
    gap: 10px;
  }

  .launch.legacy {
    background: linear-gradient(135deg, #b85c1f, #ff8c42);
    box-shadow: 0 14px 30px rgba(255, 140, 66, 0.22);
  }

  .launch.modern {
    background: linear-gradient(135deg, #1a8b62, #42d9a0);
    box-shadow: 0 14px 30px rgba(66, 217, 160, 0.22);
  }

  .launch.busy,
  .launch:disabled {
    opacity: 0.75;
    cursor: wait;
  }

  .auth-overlay {
    position: absolute;
    inset: 0;
    border-radius: 18px;
    background: rgba(10, 13, 18, 0.72);
    backdrop-filter: blur(8px);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 22px;
  }

  .auth-overlay-card {
    max-width: 480px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 18px;
    border-radius: 16px;
    border: 1px solid rgba(77, 166, 255, 0.2);
    background: rgba(20, 24, 32, 0.95);
  }

  .auth-overlay-card strong {
    color: var(--text0);
    line-height: 1.4;
  }

  .auth-overlay-card span {
    color: var(--text1);
    line-height: 1.5;
  }

  .auth-overlay-actions {
    margin-top: 8px;
    display: flex;
    gap: 10px;
    align-items: center;
  }

  .overlay-action {
    padding: 11px 14px;
    border: 1px solid var(--border);
    border-radius: 12px;
    background: rgba(255, 255, 255, 0.04);
    color: var(--text0);
    font-family: 'Nunito', sans-serif;
    font-weight: 800;
    cursor: pointer;
  }

  .overlay-action.primary {
    background: rgba(77, 166, 255, 0.18);
  }

  .overlay-action:disabled {
    opacity: 0.7;
    cursor: default;
  }

  .overlay-note {
    color: var(--text1);
    font-size: 13px;
    line-height: 1.5;
  }

  .spinner {
    width: 14px;
    height: 14px;
    border-radius: 50%;
    border: 2px solid rgba(255, 255, 255, 0.35);
    border-top-color: white;
    animation: spin 0.8s linear infinite;
  }

  .info-column {
    display: flex;
    flex-direction: column;
    gap: 18px;
  }

  .version-stack {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .version-row {
    padding: 12px 0;
    border-bottom: 1px solid var(--border2);
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .version-row:last-child {
    border-bottom: none;
    padding-bottom: 0;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  @keyframes pulse {
    0%,
    100% {
      opacity: 1;
    }

    50% {
      opacity: 0.35;
    }
  }

  @media (max-width: 980px) {
    .hero,
    .launch-grid {
      grid-template-columns: 1fr;
    }

    h1 {
      max-width: none;
      font-size: 32px;
    }

    .stats {
      grid-template-columns: 1fr;
    }

    .account-card,
    .account-actions {
      flex-direction: column;
      align-items: stretch;
    }

    .instance-main,
    .instance-summary {
      flex-direction: column;
      align-items: stretch;
    }

  }
</style>
