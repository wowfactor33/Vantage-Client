<script>
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { launcherVersion } from '$lib/stores/app.js';
  const win = getCurrentWindow();
</script>

<div class="bar" data-tauri-drag-region>
  <div class="left" data-tauri-drag-region>
    <img src="/img/icon.png" alt="" class="icon" />
    <span class="name">Vantage<span class="dim"> Client</span></span>
    <span class="ver">v{$launcherVersion}</span>
  </div>
  <div class="controls">
    <button class="btn" on:click={() => win.minimize()}>
      <svg width="11" height="1" viewBox="0 0 11 1"><rect width="11" height="1.5" rx="0.75" fill="currentColor"/></svg>
    </button>
    <button class="btn x" on:click={() => win.close()}>
      <svg width="11" height="11" viewBox="0 0 11 11" fill="none">
        <line x1="1" y1="1" x2="10" y2="10" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
        <line x1="10" y1="1" x2="1" y2="10" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
      </svg>
    </button>
  </div>
</div>

<style>
  .bar {
    height: 38px; display: flex; align-items: center; justify-content: space-between;
    padding: 0 10px 0 14px; flex-shrink: 0;
    background: var(--bg1);
    border-bottom: 1px solid var(--border2);
    user-select: none; -webkit-user-select: none;
  }
  .left { display: flex; align-items: center; gap: 8px; }
  .icon { width: 20px; height: 20px; image-rendering: pixelated; }
  .name { font-size: 13px; font-weight: 800; color: var(--text0); letter-spacing: 0.01em; }
  .dim { color: var(--text2); font-weight: 600; }
  .ver { font-family: 'JetBrains Mono', monospace; font-size: 10px; color: var(--text2); }
  .controls { display: flex; gap: 2px; }
  .btn {
    width: 28px; height: 24px; border: none; background: transparent; border-radius: 4px;
    color: var(--text2); cursor: pointer; display: flex; align-items: center; justify-content: center;
    transition: all 0.15s;
  }
  .btn:hover { background: var(--bg3); color: var(--text0); }
  .btn.x:hover { background: rgba(255,79,109,0.15); color: var(--danger); }
</style>