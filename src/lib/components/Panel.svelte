<script lang="ts">
  import type { Grid, Item } from '$lib/types';
  import { RATIOS, SIZE_PRESETS, displayLabel } from '$lib/ratios';
  import { fmtBytes } from '$lib/geometry';
  import { app } from '$lib/state.svelte';
  import { isTauri, pickFolder } from '$lib/api';

  let { item }: { item: Item } = $props();

  let c = $derived(item.crop);
  let iw = $derived(item.info.width);
  let ih = $derived(item.info.height);

  // outcome preview geometry
  let pw = $state(0);
  const MAX_H = 240;
  let s = $derived(pw > 0 ? Math.min(pw / c.w, MAX_H / c.h) : 0);

  // exact size inputs (committed on change / Enter)
  let wIn = $state('');
  let hIn = $state('');
  $effect(() => {
    wIn = String(c.w);
    hIn = String(c.h);
  });
  function commitSize() {
    const w = parseInt(wIn, 10);
    const h = parseInt(hIn, 10);
    if (Number.isFinite(w) && Number.isFinite(h) && w > 0 && h > 0 && (w !== c.w || h !== c.h)) {
      app.setExactSize(w, h);
    } else {
      wIn = String(c.w);
      hIn = String(c.h);
    }
  }

  let customIn = $state(app.settings.customRatio);
  function commitCustom() {
    if (customIn.trim()) app.setCustomRatio(customIn.trim());
  }

  const grids: { id: Grid; label: string }[] = [
    { id: 'none', label: 'Off' },
    { id: 'thirds', label: 'Thirds' },
    { id: 'golden', label: 'Golden' },
    { id: 'diagonals', label: 'Diagonals' },
  ];

  let sizeActive = $derived(SIZE_PRESETS.find((p) => Math.abs(p.frac - item.sizeFrac) < 0.005)?.id ?? null);

  async function browseFolder() {
    const f = await pickFolder(app.settings.output.folder);
    if (f) {
      app.settings.output.folder = f;
      app.settings.output.mode = 'folder';
    }
  }

  let jpegLine = $derived.by(() => {
    const j = item.info.jpeg;
    if (!j) return 'PNG';
    const parts = [`JPEG q${j.quality}`];
    if (j.subsampling !== 'gray') parts.push(j.subsampling);
    if (j.progressive) parts.push('progressive');
    return parts.join(' · ');
  });

  function onKey(e: KeyboardEvent, commit: () => void) {
    if (e.key === 'Enter') {
      commit();
      (e.target as HTMLInputElement).blur();
    }
    if (e.key === 'Escape') (e.target as HTMLInputElement).blur();
  }
</script>

<aside class="panel">
  <header class="file">
    <div class="name" title={item.info.path}>{item.info.name}</div>
    <div class="meta muted mono">
      {iw} × {ih} · {jpegLine} · {fmtBytes(item.info.fileSize)}
    </div>
    {#if item.info.jpeg?.mpf}
      <div class="badge warn">Ultra HDR gain map — saved crop will be SDR</div>
    {/if}
    {#if item.info.oriented}
      <div class="badge">EXIF rotation baked in</div>
    {/if}
  </header>

  <section class="crop-block">
    <div class="row between">
      <h3>Crop</h3>
      <span class="muted mono">at {c.x}, {c.y}</span>
    </div>
    <div class="row size-inputs">
      <input
        type="number"
        class="mono"
        bind:value={wIn}
        min="1"
        max={iw}
        onchange={commitSize}
        onkeydown={(e) => onKey(e, commitSize)}
        aria-label="Crop width"
      />
      <span class="muted">×</span>
      <input
        type="number"
        class="mono"
        bind:value={hIn}
        min="1"
        max={ih}
        onchange={commitSize}
        onkeydown={(e) => onKey(e, commitSize)}
        aria-label="Crop height"
      />
      <span class="muted">px</span>
    </div>

    <div class="outcome-wrap" bind:clientWidth={pw}>
      {#if s > 0}
        <div
          class="outcome"
          style:width="{c.w * s}px"
          style:height="{c.h * s}px"
          style:background-image="url('{item.url}')"
          style:background-size="{iw * s}px {ih * s}px"
          style:background-position="{-c.x * s}px {-c.y * s}px"
          title="What the saved file will look like"
        ></div>
      {/if}
    </div>

    <div class="row save-row">
      <button class="btn-primary save" onclick={() => app.saveSelected()} disabled={item.status === 'saving'}>
        {#if item.status === 'saving'}Saving…{:else if item.status === 'saved'}Saved ✓ — save again{:else}Save crop{/if}
        <span class="kbd dark">Enter</span>
      </button>
      {#if app.items.length > 1}
        <button class="save-all" onclick={() => app.saveAll()} disabled={app.busy || app.unsavedCount === 0}>
          Save all ({app.unsavedCount})
          <span class="kbd">Ctrl+Enter</span>
        </button>
      {/if}
    </div>
  </section>

  <section>
    <div class="row between">
      <h3>Aspect ratio</h3>
      <div class="orient" role="group" aria-label="Orientation">
        <button class="chip" class:on={!item.portrait} onclick={() => app.setPortrait(false)} title="Landscape (P)">▭</button>
        <button class="chip" class:on={item.portrait} onclick={() => app.setPortrait(true)} title="Portrait (P)">▯</button>
      </div>
    </div>
    <div class="chips">
      {#each RATIOS.filter((r) => r.group === 'standard') as r (r.id)}
        <button class="chip" class:on={item.ratioId === r.id} class:accent={item.ratioId === r.id} onclick={() => app.setRatio(r.id)} title="Key {r.key}">
          {r.label}
        </button>
      {/each}
    </div>
    <div class="chips sub">
      {#each RATIOS.filter((r) => r.group === 'paper') as r (r.id)}
        <button class="chip" class:on={item.ratioId === r.id} class:accent={item.ratioId === r.id} onclick={() => app.setRatio(r.id)}>{r.label}</button>
      {/each}
    </div>
    <div class="chips sub">
      {#each RATIOS.filter((r) => r.group === 'social') as r (r.id)}
        <button class="chip" class:on={item.ratioId === r.id} class:accent={item.ratioId === r.id} onclick={() => app.setRatio(r.id)}>{r.label}</button>
      {/each}
    </div>
    <div class="row custom">
      <button class="chip" class:on={item.ratioId === 'custom'} class:accent={item.ratioId === 'custom'} onclick={commitCustom}>
        Custom
      </button>
      <input
        type="text"
        class="mono"
        bind:value={customIn}
        placeholder="21:9 or 2560x1440"
        onchange={commitCustom}
        onkeydown={(e) => onKey(e, commitCustom)}
        aria-label="Custom ratio"
      />
    </div>
    <div class="muted small">Active: {displayLabel(item.ratioId, app.settings.customRatio)}{item.portrait ? ' · portrait' : ''}</div>
  </section>

  <section>
    <div class="row between">
      <h3>Crop size</h3>
      <span class="muted mono">{Math.round(item.sizeFrac * 100)}%</span>
    </div>
    <div class="chips">
      {#each SIZE_PRESETS as p (p.id)}
        <button class="chip" class:on={sizeActive === p.id} onclick={() => app.setSizeFrac(p.frac)}>{p.label}</button>
      {/each}
    </div>
    <input
      type="range"
      min="5"
      max="100"
      step="1"
      value={Math.round(item.sizeFrac * 100)}
      oninput={(e) => app.setSizeFrac(parseInt((e.target as HTMLInputElement).value, 10) / 100)}
      aria-label="Crop size"
    />
    <div class="row">
      <button onclick={() => app.center()} title="Centre the crop (C)">Center</button>
      <button onclick={() => app.applyToAll()} disabled={app.items.length < 2} title="Use this ratio and size on every queued photo">
        Apply to all
      </button>
    </div>
  </section>

  <section>
    <div class="row between">
      <h3>Guides</h3>
      <div class="chips">
        {#each grids as g (g.id)}
          <button class="chip" class:on={app.settings.grid === g.id} onclick={() => app.setGrid(g.id)}>{g.label}</button>
        {/each}
      </div>
    </div>
  </section>

  <section class="output">
    <h3>Output</h3>
    <div class="seg" role="radiogroup" aria-label="Where to save">
      <button class:on={app.settings.output.mode === 'beside'} onclick={() => (app.settings.output.mode = 'beside')}>
        Next to original
      </button>
      <button class:on={app.settings.output.mode === 'folder'} onclick={() => (app.settings.output.mode = 'folder')}>
        Folder
      </button>
    </div>

    {#if app.settings.output.mode === 'folder'}
      <div class="row folder">
        <div class="path mono" title={app.settings.output.folder ?? ''}>
          {app.settings.output.folder ?? 'No folder chosen'}
        </div>
        {#if isTauri}
          <button onclick={browseFolder}>Browse…</button>
        {/if}
      </div>
      <label class="field">
        <span>Suffix</span>
        <input type="text" class="mono" bind:value={app.settings.output.suffixFolder} placeholder="(none — keep file name)" />
      </label>
    {:else}
      <label class="field">
        <span>Suffix</span>
        <input type="text" class="mono" bind:value={app.settings.output.suffixBeside} placeholder="_{'{'}ratio{'}'}" />
      </label>
    {/if}
    <div class="muted small">
      Tokens: <span class="kbd">{'{ratio}'}</span> <span class="kbd">{'{w}'}</span> <span class="kbd">{'{h}'}</span>
      → <span class="mono">{item.info.stem}{(app.settings.output.mode === 'folder' ? app.settings.output.suffixFolder : app.settings.output.suffixBeside).replace('{ratio}', '16x9').replace('{w}', String(c.w)).replace('{h}', String(c.h))}.{item.info.ext}</span>
    </div>
    <label class="check">
      <input type="checkbox" bind:checked={app.settings.output.overwrite} />
      Overwrite if the file exists <span class="muted">(otherwise adds “(1)”)</span>
    </label>
  </section>
</aside>

<style>
  .panel {
    width: 340px;
    height: 100%;
    overflow-y: auto;
    background: var(--panel);
    border-left: 1px solid var(--border);
    padding: 16px 18px 24px;
    display: flex;
    flex-direction: column;
    gap: 18px;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  h3 {
    margin: 0;
    font-size: 12px;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--muted);
    font-weight: 600;
  }
  .file .name {
    font-weight: 600;
    font-size: 15px;
    overflow-wrap: anywhere;
  }
  .meta {
    font-size: 12px;
    margin-top: 2px;
  }
  .badge {
    display: inline-block;
    margin-top: 6px;
    padding: 2px 8px;
    border-radius: 999px;
    font-size: 11.5px;
    background: var(--panel-3);
    color: var(--muted);
  }
  .badge.warn {
    background: color-mix(in srgb, var(--accent) 22%, transparent);
    color: var(--accent);
  }
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .between {
    justify-content: space-between;
  }
  .size-inputs input {
    width: 86px;
    text-align: right;
  }
  .outcome-wrap {
    width: 100%;
    display: grid;
    place-items: center;
    background: var(--stage);
    border-radius: var(--radius-s);
    padding: 10px;
    min-height: 80px;
  }
  .outcome {
    background-repeat: no-repeat;
    box-shadow: 0 4px 16px rgba(0, 0, 0, 0.4);
    outline: 1px solid var(--border);
  }
  .save-row {
    margin-top: 4px;
    flex-direction: column;
    align-items: stretch;
  }
  .save {
    padding: 9px 12px;
    font-size: 14px;
    display: flex;
    justify-content: center;
    gap: 10px;
    align-items: center;
    white-space: nowrap;
  }
  .save .kbd.dark {
    background: rgba(0, 0, 0, 0.18);
    border-color: transparent;
    color: var(--accent-ink);
  }
  .save-all {
    padding: 8px 12px;
    display: flex;
    justify-content: center;
    gap: 8px;
    align-items: center;
    white-space: nowrap;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .chips.sub .chip {
    font-size: 12px;
    padding: 3px 8px;
  }
  .orient .chip {
    font-size: 15px;
    line-height: 1;
    padding: 2px 8px;
  }
  .custom input {
    flex: 1;
  }
  .small {
    font-size: 12px;
  }
  input[type='range'] {
    width: 100%;
    accent-color: var(--accent);
  }
  .seg {
    display: flex;
    border: 1px solid var(--border);
    border-radius: var(--radius-s);
    overflow: hidden;
  }
  .seg button {
    flex: 1;
    border: 0;
    border-radius: 0;
    background: transparent;
    color: var(--muted);
    padding: 7px;
  }
  .seg button.on {
    background: var(--panel-3);
    color: var(--text);
  }
  .folder .path {
    flex: 1;
    font-size: 12px;
    padding: 6px 8px;
    background: var(--stage);
    border: 1px solid var(--border);
    border-radius: var(--radius-s);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    direction: rtl;
    text-align: left;
  }
  .field {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .field span {
    color: var(--muted);
    width: 44px;
  }
  .field input {
    flex: 1;
  }
  .check {
    display: flex;
    gap: 8px;
    align-items: center;
    cursor: pointer;
  }
  .check input {
    accent-color: var(--accent);
  }
</style>
