<script>
  export let label = '';
  export let value = false;
  export let color = 'accent';
</script>

<label class="row">
  <span class="lbl">{label}</span>
  <div class="track {color} {value ? 'on' : ''}"
    on:click={() => value = !value}
    on:keydown={e => e.key === 'Enter' && (value = !value)}
    role="switch" aria-checked={value} tabindex="0">
    <div class="thumb"></div>
  </div>
</label>

<style>
  .row {
    display: flex; align-items: center; justify-content: space-between; gap: 10px;
    padding: 8px 10px; border: 1px solid var(--border2); border-radius: 6px;
    background: var(--bg1); cursor: pointer; user-select: none; transition: background 0.13s;
  }
  .row:hover { background: var(--bg2); }
  .lbl { font-size: 12px; font-weight: 700; color: var(--text1); }
  .track {
    width: 32px; height: 17px; border-radius: 9px; position: relative;
    cursor: pointer; transition: background 0.18s; flex-shrink: 0;
    background: var(--bg3); border: 1px solid rgba(255,255,255,0.04);
  }
  .track.on.legacy { background: var(--legacy); }
  .track.on.modern { background: var(--modern); }
  .track.on.accent { background: var(--accent); }
  .thumb {
    position: absolute; top: 2px; left: 2px;
    width: 11px; height: 11px; border-radius: 50%; background: #fff;
    transition: transform 0.2s cubic-bezier(0.34,1.56,0.64,1);
    box-shadow: 0 1px 3px rgba(0,0,0,0.3);
  }
  .track.on .thumb { transform: translateX(15px); }
</style>