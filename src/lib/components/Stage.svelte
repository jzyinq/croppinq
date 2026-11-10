<script lang="ts">
  import type { Crop, Grid, Item } from '$lib/types';
  import { HANDLES, clampCrop, moveCrop, resizeCrop, type Handle } from '$lib/geometry';
  import { ratioValue } from '$lib/ratios';
  import { app } from '$lib/state.svelte';

  let { item, grid }: { item: Item; grid: Grid } = $props();

  const PAD = 28;
  let sw = $state(0);
  let sh = $state(0);
  let frameEl: HTMLDivElement | undefined = $state();

  let iw = $derived(item.info.width);
  let ih = $derived(item.info.height);
  let scale = $derived(Math.max(0.001, Math.min((sw - PAD * 2) / iw, (sh - PAD * 2) / ih, 1)));
  let dispW = $derived(iw * scale);
  let dispH = $derived(ih * scale);
  let ratio = $derived(ratioValue(item.ratioId, app.settings.customRatio, item.portrait));
  let c = $derived(item.crop);

  type Drag = { kind: 'move' | 'resize'; handle?: Handle; start: Crop; px: number; py: number };
  let drag: Drag | null = $state(null);

  function beginMove(e: PointerEvent, start: Crop) {
    drag = { kind: 'move', start, px: e.clientX, py: e.clientY };
  }

  function onCropDown(e: PointerEvent) {
    if (e.button !== 0) return;
    e.stopPropagation();
    beginMove(e, { ...item.crop });
  }

  function onHandleDown(e: PointerEvent, handle: Handle) {
    if (e.button !== 0) return;
    e.stopPropagation();
    drag = { kind: 'resize', handle, start: { ...item.crop }, px: e.clientX, py: e.clientY };
  }

  /** Click on the photo outside the crop: jump the crop there, then keep dragging. */
  function onFrameDown(e: PointerEvent) {
    if (e.button !== 0 || !frameEl) return;
    const r = frameEl.getBoundingClientRect();
    const ix = (e.clientX - r.left) / scale;
    const iy = (e.clientY - r.top) / scale;
    const moved = clampCrop({ ...item.crop, x: ix - item.crop.w / 2, y: iy - item.crop.h / 2 }, iw, ih);
    app.setCrop(moved);
    beginMove(e, moved);
  }

  function onMove(e: PointerEvent) {
    if (!drag) return;
    const dx = (e.clientX - drag.px) / scale;
    const dy = (e.clientY - drag.py) / scale;
    if (drag.kind === 'move') app.setCrop(moveCrop(drag.start, dx, dy, iw, ih));
    else app.setCrop(resizeCrop(drag.start, drag.handle!, dx, dy, ratio, iw, ih));
  }

  function onUp() {
    if (!drag) return;
    drag = null;
    app.setCrop(item.crop, true);
  }

  const cursors: Record<Handle, string> = {
    n: 'ns-resize',
    s: 'ns-resize',
    e: 'ew-resize',
    w: 'ew-resize',
    ne: 'nesw-resize',
    sw: 'nesw-resize',
    nw: 'nwse-resize',
    se: 'nwse-resize',
  };
</script>

<svelte:window onpointermove={onMove} onpointerup={onUp} onpointercancel={onUp} />

<div class="stage" bind:clientWidth={sw} bind:clientHeight={sh} class:dragging={drag !== null}>
  {#if sw > 0}
    <div
      class="frame"
      bind:this={frameEl}
      style:width="{dispW}px"
      style:height="{dispH}px"
      onpointerdown={onFrameDown}
      role="presentation"
    >
      <img src={item.url} alt="" draggable="false" />

      <div
        class="crop"
        style:left="{c.x * scale}px"
        style:top="{c.y * scale}px"
        style:width="{c.w * scale}px"
        style:height="{c.h * scale}px"
        onpointerdown={onCropDown}
        role="presentation"
      >
        {#if grid !== 'none'}
          <svg class="grid" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
            {#if grid === 'thirds'}
              <path d="M33.333 0V100M66.667 0V100M0 33.333H100M0 66.667H100" />
            {:else if grid === 'golden'}
              <path d="M38.2 0V100M61.8 0V100M0 38.2H100M0 61.8H100" />
            {:else}
              <path d="M0 0L100 100M100 0L0 100M50 0V100M0 50H100" />
            {/if}
          </svg>
        {/if}

        {#if c.w * scale > 90 && c.h * scale > 40}
          <div class="readout mono">{c.w} × {c.h}</div>
        {/if}

        {#each HANDLES as h (h)}
          <div
            class="handle {h}"
            style:cursor={cursors[h]}
            onpointerdown={(e) => onHandleDown(e, h)}
            role="presentation"
          ></div>
        {/each}
      </div>
    </div>
  {/if}
</div>

<style>
  .stage {
    position: relative;
    width: 100%;
    height: 100%;
    display: grid;
    place-items: center;
    background: var(--stage);
    overflow: hidden;
  }
  .stage.dragging {
    cursor: grabbing;
  }
  .frame {
    position: relative;
    overflow: hidden;
    box-shadow: var(--shadow);
    cursor: crosshair;
    background: #000;
  }
  .frame img {
    display: block;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }
  .crop {
    position: absolute;
    box-shadow: 0 0 0 100000px var(--shade);
    outline: 1px solid rgba(255, 255, 255, 0.95);
    cursor: move;
    touch-action: none;
  }
  .crop::after {
    /* dark hairline outside the white one so it reads on bright photos */
    content: '';
    position: absolute;
    inset: -2px;
    outline: 1px solid rgba(0, 0, 0, 0.45);
    pointer-events: none;
  }
  .grid {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
    stroke: rgba(255, 255, 255, 0.5);
    stroke-width: 1;
    fill: none;
    vector-effect: non-scaling-stroke;
  }
  .grid path {
    vector-effect: non-scaling-stroke;
    filter: drop-shadow(0 0 1px rgba(0, 0, 0, 0.6));
  }
  .readout {
    position: absolute;
    left: 8px;
    top: 8px;
    padding: 2px 7px;
    font-size: 11.5px;
    color: #fff;
    background: rgba(0, 0, 0, 0.55);
    border-radius: 4px;
    pointer-events: none;
    backdrop-filter: blur(4px);
  }
  .handle {
    position: absolute;
    width: 14px;
    height: 14px;
    touch-action: none;
  }
  .handle::before {
    content: '';
    position: absolute;
    inset: 2px;
    background: #fff;
    border: 1px solid rgba(0, 0, 0, 0.5);
    border-radius: 2px;
    transition: transform 0.1s;
  }
  .handle:hover::before {
    transform: scale(1.25);
    background: var(--accent);
  }
  .handle.n,
  .handle.s {
    left: 50%;
    margin-left: -7px;
  }
  .handle.e,
  .handle.w {
    top: 50%;
    margin-top: -7px;
  }
  .handle.n,
  .handle.ne,
  .handle.nw {
    top: -7px;
  }
  .handle.s,
  .handle.se,
  .handle.sw {
    bottom: -7px;
  }
  .handle.w,
  .handle.nw,
  .handle.sw {
    left: -7px;
  }
  .handle.e,
  .handle.ne,
  .handle.se {
    right: -7px;
  }
  /* wide hit zones along the edges */
  .handle.n::after,
  .handle.s::after {
    content: '';
    position: absolute;
    left: -60px;
    right: -60px;
    top: 0;
    bottom: 0;
  }
  .handle.e::after,
  .handle.w::after {
    content: '';
    position: absolute;
    top: -60px;
    bottom: -60px;
    left: 0;
    right: 0;
  }
</style>
