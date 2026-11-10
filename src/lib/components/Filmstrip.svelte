<script lang="ts">
  import { tick } from 'svelte';
  import { app } from '$lib/state.svelte';

  let scroller: HTMLDivElement | undefined = $state();
  let canLeft = $state(false);
  let canRight = $state(false);
  const overflowing = $derived(canLeft || canRight);

  function update() {
    const el = scroller;
    if (!el) return;
    canLeft = el.scrollLeft > 1;
    canRight = el.scrollLeft + el.clientWidth < el.scrollWidth - 1;
  }

  function page(dir: -1 | 1) {
    const el = scroller;
    if (!el) return;
    el.scrollBy({ left: dir * Math.max(120, el.clientWidth * 0.8), behavior: 'smooth' });
  }

  // Mouse wheels only scroll vertically; map that onto the horizontal strip.
  function onWheel(e: WheelEvent) {
    const el = scroller;
    if (!el || el.scrollWidth <= el.clientWidth) return;
    if (Math.abs(e.deltaX) >= Math.abs(e.deltaY)) return; // trackpad already scrolls sideways
    e.preventDefault();
    const unit = e.deltaMode === 1 ? 32 : e.deltaMode === 2 ? el.clientWidth : 1;
    el.scrollLeft += e.deltaY * unit;
  }

  // Re-measure whenever the strip resizes or the queue changes.
  $effect(() => {
    const el = scroller;
    if (!el) return;
    const ro = new ResizeObserver(update);
    ro.observe(el);
    el.addEventListener('wheel', onWheel, { passive: false });
    return () => {
      ro.disconnect();
      el.removeEventListener('wheel', onWheel);
    };
  });

  $effect(() => {
    void app.items.length;
    tick().then(update);
  });

  // Keep the selected thumbnail visible (e.g. when stepping with PageUp/PageDown).
  $effect(() => {
    const id = app.selectedId;
    if (!scroller || id == null) return;
    tick().then(() => {
      const t = scroller?.querySelector<HTMLElement>(`[data-id="${CSS.escape(String(id))}"]`);
      t?.scrollIntoView({ behavior: 'smooth', block: 'nearest', inline: 'nearest' });
    });
  });
</script>

<div class="strip">
  {#if overflowing}
    <button
      class="nav"
      disabled={!canLeft}
      title="Scroll left"
      aria-label="Scroll filmstrip left"
      onclick={() => page(-1)}
    >
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" aria-hidden="true">
        <path d="M15 5l-7 7 7 7" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" />
      </svg>
    </button>
  {/if}
  <div class="viewport" class:fade-l={canLeft} class:fade-r={canRight}>
  <div class="thumbs" bind:this={scroller} onscroll={update}>
    {#each app.items as it (it.id)}
      <div
        class="thumb"
        data-id={it.id}
        class:on={it.id === app.selectedId}
        style:aspect-ratio="{it.info.width} / {it.info.height}"
        role="button"
        tabindex="0"
        title={it.info.name}
        onclick={() => app.select(it.id)}
        onkeydown={(e) => e.key === 'Enter' && app.select(it.id)}
      >
        <img src={it.thumbUrl} alt="" loading="lazy" draggable="false" />
        <div
          class="rect"
          style:left="{(it.crop.x / it.info.width) * 100}%"
          style:top="{(it.crop.y / it.info.height) * 100}%"
          style:width="{(it.crop.w / it.info.width) * 100}%"
          style:height="{(it.crop.h / it.info.height) * 100}%"
        ></div>
        <span class="dot {it.status}" title={it.status === 'error' ? it.error : it.status}></span>
        <span
          class="x"
          role="button"
          tabindex="-1"
          title="Remove from queue"
          onclick={(e) => {
            e.stopPropagation();
            app.remove(it.id);
          }}
          onkeydown={(e) => e.stopPropagation()}>×</span
        >
      </div>
    {/each}
  </div>
  </div>
  {#if overflowing}
    <button
      class="nav"
      disabled={!canRight}
      title="Scroll right"
      aria-label="Scroll filmstrip right"
      onclick={() => page(1)}
    >
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" aria-hidden="true">
        <path d="M9 5l7 7-7 7" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" />
      </svg>
    </button>
  {/if}
  <div class="side">
    <div class="count muted">
      {app.items.length} photo{app.items.length === 1 ? '' : 's'}
      {#if app.items.length - app.unsavedCount > 0}
        · <span class="saved">{app.items.length - app.unsavedCount} saved</span>
      {/if}
    </div>
    <button onclick={() => app.clear()}>Clear</button>
  </div>
</div>

<style>
  .strip {
    height: 100%;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 0 14px;
    background: var(--panel);
    border-top: 1px solid var(--border);
  }
  .viewport {
    position: relative;
    flex: 1;
    min-width: 0;
    align-self: stretch;
    display: flex;
    align-items: center;
  }
  .viewport::before,
  .viewport::after {
    content: '';
    position: absolute;
    top: 0;
    bottom: 0;
    width: 28px;
    pointer-events: none;
    opacity: 0;
    transition: opacity 0.15s;
    z-index: 1;
  }
  .viewport::before {
    left: 0;
    background: linear-gradient(90deg, var(--panel), transparent);
  }
  .viewport::after {
    right: 0;
    background: linear-gradient(270deg, var(--panel), transparent);
  }
  .viewport.fade-l::before,
  .viewport.fade-r::after {
    opacity: 1;
  }
  .thumbs {
    flex: 1;
    display: flex;
    gap: 8px;
    overflow-x: auto;
    overflow-y: hidden;
    padding: 6px 4px 4px;
    min-width: 0;
    scrollbar-width: thin;
    scrollbar-color: var(--faint) transparent;
  }
  .thumbs::-webkit-scrollbar {
    height: 8px;
  }
  .thumbs::-webkit-scrollbar-thumb {
    background: var(--faint);
    border: 2px solid transparent;
    background-clip: padding-box;
  }
  .thumbs::-webkit-scrollbar-thumb:hover {
    background: var(--muted);
    background-clip: padding-box;
  }
  .nav {
    flex: 0 0 auto;
    width: 28px;
    height: 72px;
    padding: 0;
    display: grid;
    place-items: center;
    color: var(--muted);
  }
  .nav:not(:disabled):hover {
    color: var(--text);
  }
  .thumb {
    position: relative;
    flex: 0 0 auto;
    height: 72px;
    max-width: 180px;
    border-radius: 6px;
    overflow: hidden;
    background: var(--stage);
    outline: 2px solid transparent;
    outline-offset: 1px;
    cursor: pointer;
    transition: outline-color 0.12s;
  }
  .thumb:hover {
    outline-color: var(--border);
  }
  .thumb.on {
    outline-color: var(--accent);
  }
  .thumb img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .rect {
    position: absolute;
    outline: 1px solid rgba(255, 255, 255, 0.9);
    box-shadow: 0 0 0 200px rgba(0, 0, 0, 0.45);
    pointer-events: none;
  }
  .dot {
    position: absolute;
    left: 5px;
    bottom: 5px;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: transparent;
    box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.4);
  }
  .dot.saved {
    background: var(--ok);
  }
  .dot.error {
    background: var(--danger);
  }
  .dot.saving {
    background: var(--accent);
  }
  .x {
    position: absolute;
    right: 3px;
    top: 2px;
    width: 18px;
    height: 18px;
    display: grid;
    place-items: center;
    border-radius: 50%;
    background: rgba(0, 0, 0, 0.55);
    color: #fff;
    font-size: 14px;
    line-height: 1;
    opacity: 0;
    transition: opacity 0.12s;
  }
  .thumb:hover .x {
    opacity: 1;
  }
  .x:hover {
    background: var(--danger);
  }
  .side {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 6px;
    font-size: 12px;
    white-space: nowrap;
  }
  .saved {
    color: var(--ok);
  }
</style>
