<script>
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import TitleBar from '$lib/components/TitleBar.svelte';
  import Sidebar from '$lib/components/Sidebar.svelte';
  import InstancesView from '$lib/components/InstancesView.svelte';
  import PvpView from '$lib/components/PvpView.svelte';
  import ModsView from '$lib/components/ModsView.svelte';
  import ConsoleView from '$lib/components/ConsoleView.svelte';
  import SettingsView from '$lib/components/SettingsView.svelte';
  import {
    currentView,
    notification,
    COMMUNITY_DISCORD_URL,
    loadVersion,
    detectJava,
    loadAccount,
    loadMicrosoftClientId,
    updateAuthRequirement,
    account,
    notify,
    clearMicrosoftDeviceAuth,
    microsoftDeviceAuth,
    launcherPreferences,
    finishSetupWizard,
    updateLauncherPreferences,
    acceptLauncherLicense,
    DEFAULT_VERSION_BY_MODE,
    selectedVersion,
  } from '$lib/stores/app.js';
  import { loadPvpProfile } from '$lib/stores/pvp.js';
  import { switchPvpMode } from '$lib/stores/pvp.js';
  import { applySetupToActiveInstance, loadInstances } from '$lib/stores/instances.js';

  let wizardMode = 'legacy';
  let wizardStarterPack = 'recommended';
  let wizardAutoInstallJava = true;
  let wizardAutoRepairMods = true;
  let licenseCheckbox = false;

  $: if ($launcherPreferences && !$launcherPreferences.setupComplete) {
    wizardMode = $launcherPreferences.preferredMode || 'legacy';
    wizardStarterPack = $launcherPreferences.starterPack || 'recommended';
    wizardAutoInstallJava = $launcherPreferences.autoInstallJava ?? true;
    wizardAutoRepairMods = $launcherPreferences.autoRepairMods ?? true;
  }

  onMount(() => {
    let unlistenSuccess = () => {};
    let unlistenError = () => {};

    (async () => {
      unlistenSuccess = await listen('ms-auth-success', (event) => {
        const payload = event.payload;
        account.set(payload.account);
        clearMicrosoftDeviceAuth();
        updateAuthRequirement(payload.account);
        notify(`Signed in as ${payload.username}`, 'success', 6000);
      });

      unlistenError = await listen('ms-auth-error', (event) => {
        const payload = event.payload;
        clearMicrosoftDeviceAuth();
        notify(`Microsoft sign-in failed: ${payload.message}`, 'error', 7000);
      });

      await loadVersion();
      await detectJava();
      loadMicrosoftClientId();
      const currentAccount = await loadAccount();
      if (updateAuthRequirement(currentAccount)) {
        currentView.set('home');
      }
      await loadPvpProfile();
      await loadInstances();
    })();

    return () => {
      unlistenSuccess();
      unlistenError();
    };
  });

  async function completeSetup() {
    await switchPvpMode(wizardMode);
    selectedVersion.set(DEFAULT_VERSION_BY_MODE[wizardMode] || DEFAULT_VERSION_BY_MODE.legacy);
    applySetupToActiveInstance({
      mode: wizardMode,
      starterPack: wizardStarterPack,
    });

    updateLauncherPreferences({
      enableCurseForge: false,
    });
    finishSetupWizard({
      preferredMode: wizardMode,
      starterPack: wizardStarterPack,
      autoInstallJava: wizardAutoInstallJava,
      autoRepairMods: wizardAutoRepairMods,
    });
  }

  function skipSetup() {
    selectedVersion.set(DEFAULT_VERSION_BY_MODE[wizardMode] || DEFAULT_VERSION_BY_MODE.legacy);
    applySetupToActiveInstance({
      mode: wizardMode,
      starterPack: 'manual',
    });
    finishSetupWizard({
      preferredMode: wizardMode,
      starterPack: 'manual',
      autoInstallJava: wizardAutoInstallJava,
      autoRepairMods: wizardAutoRepairMods,
    });
  }

  function agreeToLicense() {
    if (!licenseCheckbox) {
      notify('Please confirm the license agreement before using Vantage.', 'info', 3500);
      return;
    }

    acceptLauncherLicense();
    notify('License accepted. Welcome to Vantage.', 'success', 3500);
  }
</script>

<div class="shell">
  <TitleBar />
  <div class="body">
    <Sidebar />
    <main class="content">
      {#if $currentView === 'home'}      <InstancesView />
      {:else if $currentView === 'instances'}<InstancesView />
      {:else if $currentView === 'pvp'} <PvpView />
      {:else if $currentView === 'mods'}<ModsView />
      {:else if $currentView === 'console'}<ConsoleView />
      {:else if $currentView === 'settings'}<SettingsView />
      {/if}
    </main>
  </div>

  {#if $notification}
    <div class="toast {$notification.type}">
      {#if $notification.type === 'success'}✓{:else if $notification.type === 'error'}✕{:else}i{/if}
      &nbsp;{$notification.msg}
    </div>
  {/if}

  {#if $microsoftDeviceAuth}
    <div class="auth-modal-backdrop">
      <div class="auth-modal">
        <div class="auth-modal-kicker">Account</div>
        <h2>Minecraft Login</h2>
        <div class="auth-modal-badge">Authentication Required</div>
        <p>
          {$microsoftDeviceAuth.message || 'Finish signing in with Microsoft in the Vantage window. Once approved, Vantage will connect your Minecraft account automatically.'}
        </p>
        <div class="auth-modal-foot">
          Waiting for Microsoft login...
        </div>
      </div>
    </div>
  {/if}

  {#if !$launcherPreferences.licenseAccepted}
    <div class="setup-backdrop">
      <div class="setup-modal license-modal">
        <div class="setup-kicker">License Agreement</div>
        <h2>Agree before using Vantage</h2>
        <p class="setup-copy">
          Vantage is distributed under the GNU General Public License v3.0 for the source code in this repository. You
          need to accept that license before using this build.
        </p>

        <div class="license-panel">
          <strong>What you are agreeing to</strong>
          <ul class="license-list">
            <li>You may use, share, and modify this project, including commercially.</li>
            <li>If you distribute a modified build using code from this repository, you must disclose that source code.</li>
            <li>Your modified build must also remain under the GPL.</li>
            <li>The repository-specific notice in the shipped <code>LICENSE</code> file still applies.</li>
          </ul>
          <p class="license-footnote">
            The summary here is for convenience only. Please review the full <code>LICENSE</code> file included with the
            project for the formal terms.
          </p>
        </div>

        <label class="toggle-row license-toggle">
          <input bind:checked={licenseCheckbox} type="checkbox" />
          <div>
            <strong>I have read and agree to the Vantage GPL-3.0 license terms for this build.</strong>
            <small>This agreement is required before using the launcher.</small>
          </div>
        </label>

        <div class="setup-note license-note">
          <strong>Community</strong>
          <span><a href={COMMUNITY_DISCORD_URL} target="_blank" rel="noreferrer">Join the Vantage Discord</a> for tester updates and support.</span>
        </div>

        <div class="setup-actions">
          <button class="setup-btn primary" on:click={agreeToLicense}>I Agree</button>
        </div>
      </div>
    </div>
  {:else if !$launcherPreferences.setupComplete}
    <div class="setup-backdrop">
      <div class="setup-modal">
        <div class="setup-kicker">First Launch</div>
        <h2>Welcome to Vantage</h2>
        <p class="setup-copy">
          Let’s tune the launcher once so players don’t land in a blank, over-technical setup. You can change all of this later.
        </p>

        <div class="setup-grid">
          <div class="setup-section">
            <span>Default Combat Style</span>
            <div class="choice-row">
              <button class:selected={wizardMode === 'legacy'} class="choice" on:click={() => (wizardMode = 'legacy')}>Legacy</button>
              <button class:selected={wizardMode === 'modern'} class="choice" on:click={() => (wizardMode = 'modern')}>Modern</button>
            </div>
          </div>

          <div class="setup-section">
            <span>Starter Pack</span>
            <div class="stack-choices">
              <button class:selected={wizardStarterPack === 'recommended'} class="choice wide" on:click={() => (wizardStarterPack = 'recommended')}>
                Recommended stack
                <small>Great first-time PvP baseline for this combat mode.</small>
              </button>
              <button class:selected={wizardStarterPack === 'system'} class="choice wide" on:click={() => (wizardStarterPack = 'system')}>
                System preset
                <small>Use the full Vantage core pack for this mode.</small>
              </button>
              <button class:selected={wizardStarterPack === 'manual'} class="choice wide" on:click={() => (wizardStarterPack = 'manual')}>
                Blank canvas
                <small>Start clean and choose every mod yourself.</small>
              </button>
            </div>
          </div>

          <div class="setup-section">
            <span>Launcher Behavior</span>
            <label class="toggle-row">
              <input bind:checked={wizardAutoInstallJava} type="checkbox" />
              <div>
                <strong>Auto-manage Java</strong>
                <small>Install the right runtime automatically when a profile needs it.</small>
              </div>
            </label>
            <label class="toggle-row">
              <input bind:checked={wizardAutoRepairMods} type="checkbox" />
              <div>
                <strong>Repair missing support mods</strong>
                <small>Backfill required libraries before launch when Vantage can fix them safely.</small>
              </div>
            </label>
          </div>

          <div class="setup-note">
            <strong>Open-source and supportive by default.</strong>
            <span>Vantage stays configurable, avoids forced mods, and can later expose both Modrinth and CurseForge from the same launcher surface.</span>
          </div>
        </div>

        <div class="setup-actions">
          <button class="setup-btn ghost" on:click={skipSetup}>Skip for now</button>
          <button class="setup-btn primary" on:click={completeSetup}>Finish Setup</button>
        </div>
      </div>
    </div>
  {/if}
</div>

<style>
  @import url('https://fonts.googleapis.com/css2?family=Nunito:wght@400;600;700;800&family=JetBrains+Mono:wght@400;500&display=swap');

  :global(*) { box-sizing: border-box; margin: 0; padding: 0; }

  :global(:root) {
    /* LiquidLauncher-style palette — deep navy, electric blue accent */
    --bg0: #0e1117;
    --bg1: #141820;
    --bg2: #1a2030;
    --bg3: #202840;
    --accent: #4da6ff;
    --accent2: #2d8bff;
    --legacy: #ff8c42;
    --modern: #42d9a0;
    --danger: #ff4f6d;
    --text0: #e8eeff;
    --text1: #8fa3cc;
    --text2: #4a5c80;
    --border: rgba(77,166,255,0.1);
    --border2: rgba(77,166,255,0.06);
  }

  :global(html, body) { width: 100%; height: 100%; overflow: hidden; background: transparent; }
  :global(body) { font-family: 'Nunito', sans-serif; color: var(--text0); -webkit-font-smoothing: antialiased; }
  :global(#app) { width: 100%; height: 100%; }

  :global(::-webkit-scrollbar) { width: 5px; }
  :global(::-webkit-scrollbar-track) { background: var(--bg0); }
  :global(::-webkit-scrollbar-thumb) { background: var(--bg3); border-radius: 3px; }
  :global(::-webkit-scrollbar-thumb:hover) { background: rgba(77,166,255,0.3); }

  .shell {
    width: 100vw; height: 100vh;
    display: flex; flex-direction: column;
    background: var(--bg0);
    border-radius: 8px;
    overflow: hidden;
    border: 1px solid rgba(77,166,255,0.08);
  }

  .body { display: flex; flex: 1; overflow: hidden; }
  .content { flex: 1; overflow: hidden; }

  .toast {
    position: fixed; bottom: 18px; right: 18px;
    padding: 10px 16px; border-radius: 6px;
    font-family: 'Nunito', sans-serif; font-size: 13px; font-weight: 700;
    display: flex; align-items: center; z-index: 9999;
    animation: slideUp 0.25s ease; backdrop-filter: blur(8px);
  }
  .toast.success { background: rgba(66,217,160,0.15); border: 1px solid rgba(66,217,160,0.3); color: var(--modern); }
  .toast.error   { background: rgba(255,79,109,0.15);  border: 1px solid rgba(255,79,109,0.3);  color: var(--danger); }
  .toast.info    { background: rgba(77,166,255,0.12);  border: 1px solid rgba(77,166,255,0.25); color: var(--accent); }

  @keyframes slideUp { from { transform: translateY(8px); opacity: 0; } to { transform: translateY(0); opacity: 1; } }

  .auth-modal-backdrop {
    position: fixed;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    background: rgba(2, 6, 23, 0.58);
    backdrop-filter: blur(12px);
    z-index: 9000;
  }

  .auth-modal {
    width: min(480px, calc(100vw - 32px));
    padding: 24px;
    border-radius: 24px;
    border: 1px solid rgba(148, 163, 184, 0.18);
    background: #0f172a;
    box-shadow: 0 30px 80px rgba(0, 0, 0, 0.42);
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .auth-modal-kicker {
    font-size: 10px;
    font-weight: 800;
    letter-spacing: 0.16em;
    text-transform: uppercase;
    color: var(--text2);
  }

  .auth-modal h2 {
    font-size: 32px;
    line-height: 1.05;
  }

  .auth-modal p,
  .auth-modal-foot {
    color: var(--text1);
    line-height: 1.6;
  }

  .auth-modal-badge {
    width: fit-content;
    padding: 7px 12px;
    border-radius: 999px;
    background: rgba(127, 29, 29, 0.95);
    color: #fecaca;
    font-size: 10px;
    font-weight: 800;
    letter-spacing: 0.12em;
    text-transform: uppercase;
  }

  .auth-modal-foot {
    color: var(--accent);
    font-weight: 700;
  }

  .setup-backdrop {
    position: fixed;
    inset: 0;
    z-index: 9100;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 24px;
    background: rgba(2, 6, 23, 0.72);
    backdrop-filter: blur(18px);
  }

  .setup-modal {
    width: min(760px, calc(100vw - 32px));
    max-height: calc(100vh - 48px);
    overflow: auto;
    padding: 28px;
    border-radius: 28px;
    border: 1px solid rgba(148, 163, 184, 0.18);
    background:
      radial-gradient(circle at top right, rgba(66, 217, 160, 0.12), transparent 32%),
      radial-gradient(circle at top left, rgba(77, 166, 255, 0.16), transparent 26%),
      #0f172a;
    box-shadow: 0 30px 80px rgba(0, 0, 0, 0.45);
    display: flex;
    flex-direction: column;
    gap: 18px;
  }

  .license-modal {
    width: min(760px, calc(100vw - 32px));
  }

  .setup-kicker {
    font-size: 10px;
    font-weight: 800;
    letter-spacing: 0.16em;
    text-transform: uppercase;
    color: var(--accent);
  }

  .setup-modal h2 {
    font-size: 36px;
    line-height: 1.04;
  }

  .setup-copy,
  .setup-note span,
  .toggle-row small,
  .choice small {
    color: var(--text1);
    line-height: 1.6;
  }

  .license-panel {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 18px;
    border-radius: 20px;
    border: 1px solid rgba(148, 163, 184, 0.14);
    background: rgba(15, 23, 42, 0.82);
  }

  .license-list {
    padding-left: 18px;
    color: var(--text1);
    line-height: 1.7;
  }

  .license-footnote {
    color: var(--text2);
    font-size: 12px;
  }

  .setup-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 16px;
  }

  .setup-section,
  .setup-note {
    padding: 18px;
    border-radius: 20px;
    border: 1px solid rgba(148, 163, 184, 0.14);
    background: rgba(15, 23, 42, 0.82);
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .setup-note {
    grid-column: 1 / -1;
  }

  .setup-section > span,
  .setup-note strong {
    color: var(--text0);
    font-size: 12px;
    font-weight: 800;
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }

  .choice-row,
  .stack-choices,
  .setup-actions {
    display: flex;
    gap: 10px;
  }

  .stack-choices {
    flex-direction: column;
  }

  .choice,
  .setup-btn {
    border-radius: 14px;
    border: 1px solid rgba(148, 163, 184, 0.14);
    background: rgba(255, 255, 255, 0.03);
    color: var(--text0);
    font-family: 'Nunito', sans-serif;
    cursor: pointer;
  }

  .choice {
    padding: 14px;
    font-weight: 800;
    text-align: left;
  }

  .choice.wide {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .choice.selected {
    border-color: rgba(77, 166, 255, 0.3);
    background: rgba(77, 166, 255, 0.1);
  }

  .toggle-row {
    display: flex;
    gap: 12px;
    align-items: flex-start;
    padding: 12px 14px;
    border-radius: 16px;
    background: rgba(255, 255, 255, 0.03);
  }

  .toggle-row input {
    margin-top: 3px;
  }

  .license-toggle {
    margin-top: -4px;
  }

  .toggle-row strong {
    display: block;
    color: var(--text0);
    margin-bottom: 4px;
  }

  .setup-actions {
    justify-content: flex-end;
  }

  .setup-btn {
    padding: 12px 16px;
    font-weight: 800;
  }

  .setup-btn.primary {
    background: linear-gradient(180deg, rgba(77, 166, 255, 0.28), rgba(45, 139, 255, 0.18));
    border-color: rgba(77, 166, 255, 0.22);
  }

  .setup-btn.ghost {
    background: rgba(255, 255, 255, 0.03);
  }

  .license-note a {
    color: var(--accent);
    text-decoration: none;
  }

  @media (max-width: 820px) {
    .setup-grid {
      grid-template-columns: 1fr;
    }

    .choice-row,
    .setup-actions {
      flex-direction: column;
    }
  }
</style>
