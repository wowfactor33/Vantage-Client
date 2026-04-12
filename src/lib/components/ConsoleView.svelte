<script>
  import { launchLog } from '$lib/stores/pvp.js';
  import { afterUpdate } from 'svelte';
  let el;
  afterUpdate(() => { if (el) el.scrollTop = el.scrollHeight; });
</script>

<div class="cv">
  <div class="cv-top">
    <span class="cv-label">Launch Log</span>
    <button class="clr" on:click={() => launchLog.set([])}>Clear</button>
  </div>
  <div class="log" bind:this={el}>
    {#if $launchLog.length === 0}
      <div class="empty">No output yet. Launch a game to see logs here.</div>
    {:else}
      {#each $launchLog as e}
        <div class="line">
          <span class="ts">{e.time}</span>
          <span class="msg">{e.msg}</span>
        </div>
      {/each}
    {/if}
  </div>
</div>

<style>
  .cv { height: 100%; display: flex; flex-direction: column; }
  .cv-top { display: flex; justify-content: space-between; align-items: center; padding: 14px 20px 11px; border-bottom: 1px solid var(--border2); flex-shrink: 0; }
  .cv-label { font-size: 12px; font-weight: 800; color: var(--text2); text-transform: uppercase; letter-spacing: 0.08em; }
  .clr { font-size: 11px; font-weight: 700; padding: 4px 10px; border: 1px solid var(--border); border-radius: 4px; background: transparent; color: var(--text2); cursor: pointer; transition: all 0.13s; font-family: 'Nunito', sans-serif; }
  .clr:hover { background: var(--bg2); color: var(--text1); }
  .log { flex: 1; overflow-y: auto; padding: 12px 20px; display: flex; flex-direction: column; gap: 2px; }
  .log::-webkit-scrollbar { width: 3px; }
  .log::-webkit-scrollbar-thumb { background: var(--bg3); }
  .empty { font-size: 12px; color: var(--text2); text-align: center; margin-top: 30px; font-family: 'JetBrains Mono', monospace; }
  .line { display: flex; gap: 12px; font-family: 'JetBrains Mono', monospace; font-size: 11px; line-height: 1.7; }
  .ts { color: var(--text2); flex-shrink: 0; font-size: 9.5px; padding-top: 1.5px; }
  .msg { color: var(--text1); word-break: break-all; }
</style>