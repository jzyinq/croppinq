<script lang="ts">
  import { app } from '$lib/state.svelte';

  let { onadd, onpaste }: { onadd: () => void; onpaste: () => void } = $props();
  let help = $state(false);
</script>

<header class="bar">
  <div class="brand">
    <svg width="22" height="22" viewBox="0 0 24 24" fill="none" aria-hidden="true">
      <path d="M7 2v15h15" stroke="var(--accent)" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" />
      <path d="M17 22V7H2" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" />
    </svg>
    <span class="wordmark"><span class="stem">cropp</span><span class="inq">Inq</span></span>
  </div>

  <div class="spacer"></div>

  <button onclick={onadd} title="Ctrl+O">Add photos</button>
  <button onclick={onpaste} title="Ctrl+V — files copied in your file manager, or pasted paths">Paste</button>
  <button
    class="icon"
    onclick={() => (app.settings.theme = app.settings.theme === 'dark' ? 'light' : 'dark')}
    title="Toggle theme"
    aria-label="Toggle theme"
  >
    {#if app.settings.theme === 'dark'}☀{:else}☾{/if}
  </button>
  <div class="help-wrap">
    <button class="icon" onclick={() => (help = !help)} aria-label="Keyboard shortcuts" title="Shortcuts">?</button>
    {#if help}
      <div class="help" role="dialog">
        <div><span class="kbd">Enter</span> save crop · <span class="kbd">Ctrl+Enter</span> save all</div>
        <div><span class="kbd">←↑→↓</span> nudge 1px · <span class="kbd">Shift</span> ×10</div>
        <div><span class="kbd">Ctrl+←/→</span> or <span class="kbd">PgUp/PgDn</span> previous / next photo</div>
        <div><span class="kbd">1</span>–<span class="kbd">9</span> aspect ratios · <span class="kbd">P</span> portrait</div>
        <div><span class="kbd">C</span> center · <span class="kbd">G</span> guides · <span class="kbd">Del</span> remove</div>
        <div><span class="kbd">Ctrl+O</span> add · <span class="kbd">Ctrl+V</span> paste</div>
        <div class="muted">Click anywhere on the photo to jump the crop there.</div>
      </div>
    {/if}
  </div>
</header>

<style>
  .bar {
    height: 100%;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 14px;
    background: var(--panel);
    border-bottom: 1px solid var(--border);
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 9px;
    font-weight: 700;
    font-size: 15px;
    letter-spacing: 0.01em;
  }
  .wordmark {
    letter-spacing: -0.01em;
    white-space: nowrap;
  }
  .wordmark .stem {
    font-weight: 500;
  }
  .wordmark .inq {
    font-weight: 800;
    color: var(--accent);
  }
  .spacer {
    flex: 1;
  }
  .icon {
    width: 32px;
    padding: 6px 0;
    text-align: center;
  }
  .help-wrap {
    position: relative;
  }
  .help {
    position: absolute;
    right: 0;
    top: calc(100% + 8px);
    width: 340px;
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    gap: 7px;
    background: var(--panel-2);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    box-shadow: var(--shadow);
    z-index: 20;
    font-size: 12.5px;
  }
</style>
