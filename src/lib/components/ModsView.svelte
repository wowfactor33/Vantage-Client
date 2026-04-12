<script>
  import { writeText } from '@tauri-apps/plugin-clipboard-manager';
  import { MOD_PACKS, enabledMods, enableAll } from '$lib/stores/mods.js';
  import {
    COMMUNITY_DISCORD_URL,
    currentView,
    customModPresets,
    importCustomModPreset,
    removeCustomModPreset,
    saveCustomModPreset,
    notify,
  } from '$lib/stores/app.js';
  import { activeInstance } from '$lib/stores/instances.js';
  import { activePreset, pvpMode } from '$lib/stores/pvp.js';

  let presetName = '';
  let presetImportCode = '';

  $: modePacks = Object.values(MOD_PACKS).filter((pack) => pack.mode === $pvpMode);
  $: modeCustomPresets = $customModPresets.filter((preset) => preset.mode === $pvpMode);
  $: activeInstanceName = $activeInstance?.name || 'No instance selected';
  $: selectedCount = $enabledMods.size;

  function applyPack(pack) {
    enableAll(pack.modIds || []);
    notify(`Applied ${pack.name} to ${activeInstanceName}.`, 'success', 3500);
  }

  function savePreset() {
    const name = presetName.trim();
    if (!name) {
      notify('Name your preset before saving it.', 'info');
      return;
    }

    const preset = saveCustomModPreset({
      name,
      mode: $pvpMode,
      modIds: [...$enabledMods],
    });

    presetName = '';
    notify(`Saved ${preset.name} from ${activeInstanceName}. Share code ready.`, 'success', 3500);
  }

  function applyCustomPreset(preset) {
    enableAll(preset.modIds || []);
    notify(`Merged ${preset.name} into ${activeInstanceName}.`, 'success', 3500);
  }

  function deletePreset(preset) {
    removeCustomModPreset(preset.id);
    notify(`Removed ${preset.name}.`, 'info', 2500);
  }

  async function copyPresetCode(preset) {
    try {
      await writeText(preset.shareCode);
      notify(`Copied ${preset.name} share code.`, 'success', 2500);
    } catch (_) {
      notify('Could not copy the preset code right now.', 'error', 3000);
    }
  }

  function importPreset() {
    try {
      const preset = importCustomModPreset(presetImportCode);
      presetImportCode = '';
      notify(`Imported ${preset.name}.`, 'success', 3500);
    } catch (error) {
      notify(error?.message || `Could not import that preset code.`, 'error', 4000);
    }
  }
</script>

{#if $currentView === 'mods'}
  <div class="mods-view">
    <section class="hero">
      <div>
        <div class="mini-label">Preset Lab</div>
        <h1>Save and reuse mod presets.</h1>
        <p>
          Search and install mods from inside each instance. This screen is for system defaults, your saved stacks, and shareable preset codes.
        </p>
      </div>

      <div class="hero-meta">
        <div class="meta-card">
          <span>Active Instance</span>
          <strong>{activeInstanceName}</strong>
        </div>
        <div class="meta-card">
          <span>Queued Mods</span>
          <strong>{selectedCount}</strong>
        </div>
        <div class="meta-card">
          <span>Combat Preset</span>
          <strong>{$activePreset?.name || 'Starter'}</strong>
        </div>
      </div>
    </section>

    <section class="return-panel">
      <div>
        <div class="mini-label">Instance-first flow</div>
        <strong>Add other mods from the selected instance page.</strong>
        <small>Vantage now keeps provider search and direct installs inside each instance so profiles stay self-contained.</small>
      </div>
      <div class="return-actions">
        <a class="ghost link-button" href={COMMUNITY_DISCORD_URL} target="_blank" rel="noreferrer">Join Discord</a>
        <button class="primary" on:click={() => currentView.set('home')}>Back to Instances</button>
      </div>
    </section>

    <section class="preset-lab">
      <div class="preset-copy">
        <div class="mini-label">Save Current Stack</div>
        <strong>Turn the active queue into a reusable preset.</strong>
        <small>Each saved preset now gets an alphanumeric share code that other Vantage users can import directly.</small>
      </div>

      <div class="preset-actions">
        <input bind:value={presetName} placeholder="Save current queue as a custom preset" />
        <button class="primary" on:click={savePreset}>Save Preset</button>
      </div>
    </section>

    <section class="preset-lab import-lab">
      <div class="preset-copy">
        <div class="mini-label">Import Shared Preset</div>
        <strong>Paste a Vantage preset code to pull in someone else&apos;s stack.</strong>
        <small>The code stays alphanumeric so it is easy to share in Discord, notes, and tester chats.</small>
      </div>

      <div class="preset-actions">
        <input bind:value={presetImportCode} placeholder="Paste a shared Vantage preset code" />
        <button class="primary" on:click={importPreset}>Import Code</button>
      </div>
    </section>

    <section class="grid">
      <div class="panel">
        <div class="panel-head">
          <div>
            <div class="mini-label">System Presets</div>
            <h2>{$pvpMode === 'modern' ? 'Modern' : 'Legacy'} defaults</h2>
          </div>
        </div>

        <div class="stack">
          {#each modePacks as pack}
            <article class="preset-card">
              <div>
                <strong>{pack.name}</strong>
                <p>{pack.desc}</p>
                <small>{pack.modIds.length} default mods</small>
              </div>
              <button class="ghost" on:click={() => applyPack(pack)}>Apply</button>
            </article>
          {/each}
        </div>
      </div>

      <div class="panel">
        <div class="panel-head">
          <div>
            <div class="mini-label">User Presets</div>
            <h2>Saved by you</h2>
          </div>
        </div>

        {#if modeCustomPresets.length}
          <div class="stack">
            {#each modeCustomPresets as preset}
              <article class="preset-card">
                <div>
                  <strong>{preset.name}</strong>
                  <p>Reusable {$pvpMode} stack from your own instance setup.</p>
                  <small>{preset.modIds.length} mods</small>
                  <small>Share ID: {preset.shareSeed}</small>
                  <code class="share-code">{preset.shareCode}</code>
                </div>
                <div class="preset-actions-inline">
                  <button class="ghost" on:click={() => applyCustomPreset(preset)}>Apply</button>
                  <button class="ghost" on:click={() => copyPresetCode(preset)}>Copy Code</button>
                  <button class="ghost danger" on:click={() => deletePreset(preset)}>Delete</button>
                </div>
              </article>
            {/each}
          </div>
        {:else}
          <div class="empty">
            <strong>No custom presets yet.</strong>
            <span>Build an instance stack, then save it here for reuse.</span>
          </div>
        {/if}
      </div>
    </section>
  </div>
{/if}

<style>
  .mods-view {
    height: 100%;
    overflow-y: auto;
    padding: 24px;
    display: flex;
    flex-direction: column;
    gap: 18px;
    background:
      radial-gradient(circle at top center, rgba(77, 166, 255, 0.08), transparent 24%),
      linear-gradient(180deg, rgba(14, 17, 23, 1), rgba(20, 24, 32, 1));
  }

  .hero,
  .return-panel,
  .preset-lab,
  .panel,
  .meta-card {
    background: rgba(20, 24, 32, 0.92);
    border: 1px solid var(--border);
    border-radius: 18px;
  }

  .hero,
  .return-panel,
  .preset-lab,
  .panel-head {
    display: flex;
    justify-content: space-between;
    gap: 18px;
    align-items: center;
  }

  .hero {
    padding: 24px;
    align-items: flex-start;
  }

  .hero h1,
  .panel h2 {
    margin: 8px 0;
    color: var(--text0);
  }

  .hero h1 {
    font-size: 34px;
    line-height: 1.08;
  }

  .hero p,
  .return-panel small,
  .preset-copy small,
  .preset-card p,
  .empty span {
    color: var(--text1);
    line-height: 1.55;
  }

  .mini-label {
    font-size: 10px;
    font-weight: 800;
    letter-spacing: 0.16em;
    text-transform: uppercase;
    color: var(--text2);
  }

  .hero-meta {
    display: grid;
    grid-template-columns: repeat(3, minmax(120px, 1fr));
    gap: 10px;
    min-width: min(420px, 100%);
  }

  .meta-card {
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .meta-card span,
  .preset-card small {
    color: var(--text2);
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.1em;
  }

  .meta-card strong,
  .return-panel strong,
  .preset-copy strong,
  .preset-card strong,
  .empty strong {
    color: var(--text0);
  }

  .return-panel,
  .preset-lab,
  .panel {
    padding: 18px;
  }

  .return-panel,
  .preset-lab {
    align-items: center;
  }

  .preset-copy,
  .stack,
  .empty {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .return-actions {
    display: flex;
    gap: 10px;
    flex-wrap: wrap;
    align-items: center;
  }

  .preset-actions {
    display: flex;
    gap: 10px;
    align-items: center;
    min-width: min(460px, 100%);
  }

  .preset-actions input {
    flex: 1;
    padding: 12px 14px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.02);
    color: var(--text0);
    outline: none;
    font-family: 'JetBrains Mono', monospace;
    font-size: 12px;
  }

  .import-lab input {
    text-transform: uppercase;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 18px;
  }

  .panel {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .preset-card {
    padding: 16px;
    border-radius: 16px;
    border: 1px solid var(--border2);
    background: rgba(255, 255, 255, 0.02);
    display: flex;
    justify-content: space-between;
    gap: 14px;
    align-items: center;
  }

  .preset-actions-inline {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }

  .share-code {
    display: block;
    margin-top: 10px;
    padding: 10px 12px;
    border-radius: 12px;
    border: 1px solid var(--border2);
    background: rgba(255, 255, 255, 0.03);
    color: var(--accent);
    font-family: 'JetBrains Mono', monospace;
    font-size: 11px;
    line-height: 1.5;
    word-break: break-all;
  }

  .primary,
  .ghost {
    padding: 11px 14px;
    border-radius: 12px;
    border: 1px solid var(--border);
    color: var(--text0);
    cursor: pointer;
    font-family: 'Nunito', sans-serif;
    font-weight: 800;
  }

  .primary {
    background: linear-gradient(180deg, rgba(77, 166, 255, 0.28), rgba(45, 139, 255, 0.18));
    border-color: rgba(77, 166, 255, 0.24);
  }

  .ghost {
    background: rgba(255, 255, 255, 0.03);
  }

  .link-button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    text-decoration: none;
  }

  .ghost.danger {
    color: #ff9fb0;
  }

  .empty {
    padding: 16px;
    border-radius: 16px;
    border: 1px dashed var(--border);
  }

  @media (max-width: 1080px) {
    .hero,
    .return-panel,
    .preset-lab,
    .panel-head,
    .preset-card {
      flex-direction: column;
      align-items: stretch;
    }

    .hero-meta,
    .grid {
      grid-template-columns: 1fr;
      min-width: 0;
    }

    .preset-actions {
      min-width: 0;
      flex-direction: column;
      align-items: stretch;
    }
  }
</style>
