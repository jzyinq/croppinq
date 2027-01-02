<script lang="ts">
  import { onMount } from 'svelte';
  import { app } from '$lib/state.svelte';
  import { RATIOS } from '$lib/ratios';
  import { moveCrop } from '$lib/geometry';
  import { clipboardImage, clipboardPaths, clipboardText, isTauri, onFileDrop, pickFiles } from '$lib/api';
  import { pathsFromText } from '$lib/paths';
  import Stage from '$lib/components/Stage.svelte';
  import Panel from '$lib/components/Panel.svelte';
  import Filmstrip from '$lib/components/Filmstrip.svelte';
  import TopBar from '$lib/components/TopBar.svelte';
  import Toasts from '$lib/components/Toasts.svelte';

  let fileInput: HTMLInputElement | undefined = $state();

  onMount(() => {
    let off: (() => void) | undefined;
    onFileDrop(
      (paths) => app.addPaths(paths),
      (over) => (app.dragOver = over)
    ).then((f) => (off = f));
    return () => off?.();
  });

  async function addViaDialog() {
    if (isTauri) {
      const paths = await pickFiles();
      if (paths.length) await app.addPaths(paths);
    } else {
      fileInput?.click();
    }
  }

  async function pasteFromClipboard() {
    const paths = await clipboardPaths();
    if (paths.length) {
      await app.addPaths(paths);
      return;
    }
    // a screenshot: pixels, not a file — Rust writes them to a temp PNG
    try {
      const pasted = await clipboardImage();
      if (pasted) {
        await app.addPaths([pasted]);
        return;
      }
    } catch (e) {
      app.toast(String(e), 'error');
      return;
    }
    try {
      const text = await clipboardText();
      const p = pathsFromText(text);
      if (p.length) {
        await app.addPaths(p);
        return;
      }
    } catch {
      /* no text, or clipboard API unavailable */
    }
    app.toast('No image or image files on the clipboard', 'info');
  }

  // Browser-only: in Tauri, Ctrl+V is handled by onKey → pasteFromClipboard
  function onPaste(e: ClipboardEvent) {
    if (isTauri) return;
    const files = Array.from(e.clipboardData?.files ?? []);
    if (files.length) {
      app.addFiles(files);
      return;
    }
    const p = pathsFromText(e.clipboardData?.getData('text') ?? '');
    if (p.length) app.addPaths(p);
  }

  // Browser-only HTML5 drop (in Tauri the native drag-drop handler delivers real paths)
  function onDrop(e: DragEvent) {
    e.preventDefault();
    app.dragOver = false;
    if (isTauri) return;
    const files = Array.from(e.dataTransfer?.files ?? []);
    if (files.length) app.addFiles(files);
  }

  function nudge(dx: number, dy: number) {
    const it = app.selected;
    if (!it) return;
    app.setCrop(moveCrop(it.crop, dx, dy, it.info.width, it.info.height), true);
  }

  function onKey(e: KeyboardEvent) {
    const t = e.target as HTMLElement | null;
    if (t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.isContentEditable)) return;
    const mod = e.ctrlKey || e.metaKey;
    const k = e.key;

    if (mod && k.toLowerCase() === 'o') {
      e.preventDefault();
      addViaDialog();
      return;
    }
    if (mod && k.toLowerCase() === 'v') {
      // in the browser the paste event also fires; addPaths de-duplicates
      pasteFromClipboard();
      return;
    }
    if (k === 'Enter') {
      e.preventDefault();
      if (mod) app.saveAll();
      else app.saveSelected();
      return;
    }
    if (k === 'PageUp') {
      e.preventDefault();
      app.step(-1);
      return;
    }
    if (k === 'PageDown') {
      e.preventDefault();
      app.step(1);
      return;
    }
    if (!app.selected) return;

    const step = e.shiftKey ? 10 : 1;
    switch (k) {
      case 'ArrowLeft':
        e.preventDefault();
        mod ? app.step(-1) : nudge(-step, 0);
        return;
      case 'ArrowRight':
        e.preventDefault();
        mod ? app.step(1) : nudge(step, 0);
        return;
      case 'ArrowUp':
        e.preventDefault();
        nudge(0, -step);
        return;
      case 'ArrowDown':
        e.preventDefault();
        nudge(0, step);
        return;
      case 'Delete':
        app.remove(app.selected.id);
        return;
    }
    if (mod || e.altKey) return;
    switch (k.toLowerCase()) {
      case 'p':
        app.setPortrait(!app.selected.portrait);
        return;
      case 'g':
        app.cycleGrid();
        return;
      case 'c':
        app.center();
        return;
    }
    const r = RATIOS.find((r) => r.key === k);
    if (r) app.setRatio(r.id);
  }
</script>

<svelte:window onkeydown={onKey} onpaste={onPaste} />

<div
  class="shell"
  class:drag-over={app.dragOver}
  ondragover={(e) => {
    e.preventDefault();
    if (!isTauri) app.dragOver = true;
  }}
  ondragleave={(e) => {
    if (!isTauri && e.target === e.currentTarget) app.dragOver = false;
  }}
  ondrop={onDrop}
  role="application"
>
  <div class="top"><TopBar onadd={addViaDialog} onpaste={pasteFromClipboard} /></div>

  <main class="main">
    {#if app.selected}
      <Stage item={app.selected} grid={app.settings.grid} />
      <Panel item={app.selected} />
    {:else}
      <div class="empty">
        <button class="dropzone" onclick={addViaDialog}>
          <svg width="88" height="88" viewBox="0 0 24 24" fill="none" aria-hidden="true">
            <rect x="3" y="5" width="18" height="14" rx="2" stroke="currentColor" stroke-width="1.2" opacity="0.55" />
            <path d="M7 2v15h15" stroke="var(--accent)" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" />
            <path d="M17 22V7H2" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" />
          </svg>
          <div class="headline">Drop photos here to crop them</div>
          <div class="sub muted">
            or click to choose · <span class="kbd">Ctrl+V</span> to paste a screenshot or files copied in your file manager
          </div>
          <div class="sub muted small">JPEG and PNG · nothing leaves your computer</div>
        </button>
        <ol class="how muted">
          <li>Add one photo or a whole batch.</li>
          <li>Pick a ratio, drag the frame, check the preview.</li>
          <li>Save, or queue them up and save all at once.</li>
        </ol>
      </div>
    {/if}
  </main>

  {#if app.items.length}
    <div class="bottom"><Filmstrip /></div>
  {/if}

  {#if app.dragOver}
    <div class="drop-veil"><span>Drop to add</span></div>
  {/if}
  {#if app.busy}
    <div class="busy"></div>
  {/if}
</div>

<Toasts />

{#if !isTauri}
  <input
    bind:this={fileInput}
    type="file"
    accept="image/jpeg,image/png"
    multiple
    hidden
    onchange={(e) => {
      const f = Array.from((e.target as HTMLInputElement).files ?? []);
      if (f.length) app.addFiles(f);
      (e.target as HTMLInputElement).value = '';
    }}
  />
{/if}

<style>
  .shell {
    position: relative;
    height: 100vh;
    display: grid;
    grid-template-rows: 50px 1fr auto;
    /* minmax(0, …) so wide content (a long filmstrip) scrolls instead of widening the page */
    grid-template-columns: minmax(0, 1fr);
  }
  .top {
    grid-row: 1;
  }
  .main {
    grid-row: 2;
    display: flex;
    min-height: 0;
  }
  .main > :global(.stage) {
    flex: 1;
    min-width: 0;
  }
  .bottom {
    grid-row: 3;
    height: 100px;
    min-width: 0;
  }
  .empty {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 28px;
    background: var(--stage);
    padding: 32px;
  }
  .dropzone {
    width: min(720px, 100%);
    padding: 64px 32px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    background: var(--panel);
    border: 2px dashed var(--border);
    border-radius: 16px;
    color: var(--text);
    transition:
      border-color 0.15s,
      background 0.15s;
  }
  .dropzone:hover,
  .drag-over .dropzone {
    border-color: var(--accent);
    background: var(--panel-2);
  }
  .dropzone svg {
    margin-bottom: 12px;
  }
  .headline {
    font-family: var(--font-display);
    font-size: 28px;
    line-height: 34px;
    font-weight: 800;
    letter-spacing: -0.01em;
  }
  .sub {
    font-size: 14px;
  }
  .sub.small {
    font-size: 12px;
    margin-top: 6px;
  }
  .how {
    margin: 0;
    padding-left: 18px;
    font-size: 13px;
    line-height: 1.8;
  }
  .drop-veil {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    background: color-mix(in srgb, var(--accent) 12%, transparent);
    border: 3px solid var(--accent);
    pointer-events: none;
    z-index: 40;
    font-size: 22px;
    font-weight: 600;
  }
  .drop-veil span {
    padding: 10px 22px;
    background: var(--panel);
    border-radius: 999px;
    box-shadow: var(--shadow);
  }
  .busy {
    position: absolute;
    top: 50px;
    left: 0;
    right: 0;
    height: 2px;
    background: linear-gradient(90deg, transparent, var(--accent), transparent);
    background-size: 40% 100%;
    animation: slide 1s linear infinite;
    z-index: 30;
  }
  @keyframes slide {
    from {
      background-position: -40% 0;
    }
    to {
      background-position: 140% 0;
    }
  }
</style>
