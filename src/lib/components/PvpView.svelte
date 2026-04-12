<script>
  import { currentView } from '$lib/stores/app.js';
  import { notify } from '$lib/stores/app.js';
  import {
    pvpMode,
    switchPvpMode,
    modeDetail,
    modePresets,
    activePreset,
    choosePreset,
  } from '$lib/stores/pvp.js';
  import { enableAll } from '$lib/stores/mods.js';

  async function setMode(mode) {
    await switchPvpMode(mode);
  }

  function enablePresetMods() {
    const ids = $activePreset?.recommendedMods || [];

    if (!ids.length) {
      notify('This preset does not have a starter mod list yet.', 'info');
      return;
    }

    enableAll(ids);
    notify(`Queued ${ids.length} mods for ${$activePreset.name}`, 'success');
  }
</script>

<div class="pvp-view">
  <section class="masthead">
    <div class="copy">
      <div class="eyebrow">PvP Profiles</div>
      <h1>Shape Vantage around the kind of PvP you actually play.</h1>
      <p>
        Legacy and modern combat want different HUDs, helpers, and performance priorities. These presets give Vantage a
        sharper starting point for both.
      </p>
    </div>

    <div class="mode-switch">
      <button class:selected={$pvpMode === 'legacy'} class="mode legacy" on:click={() => setMode('legacy')}>
        <span class="mode-name">Legacy</span>
        <span class="mode-copy">1.7 to 1.8.9</span>
      </button>
      <button class:selected={$pvpMode === 'modern'} class="mode modern" on:click={() => setMode('modern')}>
        <span class="mode-name">Modern</span>
        <span class="mode-copy">1.9 and newer</span>
      </button>
    </div>
  </section>

  <section class="overview">
    <div class="overview-card spotlight {$modeDetail?.accent}">
      <div class="section-kicker">Current Mode</div>
      <h2>{$modeDetail?.label}</h2>
      <p>{$modeDetail?.summary}</p>
      <div class="tag-row">
        {#each $modeDetail?.highlights || [] as highlight}
          <span>{highlight}</span>
        {/each}
      </div>
    </div>

    <div class="overview-card">
      <div class="section-kicker">Preset Snapshot</div>
      <h2>{$activePreset?.name}</h2>
      <p>{$activePreset?.focus}</p>

      <div class="compact-list">
        {#each $activePreset?.versions || [] as version}
          <span class="compact-chip">{version}</span>
        {/each}
      </div>

      <button class="cta" on:click={enablePresetMods}>Queue This Preset's Mods</button>
    </div>
  </section>

  <section class="preset-grid">
    {#each $modePresets as preset}
      <button class:selected={$activePreset?.id === preset.id} class="preset-card" on:click={() => choosePreset(preset.id)}>
        <div class="preset-top">
          <div>
            <div class="section-kicker">Preset</div>
            <h3>{preset.name}</h3>
          </div>
          {#if $activePreset?.id === preset.id}
            <span class="selected-badge">Active</span>
          {/if}
        </div>

        <p>{preset.tagline}</p>
        <div class="compact-list">
          {#each preset.assists as assist}
            <span class="compact-chip">{assist}</span>
          {/each}
        </div>
      </button>
    {/each}
  </section>

  <section class="detail-grid">
    <div class="detail-card">
      <div class="section-kicker">Included Helpers</div>
      <h3>{$activePreset?.name}</h3>
      <div class="detail-list">
        {#each $activePreset?.assists || [] as assist}
          <div class="detail-item">
            <strong>{assist}</strong>
            <span>Recommended for the current Vantage preset.</span>
          </div>
        {/each}
      </div>
    </div>

    <div class="detail-card">
      <div class="section-kicker">Recommended Versions</div>
      <div class="detail-list">
        {#each $activePreset?.versions || [] as version}
          <div class="detail-item">
            <strong>{version}</strong>
            <span>Good fit for {$activePreset?.name.toLowerCase()}.</span>
          </div>
        {/each}
      </div>
    </div>

    <div class="detail-card">
      <div class="section-kicker">Next Step</div>
      <h3>Finish the Stack</h3>
      <p>
        Jump into Mods to queue the full starter pack, or go back to Play when you are ready to launch the selected
        build.
      </p>
      <div class="action-row">
        <button class="ghost" on:click={() => currentView.set('mods')}>Open Mods</button>
        <button class="ghost" on:click={() => currentView.set('home')}>Go To Instances</button>
      </div>
    </div>
  </section>
</div>

<style>
  .pvp-view {
    height: 100%;
    overflow-y: auto;
    padding: 24px;
    display: flex;
    flex-direction: column;
    gap: 18px;
    background:
      radial-gradient(circle at top left, rgba(255, 140, 66, 0.08), transparent 24%),
      radial-gradient(circle at top right, rgba(66, 217, 160, 0.08), transparent 24%),
      linear-gradient(180deg, rgba(14, 17, 23, 1), rgba(20, 24, 32, 1));
  }

  .masthead,
  .overview-card,
  .preset-card,
  .detail-card {
    background: rgba(20, 24, 32, 0.92);
    border: 1px solid var(--border);
    border-radius: 18px;
    box-shadow: 0 16px 40px rgba(0, 0, 0, 0.2);
  }

  .masthead {
    padding: 26px;
    display: grid;
    grid-template-columns: 1.4fr 0.8fr;
    gap: 18px;
    align-items: center;
  }

  .eyebrow,
  .section-kicker {
    font-size: 10px;
    font-weight: 800;
    letter-spacing: 0.16em;
    text-transform: uppercase;
    color: var(--text2);
  }

  h1 {
    margin: 10px 0;
    max-width: 13ch;
    font-size: 36px;
    line-height: 1.08;
  }

  .copy p,
  .overview-card p,
  .preset-card p,
  .detail-card p,
  .detail-item span,
  .mode-copy {
    color: var(--text1);
    line-height: 1.55;
  }

  .mode-switch {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 10px;
  }

  .mode,
  .preset-card,
  .cta,
  .ghost {
    font-family: 'Nunito', sans-serif;
  }

  .mode {
    padding: 18px;
    border-radius: 16px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.02);
    cursor: pointer;
    display: flex;
    flex-direction: column;
    gap: 5px;
    text-align: left;
  }

  .mode.selected.legacy {
    background: rgba(255, 140, 66, 0.08);
    border-color: rgba(255, 140, 66, 0.45);
  }

  .mode.selected.modern {
    background: rgba(66, 217, 160, 0.08);
    border-color: rgba(66, 217, 160, 0.45);
  }

  .mode-name,
  h2,
  h3 {
    color: var(--text0);
  }

  .mode-name {
    font-size: 18px;
    font-weight: 800;
  }

  .overview {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 18px;
  }

  .overview-card,
  .detail-card {
    padding: 22px;
  }

  .spotlight.legacy {
    border-color: rgba(255, 140, 66, 0.2);
  }

  .spotlight.modern {
    border-color: rgba(66, 217, 160, 0.2);
  }

  h2 {
    margin: 8px 0 8px;
    font-size: 26px;
  }

  .tag-row,
  .compact-list,
  .action-row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .tag-row span,
  .compact-chip {
    padding: 7px 10px;
    border-radius: 999px;
    background: rgba(77, 166, 255, 0.08);
    color: var(--accent);
    font-size: 11px;
    font-weight: 700;
  }

  .cta,
  .ghost {
    margin-top: 16px;
    padding: 11px 14px;
    border-radius: 12px;
    border: 1px solid var(--border);
    cursor: pointer;
  }

  .cta {
    background: linear-gradient(135deg, #356fe3, #4da6ff);
    color: white;
    font-weight: 800;
  }

  .preset-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 18px;
  }

  .preset-card {
    padding: 20px;
    cursor: pointer;
    text-align: left;
    transition: transform 0.18s ease, border-color 0.18s ease, background 0.18s ease;
  }

  .preset-card:hover,
  .preset-card.selected {
    transform: translateY(-2px);
    border-color: rgba(77, 166, 255, 0.3);
    background: rgba(77, 166, 255, 0.05);
  }

  .preset-top {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    align-items: flex-start;
    margin-bottom: 12px;
  }

  h3 {
    margin-top: 6px;
    font-size: 22px;
  }

  .selected-badge {
    padding: 5px 8px;
    border-radius: 999px;
    background: rgba(66, 217, 160, 0.12);
    color: var(--modern);
    font-size: 10px;
    font-weight: 800;
    text-transform: uppercase;
    letter-spacing: 0.08em;
  }

  .detail-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 18px;
  }

  .detail-list {
    margin-top: 14px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .detail-item {
    padding: 12px 0;
    border-bottom: 1px solid var(--border2);
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .detail-item:last-child {
    border-bottom: none;
    padding-bottom: 0;
  }

  .detail-item strong {
    color: var(--text0);
    font-size: 14px;
  }

  .ghost {
    background: rgba(255, 255, 255, 0.02);
    color: var(--text0);
  }

  @media (max-width: 1100px) {
    .masthead,
    .overview,
    .preset-grid,
    .detail-grid {
      grid-template-columns: 1fr;
    }

    h1 {
      max-width: none;
      font-size: 30px;
    }
  }
</style>
