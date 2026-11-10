<script lang="ts">
  import { app } from '$lib/state.svelte';
</script>

<div class="strip">
  <div class="thumbs">
    {#each app.items as it (it.id)}
      <div
        class="thumb"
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
  .thumbs {
    flex: 1;
    display: flex;
    gap: 8px;
    overflow-x: auto;
    overflow-y: hidden;
    padding: 8px 2px;
    min-width: 0;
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
