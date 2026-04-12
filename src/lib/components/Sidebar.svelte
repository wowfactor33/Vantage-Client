<script>
  import { currentView } from '$lib/stores/app.js';
  import { pvpMode } from '$lib/stores/pvp.js';

  const nav = [
    { id: 'home',     label: 'Instances',d: 'M3 7l9-4 9 4-9 4-9-4zm0 5l9 4 9-4m-18 5l9 4 9-4' },
    { id: 'pvp',      label: 'PvP',      d: 'M12 2l2.5 5.5H20l-4.5 4 1.5 6L12 14l-5 3.5 1.5-6L4 7.5h5.5z' },
    { id: 'mods',     label: 'Mods',     d: 'M4 6h16M4 12h16M4 18h16' },
    { id: 'console',  label: 'Log',      d: 'M4 17l6-6-6-6m8 14h8' },
    { id: 'settings', label: 'Settings', d: 'M12 15a3 3 0 100-6 3 3 0 000 6zm6.93-3c0-.346-.029-.684-.08-1.014l2.153-1.674-2-3.464-2.517.899A7.014 7.014 0 0015 5.687l-.38-2.687h-4l-.38 2.687a7.014 7.014 0 00-1.486 1.06L6.237 5.848l-2 3.464 2.153 1.674A7.05 7.05 0 006.31 12c0 .346.029.684.08 1.014L4.237 14.688l2 3.464 2.517-.899c.456.407.965.754 1.486 1.06l.38 2.687h4l.38-2.687a7.014 7.014 0 001.486-1.06l2.517.899 2-3.464-2.153-1.674c.051-.33.08-.668.08-1.014z' },
  ];

  $: modeLabel = $pvpMode === 'legacy' ? '1.8' : '1.9+';
  $: modeClass = $pvpMode === 'legacy' ? 'leg' : 'mod';
</script>

<nav class="sidebar">
  <div class="top">
    <img src="/img/icon.png" alt="Vantage" class="logo" />
  </div>

  <div class="nav">
    {#each nav as item}
      <button
        class="nb {$currentView === item.id ? 'on' : ''}"
        on:click={() => currentView.set(item.id)}
        title={item.label}
      >
        <svg class="ni" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
          <path d={item.d}/>
        </svg>
        <span class="nl">{item.label}</span>
        {#if item.id === 'pvp'}
          <span class="badge {modeClass}">{modeLabel}</span>
        {/if}
      </button>
    {/each}
  </div>

  <div class="foot">
    <div class="divider"></div>
    <a class="discord" href="https://discord.gg/ECh5ekQdqs" target="_blank" title="Discord">
      <svg viewBox="0 0 24 24" fill="currentColor" width="16" height="16">
        <path d="M20.317 4.37a19.791 19.791 0 00-4.885-1.515.074.074 0 00-.079.037c-.21.375-.444.864-.608 1.25a18.27 18.27 0 00-5.487 0 12.64 12.64 0 00-.617-1.25.077.077 0 00-.079-.037A19.736 19.736 0 003.677 4.37a.07.07 0 00-.032.027C.533 9.046-.32 13.58.099 18.057a.082.082 0 00.031.057 19.9 19.9 0 005.993 3.03.078.078 0 00.084-.028c.462-.63.874-1.295 1.226-1.994a.076.076 0 00-.041-.106 13.107 13.107 0 01-1.872-.892.077.077 0 01-.008-.128 10.2 10.2 0 00.372-.292.074.074 0 01.077-.01c3.928 1.793 8.18 1.793 12.062 0a.074.074 0 01.078.01c.12.098.246.198.373.292a.077.077 0 01-.006.127 12.299 12.299 0 01-1.873.892.077.077 0 00-.041.107c.36.698.772 1.362 1.225 1.993a.076.076 0 00.084.028 19.839 19.839 0 006.002-3.03.077.077 0 00.032-.054c.5-5.177-.838-9.674-3.549-13.66a.061.061 0 00-.031-.03z"/>
      </svg>
    </a>
  </div>
</nav>

<style>
  .sidebar {
    width: 64px; flex-shrink: 0;
    background: var(--bg1);
    border-right: 1px solid var(--border2);
    display: flex; flex-direction: column; align-items: center;
    padding: 8px 0;
  }
  .top { padding: 6px 0 12px; width: 100%; display: flex; justify-content: center; border-bottom: 1px solid var(--border2); margin-bottom: 6px; }
  .logo { width: 28px; height: 28px; image-rendering: pixelated; }
  .nav { flex: 1; display: flex; flex-direction: column; gap: 1px; width: 100%; padding: 0 6px; }

  .nb {
    position: relative; display: flex; flex-direction: column; align-items: center;
    gap: 3px; width: 100%; padding: 8px 0; border: none; background: transparent;
    border-radius: 6px; color: var(--text2); cursor: pointer; transition: all 0.15s;
    font-family: 'Nunito', sans-serif; font-size: 8px; font-weight: 800;
    letter-spacing: 0.04em; text-transform: uppercase;
  }
  .nb:hover { background: var(--bg2); color: var(--text1); }
  .nb.on { background: rgba(77,166,255,0.1); color: var(--accent); }
  .nb.on::before {
    content: ''; position: absolute; left: 0; top: 50%; transform: translateY(-50%);
    width: 2px; height: 50%; background: var(--accent); border-radius: 0 2px 2px 0;
  }

  .ni { width: 18px; height: 18px; }
  .nl { line-height: 1; }

  .badge {
    position: absolute; top: 4px; right: 4px;
    font-size: 6.5px; font-weight: 800; padding: 1px 3px; border-radius: 2px;
    font-family: 'JetBrains Mono', monospace;
  }
  .badge.leg { background: rgba(255,140,66,0.15); color: var(--legacy); }
  .badge.mod { background: rgba(66,217,160,0.15); color: var(--modern); }

  .foot { width: 100%; display: flex; flex-direction: column; align-items: center; gap: 8px; padding: 8px 0 4px; }
  .divider { width: 80%; height: 1px; background: var(--border2); }
  .discord { color: var(--text2); display: flex; padding: 6px; border-radius: 5px; transition: all 0.15s; }
  .discord:hover { background: var(--bg2); color: #7289da; }
</style>
