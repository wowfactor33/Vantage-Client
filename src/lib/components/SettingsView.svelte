<script>
  import { invoke } from '@tauri-apps/api/core';
  import {
    javaPath,
    javaChecked,
    launcherVersion,
    COMMUNITY_DISCORD_URL,
    detectJava,
    notify,
    OFFICIAL_OWNERSHIP_NOTICE,
    account,
    microsoftDeviceAuth,
    logoutMicrosoftAccount,
    beginMicrosoftDeviceAuth,
    launcherPreferences,
    updateLauncherPreferences,
    launcherUpdate,
    checkForLauncherUpdates,
    installLauncherUpdate,
    serverProfiles,
    saveServerProfile,
    removeServerProfile,
    DEFAULT_SERVER_FEATURES,
    keybinds,
    updateKeybind,
    resetKeybinds,
    keybindConflicts,
  } from '$lib/stores/app.js';
  import { pvpMode, activePreset } from '$lib/stores/pvp.js';

  let installingManagedJava = false;
  let checkingLauncherUpdates = false;
  let installingLauncherUpdate = false;
  let supportUrlDraft = '';
  let serverAddressDraft = '';
  let serverFeatureDraft = { ...DEFAULT_SERVER_FEATURES };

  $: supportUrlDraft = $launcherPreferences.creatorSupportUrl || '';
  $: conflicts = keybindConflicts($keybinds);
  const KEYBIND_LABELS = {
    toggleCoordsHud: 'Toggle Coordinates HUD',
    placeWaypointPing: 'Place 3D Ping',
    cycleWaypointTarget: 'Cycle Waypoint Target',
    toggleWaypointCompass: 'Toggle Waypoint Compass',
    inventorySort: 'Inventory Sort',
    chestSort: 'Chest Sort',
  };

  async function refresh() {
    const found = await detectJava();

    if (found) {
      notify('Java runtime found.', 'success');
      return;
    }

    notify('Java not found. Install Temurin 17 or 21 for Vantage.', 'error', 5000);
  }

  async function installManagedJava() {
    if (installingManagedJava) {
      return;
    }

    installingManagedJava = true;

    try {
      const path = await invoke('install_managed_java');
      await detectJava();
      notify(`Managed Java installed at ${path}`, 'success', 6000);
    } catch (error) {
      notify(`Managed Java install failed: ${error}`, 'error', 6000);
    } finally {
      installingManagedJava = false;
    }
  }

  async function checkUpdates() {
    if (checkingLauncherUpdates || installingLauncherUpdate) {
      return;
    }

    checkingLauncherUpdates = true;
    try {
      const result = await checkForLauncherUpdates();
      notify(result?.status || 'Update check finished.', result?.available ? 'success' : 'info', 5000);
    } catch (error) {
      notify(`Update check failed: ${error}`, 'error', 6000);
    } finally {
      checkingLauncherUpdates = false;
    }
  }

  async function installUpdateNow() {
    if (installingLauncherUpdate || checkingLauncherUpdates) {
      return;
    }

    installingLauncherUpdate = true;
    try {
      const result = await installLauncherUpdate();
      notify(result?.status || 'Update installed. Restart Vantage to finish.', 'success', 7000);
    } catch (error) {
      notify(`Update install failed: ${error}`, 'error', 7000);
    } finally {
      installingLauncherUpdate = false;
    }
  }

  $: activeModeLabel = $pvpMode === 'legacy' ? 'Legacy PvP' : 'Modern PvP';
  async function logoutMicrosoft() {
    try {
      await logoutMicrosoftAccount();
      notify('Signed out. Vantage now requires Microsoft sign-in again before launching.', 'info', 5000);
    } catch (error) {
      notify(`Sign-out failed: ${error}`, 'error', 6000);
    }
  }

  async function authenticateMicrosoft() {
    if ($microsoftDeviceAuth) {
      return;
    }

    try {
      const flow = await invoke('initiate_ms_auth', { clientId: '' });
      beginMicrosoftDeviceAuth(flow);
      notify('Microsoft sign-in started. Finish the secure Vantage sign-in window to continue.', 'info', 7000);
    } catch (error) {
      notify(`Microsoft sign-in failed: ${error}`, 'error', 7000);
    }
  }

  function togglePreference(key) {
    updateLauncherPreferences({
      [key]: !$launcherPreferences[key],
    });
  }

  function saveSupportUrl() {
    updateLauncherPreferences({
      creatorSupportUrl: supportUrlDraft.trim(),
    });
    notify(supportUrlDraft.trim() ? 'Support link saved.' : 'Support link cleared.', 'success');
  }

  function toggleServerDraft(key) {
    serverFeatureDraft = {
      ...serverFeatureDraft,
      [key]: !serverFeatureDraft[key],
    };
  }

  function saveServerRules() {
    const saved = saveServerProfile({
      address: serverAddressDraft,
      features: serverFeatureDraft,
    });

    if (!saved) {
      notify('Enter a server address first.', 'info');
      return;
    }

    notify(`Saved rules for ${saved.address}`, 'success');
    serverAddressDraft = '';
    serverFeatureDraft = { ...DEFAULT_SERVER_FEATURES };
  }

  function deleteServerRules(address) {
    removeServerProfile(address);
    notify(`Removed rules for ${address}`, 'info');
  }

</script>

<div class="settings-view">
  <section class="hero-card">
    <div>
      <div class="eyebrow">Vantage Settings</div>
      <h1>Launcher health, runtime checks, and your current PvP profile.</h1>
      <p>These are the pieces that matter most before queueing into matches.</p>
    </div>

    <div class="status-grid">
      <div class="status-card">
        <span>Mode</span>
        <strong>{activeModeLabel}</strong>
      </div>
      <div class="status-card">
        <span>Preset</span>
        <strong>{$activePreset?.name || 'Starter Pack'}</strong>
      </div>
      <div class="status-card">
        <span>Version</span>
        <strong>v{$launcherVersion}</strong>
      </div>
    </div>
  </section>

  <section class="panel">
    <div class="section-kicker account-kicker">Account</div>
    <div class="auth-shell">
      <div class="auth-copy">
        <div class="auth-pill {$account && !$account.manualCheckDue ? 'ok' : 'err'}">
          {$account && !$account.manualCheckDue ? 'AUTHENTICATED' : 'AUTHENTICATION REQUIRED'}
        </div>
        <h2>Minecraft Login</h2>
        <div class="path {$account && !$account.manualCheckDue ? 'ok' : 'err'}">
          {$account ? `${$account.username} · ${$account.accountType === 'microsoft' ? 'Microsoft account' : $account.accountType}` : 'No Microsoft account connected'}
        </div>
        <p class="hint">
          Sign in with Microsoft once and Vantage will use that account automatically for Minecraft.
        </p>
        {#if $microsoftDeviceAuth}
          <div class="auth-status">Waiting for Microsoft approval...</div>
          <div class="hint">
            Your secure Microsoft sign-in window is open. Finish the login there and Vantage will finish automatically.
          </div>
        {/if}
      </div>

      <div class="auth-actions">
        {#if !$account || $account.manualCheckDue}
          <button class="action primary" on:click={authenticateMicrosoft} disabled={!!$microsoftDeviceAuth}>
            {$microsoftDeviceAuth ? 'Waiting...' : 'Sign In with Microsoft'}
          </button>
        {/if}
        {#if $account}
          <button class="action secondary" on:click={logoutMicrosoft}>Sign Out</button>
        {/if}
      </div>
    </div>
  </section>

  <section class="panel">
    <div class="section-kicker">Runtime</div>
    <div class="runtime-row">
      <div>
        <h2>Java Runtime</h2>
        <div class="path {$javaPath ? 'ok' : 'err'}">
          {$javaPath || ($javaChecked ? 'Not found' : 'Detecting...')}
        </div>
        <p class="hint">Vantage recommends Temurin 21 and needs Java 17 or later for modern Fabric-based PvP packs.</p>
      </div>

      <div class="action-group">
        <button class="action" on:click={refresh}>Refresh Runtime</button>
        <button class="action secondary" on:click={installManagedJava} disabled={installingManagedJava}>
          {installingManagedJava ? 'Installing Managed Java...' : 'Install Managed Java'}
        </button>
      </div>
    </div>

    {#if !$javaPath && $javaChecked}
      <div class="warning">
        Java was not detected. Install <strong>Eclipse Temurin 21</strong> or another <strong>Java 17+</strong> runtime from
        <a href="https://adoptium.net" target="_blank" class="link">adoptium.net</a>, then click Refresh Runtime.
      </div>
    {/if}

    <div class="hint">
      Vantage can now auto-install a managed Java 21 runtime for modern profiles when launch needs one.
    </div>
  </section>

  <section class="panel">
    <div class="section-kicker">Updates</div>
    <div class="runtime-row">
      <div>
        <h2>Launcher Updates</h2>
        <div class="path {$launcherUpdate.available ? 'ok' : ($launcherUpdate.configured ? 'ok' : 'err')}">
          {$launcherUpdate.available
            ? `Update available: ${$launcherUpdate.version}`
            : ($launcherUpdate.currentVersion
              ? `Current version: v${$launcherUpdate.currentVersion}`
              : 'Update status not checked yet')}
        </div>
        <p class="hint">
          {$launcherUpdate.status}
        </p>
        {#if $launcherUpdate.date}
          <div class="hint">Published: {$launcherUpdate.date}</div>
        {/if}
        {#if $launcherUpdate.body}
          <div class="warning update-notes">{$launcherUpdate.body}</div>
        {/if}
      </div>

      <div class="action-group">
        <button class="action" on:click={checkUpdates} disabled={checkingLauncherUpdates || installingLauncherUpdate}>
          {checkingLauncherUpdates ? 'Checking...' : 'Check for Updates'}
        </button>
        <button
          class="action secondary"
          on:click={installUpdateNow}
          disabled={!$launcherUpdate.available || checkingLauncherUpdates || installingLauncherUpdate}
        >
          {installingLauncherUpdate ? 'Installing Update...' : 'Install Update'}
        </button>
      </div>
    </div>
  </section>

  <section class="grid">
    <article class="panel">
      <div class="section-kicker">Launcher Defaults</div>
      <h2>PvP-first priorities</h2>
      <ul>
        <li>Balanced around FPS, low-latency feel, and clean combat HUD choices.</li>
        <li>Legacy presets now rely on ViaFabricPlus bridge compatibility instead of separate true-legacy runtime support.</li>
        <li>Modern presets target 1.21.11 first, then lean on ViaFabricPlus when a slightly older client is the smarter fit.</li>
      </ul>
    </article>

    <article class="panel">
      <div class="section-kicker">About</div>
      <h2>Vantage Client</h2>
      <p>
        A Minecraft launcher specialized for PvP players who bounce between legacy and modern combat without wanting a
        bloated all-purpose client.
      </p>
      <div class="about-meta">Tauri + Svelte + Rust</div>
    </article>
  </section>

  <section class="panel">
    <div class="section-kicker">Commercial / UX</div>
    <h2>Launcher Configuration</h2>
    <div class="prefs-grid">
      <button class="pref-card" on:click={() => togglePreference('autoInstallJava')}>
        <strong>Managed Java</strong>
        <span>{$launcherPreferences.autoInstallJava ? 'Auto-install is enabled for supported profiles.' : 'Manual Java management only.'}</span>
      </button>
      <button class="pref-card" on:click={() => togglePreference('autoRepairMods')}>
        <strong>Mod Repair</strong>
        <span>{$launcherPreferences.autoRepairMods ? 'Vantage can repair missing support mods before launch.' : 'Vantage will leave mod repair fully manual.'}</span>
      </button>
      <button class="pref-card" on:click={() => togglePreference('enableModrinth')}>
        <strong>Modrinth Source</strong>
        <span>{$launcherPreferences.enableModrinth ? 'Enabled for in-launcher installs.' : 'Disabled from the browser surface.'}</span>
      </button>
      <button class="pref-card" on:click={() => togglePreference('enableCurseForge')}>
        <strong>CurseForge Surface</strong>
        <span>{$launcherPreferences.enableCurseForge ? 'Launcher UI is ready for CurseForge integration.' : 'Shown as setup-pending until API integration is wired.'}</span>
      </button>
    </div>

    <div class="prefs-grid nav-grid">
      <button class="pref-card" on:click={() => togglePreference('compactHudLayout')}>
        <strong>Compact HUD Layout</strong>
        <span>{$launcherPreferences.compactHudLayout ? 'Keep coords and waypoint helpers lean instead of screen-covering.' : 'Allow a roomier HUD layout later.'}</span>
      </button>
      <button class="pref-card" on:click={() => togglePreference('showWaypointDistance')}>
        <strong>Waypoint Distance</strong>
        <span>{$launcherPreferences.showWaypointDistance ? 'Show live distance under pings and waypoints.' : 'Hide distance readouts by default.'}</span>
      </button>
      <button class="pref-card" on:click={() => togglePreference('showWaypointVerticalCue')}>
        <strong>Vertical Cue</strong>
        <span>{$launcherPreferences.showWaypointVerticalCue ? 'Show above / below hints for 3D pings.' : 'Keep 3D pings flat for a cleaner HUD.'}</span>
      </button>
      <button class="pref-card" on:click={() => togglePreference('showCompassRing')}>
        <strong>Compass Ring</strong>
        <span>{$launcherPreferences.showCompassRing ? 'Use a compass-style heading helper around pings and saved waypoints.' : 'Keep only the direct arrow helper.'}</span>
      </button>
    </div>

    <div class="support-box">
      <div>
        <div class="section-kicker">Support Link</div>
        <h3>Quiet community support</h3>
        <p>Keep Vantage open-source and non-intrusive by using a small Ko-fi or project support link instead of aggressive upsells.</p>
      </div>
      <div class="support-actions">
        <input bind:value={supportUrlDraft} placeholder="https://ko-fi.com/your-vantage-page" />
        <button class="action" on:click={saveSupportUrl}>Save Support Link</button>
        <a href={COMMUNITY_DISCORD_URL} target="_blank" rel="noreferrer" class="link-pill">Join Discord</a>
        {#if $launcherPreferences.creatorSupportUrl}
          <a href={$launcherPreferences.creatorSupportUrl} target="_blank" class="link-pill">Open Support Link</a>
        {/if}
      </div>
    </div>
  </section>

  <section class="grid">
    <article class="panel">
      <div class="section-kicker">Per-Server Safety</div>
      <h2>Server Rules</h2>
      <p>Risky helpers stay off by default. Safe HUD features can stay lightweight and visible without covering the screen.</p>

      <div class="server-rule-builder">
        <input bind:value={serverAddressDraft} placeholder="play.example.net" />
        <button class="action" on:click={saveServerRules}>Save Server Rules</button>
      </div>

      <div class="toggle-list">
        <button class="pref-card" on:click={() => toggleServerDraft('instanceMods')}>
          <strong>Instance Mods</strong>
          <span>{serverFeatureDraft.instanceMods ? 'Allow this server to use the instance mod stack.' : 'Treat this server as a clean-profile target.'}</span>
        </button>
        <button class="pref-card" on:click={() => toggleServerDraft('coordsHud')}>
          <strong>Coordinates HUD</strong>
          <span>{serverFeatureDraft.coordsHud ? 'On by default for this server.' : 'Off for this server.'}</span>
        </button>
        <button class="pref-card" on:click={() => toggleServerDraft('waypointCompass')}>
          <strong>Waypoint Compass</strong>
          <span>{serverFeatureDraft.waypointCompass ? 'Shows compass heading toward saved waypoints.' : 'Disabled for this server.'}</span>
        </button>
        <button class="pref-card" on:click={() => toggleServerDraft('pingArrow3d')}>
          <strong>3D Ping Arrow</strong>
          <span>{serverFeatureDraft.pingArrow3d ? 'Shows arrow, distance, and vertical hint.' : 'Disabled for this server.'}</span>
        </button>
        <button class="pref-card" on:click={() => toggleServerDraft('inventorySort')}>
          <strong>Inventory Sort</strong>
          <span>{serverFeatureDraft.inventorySort ? 'Enabled manually for this server.' : 'Off by default to stay safer on servers.'}</span>
        </button>
        <button class="pref-card" on:click={() => toggleServerDraft('chestSort')}>
          <strong>Chest Sort</strong>
          <span>{serverFeatureDraft.chestSort ? 'Enabled manually for this server.' : 'Off by default to avoid suspicious automation.'}</span>
        </button>
      </div>

      {#if $serverProfiles.length}
        <div class="server-profile-list">
          {#each $serverProfiles as profile}
            <div class="server-profile-card">
              <div>
                <strong>{profile.address}</strong>
                <span>
                  Mods {profile.instanceMods ? 'On' : 'Off'} · Coords {profile.coordsHud ? 'On' : 'Off'} · Ping {profile.pingArrow3d ? 'On' : 'Off'} · Inventory {profile.inventorySort ? 'On' : 'Off'} · Chest {profile.chestSort ? 'On' : 'Off'}
                </span>
              </div>
              <button class="ghost-action" on:click={() => deleteServerRules(profile.address)}>Remove</button>
            </div>
          {/each}
        </div>
      {/if}
    </article>

    <article class="panel">
      <div class="section-kicker">Controls</div>
      <h2>Keybind Sorter</h2>
      <p>Keep navigation and utility binds compact, readable, and conflict-free.</p>

      <div class="keybind-grid">
        {#each Object.entries(KEYBIND_LABELS) as [action, label]}
          <label class="keybind-row">
            <span>{label}</span>
            <input value={$keybinds[action]} on:input={(event) => updateKeybind(action, event.currentTarget.value)} placeholder="Unbound" />
          </label>
        {/each}
      </div>

      {#if conflicts.length}
        <div class="warning">
          {#each conflicts as conflict}
            <div><strong>{conflict.key}</strong> is shared by {conflict.actions.map((action) => KEYBIND_LABELS[action]).join(', ')}.</div>
          {/each}
        </div>
      {:else}
        <div class="hint">No overlapping Vantage utility keybinds detected.</div>
      {/if}

      <div class="support-actions compact">
        <button class="action secondary" on:click={resetKeybinds}>Reset Vantage Utility Keys</button>
      </div>
    </article>
  </section>

  <section class="panel">
    <div class="section-kicker">Ownership / Commercial</div>
    <h2>{OFFICIAL_OWNERSHIP_NOTICE.title}</h2>
    <p>{OFFICIAL_OWNERSHIP_NOTICE.summary}</p>
    <div class="link-row">
      {#each OFFICIAL_OWNERSHIP_NOTICE.links as link}
        <a href={link.url} target="_blank" class="link-pill">{link.label}</a>
      {/each}
    </div>
    <div class="warning via-note">
      ViaFabricPlus can reduce restarts by letting one supported client talk to many server versions, but automatic
      join-time protocol switching is still limited by ViaFabricPlus and the rest of the installed mod stack. The
      launcher can install it and prefer compatible versions; it cannot honestly guarantee every server jump will be
      restart-free.
    </div>
  </section>
</div>

<style>
  .settings-view {
    height: 100%;
    overflow-y: auto;
    padding: 24px;
    display: flex;
    flex-direction: column;
    gap: 18px;
    background:
      radial-gradient(circle at top left, rgba(77, 166, 255, 0.07), transparent 24%),
      linear-gradient(180deg, rgba(14, 17, 23, 1), rgba(20, 24, 32, 1));
  }

  .hero-card,
  .panel,
  .status-card {
    background: rgba(20, 24, 32, 0.92);
    border: 1px solid var(--border);
    border-radius: 18px;
  }

  .hero-card,
  .panel {
    padding: 22px;
  }

  .hero-card {
    display: flex;
    justify-content: space-between;
    gap: 18px;
    align-items: flex-start;
  }

  .eyebrow,
  .section-kicker {
    font-size: 10px;
    font-weight: 800;
    letter-spacing: 0.16em;
    text-transform: uppercase;
    color: var(--text2);
  }

  .account-kicker {
    margin-bottom: 12px;
  }

  h1,
  h2,
  strong {
    color: var(--text0);
  }

  h1 {
    margin: 10px 0;
    font-size: 34px;
    line-height: 1.08;
    max-width: 17ch;
  }

  p,
  li,
  .hint,
  .about-meta,
  .path {
    color: var(--text1);
    line-height: 1.6;
  }

  .status-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(130px, 1fr));
    gap: 10px;
  }

  .status-card {
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .status-card span {
    color: var(--text2);
    font-size: 11px;
    letter-spacing: 0.1em;
    text-transform: uppercase;
  }

  .runtime-row {
    display: flex;
    justify-content: space-between;
    gap: 18px;
    align-items: flex-start;
  }

  .auth-shell {
    display: flex;
    flex-direction: column;
    gap: 18px;
    align-items: stretch;
    padding: 22px;
    border-radius: 24px;
    border: 1px solid rgba(148, 163, 184, 0.18);
    background: #0f172a;
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.02);
  }

  .auth-copy {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .auth-actions {
    display: flex;
    gap: 10px;
    flex-wrap: wrap;
    justify-content: flex-start;
    align-items: center;
  }

  .auth-pill {
    width: fit-content;
    padding: 7px 12px;
    border-radius: 999px;
    font-size: 10px;
    font-weight: 800;
    letter-spacing: 0.12em;
    text-transform: uppercase;
  }

  .auth-pill.ok {
    background: rgba(22, 163, 74, 0.18);
    color: #86efac;
  }

  .auth-pill.err {
    background: rgba(127, 29, 29, 0.95);
    color: #fecaca;
  }

  .auth-status {
    color: var(--accent);
    font-weight: 700;
  }

  .action-group {
    display: flex;
    gap: 10px;
    flex-wrap: wrap;
    justify-content: flex-end;
  }

  .path {
    margin: 8px 0 6px;
    font-family: 'JetBrains Mono', monospace;
    font-size: 11px;
    word-break: break-all;
  }

  .path.ok {
    color: var(--modern);
  }

  .path.err {
    color: var(--danger);
  }

  .action {
    padding: 11px 16px;
    border-radius: 14px;
    border: 1px solid rgba(148, 163, 184, 0.14);
    background: rgba(255, 255, 255, 0.03);
    color: var(--text0);
    cursor: pointer;
    font-family: 'Nunito', sans-serif;
    font-weight: 700;
  }

  .action.secondary {
    background: rgba(30, 41, 59, 0.88);
  }

  .action.primary {
    background: linear-gradient(180deg, rgba(77, 166, 255, 0.28), rgba(45, 139, 255, 0.18));
    border-color: rgba(77, 166, 255, 0.22);
  }

  .warning {
    margin-top: 16px;
    padding: 14px;
    border-radius: 14px;
    border: 1px solid rgba(240, 150, 20, 0.25);
    background: rgba(240, 150, 20, 0.08);
    color: rgba(255, 210, 130, 0.95);
    line-height: 1.55;
  }

  .link {
    color: var(--accent);
    text-decoration: none;
  }

  .link-row {
    margin-top: 14px;
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
  }

  .prefs-grid {
    margin-top: 16px;
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 12px;
  }

  .nav-grid {
    margin-top: 12px;
  }

  .pref-card,
  .support-box {
    padding: 16px;
    border-radius: 16px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.02);
  }

  .pref-card {
    text-align: left;
    cursor: pointer;
    font-family: 'Nunito', sans-serif;
  }

  .pref-card strong,
  .support-box h3 {
    display: block;
    color: var(--text0);
    margin-bottom: 6px;
  }

  .pref-card span {
    color: var(--text1);
    line-height: 1.55;
  }

  .support-box {
    margin-top: 16px;
    display: flex;
    justify-content: space-between;
    gap: 16px;
    align-items: flex-end;
  }

  .support-actions {
    display: flex;
    gap: 10px;
    align-items: center;
    flex-wrap: wrap;
    justify-content: flex-end;
  }

  .support-actions.compact {
    margin-top: 14px;
    justify-content: flex-start;
  }

  .server-rule-builder,
  .server-profile-card,
  .keybind-row {
    display: flex;
    gap: 10px;
    align-items: center;
  }

  .server-rule-builder {
    margin-top: 16px;
  }

  .server-rule-builder input,
  .keybind-row input {
    padding: 11px 14px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.02);
    color: var(--text0);
    outline: none;
    font-family: 'JetBrains Mono', monospace;
    font-size: 12px;
  }

  .server-rule-builder input {
    flex: 1;
  }

  .toggle-list,
  .server-profile-list,
  .keybind-grid {
    margin-top: 16px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .server-profile-card,
  .keybind-row {
    padding: 14px 16px;
    border-radius: 16px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.02);
  }

  .server-profile-card {
    justify-content: space-between;
    align-items: flex-start;
  }

  .server-profile-card strong,
  .keybind-row span {
    color: var(--text0);
    display: block;
  }

  .server-profile-card span {
    color: var(--text1);
    line-height: 1.5;
  }

  .ghost-action {
    padding: 9px 12px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.02);
    color: var(--text0);
    font-family: 'Nunito', sans-serif;
    font-weight: 700;
    cursor: pointer;
  }

  .keybind-row {
    justify-content: space-between;
  }

  .keybind-row input {
    width: 130px;
    text-align: center;
  }

  .support-actions input {
    min-width: 320px;
    padding: 11px 14px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.02);
    color: var(--text0);
    outline: none;
    font-family: 'JetBrains Mono', monospace;
    font-size: 12px;
  }

  .link-pill {
    padding: 9px 12px;
    border-radius: 999px;
    background: rgba(77, 166, 255, 0.08);
    color: var(--accent);
    text-decoration: none;
    font-size: 12px;
    font-weight: 700;
  }

  .via-note {
    margin-top: 16px;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 18px;
  }

  ul {
    margin: 14px 0 0;
    padding-left: 18px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .about-meta {
    margin-top: 14px;
    font-family: 'JetBrains Mono', monospace;
    font-size: 11px;
  }

  @media (max-width: 980px) {
    .hero-card,
    .runtime-row,
    .grid {
      grid-template-columns: 1fr;
      flex-direction: column;
    }

    .auth-shell {
      flex-direction: column;
      align-items: stretch;
    }

    .auth-actions {
      justify-content: flex-start;
    }

    .prefs-grid {
      grid-template-columns: 1fr;
    }

    .support-box,
    .support-actions {
      flex-direction: column;
      align-items: stretch;
    }

    .server-rule-builder,
    .server-profile-card,
    .keybind-row {
      flex-direction: column;
      align-items: stretch;
    }

    .support-actions input {
      min-width: 0;
      width: 100%;
    }

    .status-grid {
      width: 100%;
      grid-template-columns: 1fr;
    }

    h1 {
      max-width: none;
      font-size: 30px;
    }

  }
</style>
