import * as api from './api';
import { makeCrop, sizeFracOf, clampCrop } from './geometry';
import { ratioToken, ratioValue } from './ratios';
import type { Crop, Grid, Item, Settings, Toast } from './types';

const SETTINGS_KEY = 'croppinq.settings.v1';

const DEFAULTS: Settings = {
  output: { mode: 'beside', folder: null, suffixBeside: '_{ratio}', suffixFolder: '', overwrite: false },
  ratioId: '16:9',
  portrait: false,
  sizeFrac: 1,
  customRatio: '21:9',
  grid: 'thirds',
  theme: 'dark',
};

function loadSettings(): Settings {
  if (typeof localStorage === 'undefined') return structuredClone(DEFAULTS);
  try {
    const raw = localStorage.getItem(SETTINGS_KEY);
    if (!raw) return structuredClone(DEFAULTS);
    const s = JSON.parse(raw);
    return { ...structuredClone(DEFAULTS), ...s, output: { ...DEFAULTS.output, ...(s.output ?? {}) } };
  } catch {
    return structuredClone(DEFAULTS);
  }
}

let nextId = 1;
let nextToast = 1;

export class AppState {
  items: Item[] = $state([]);
  selectedId: string | null = $state(null);
  settings: Settings = $state(loadSettings());
  toasts: Toast[] = $state([]);
  busy = $state(false);
  dragOver = $state(false);

  selected: Item | null = $derived(this.items.find((i) => i.id === this.selectedId) ?? null);
  unsavedCount = $derived(this.items.filter((i) => i.status !== 'saved').length);

  // ---- toasts ----
  toast(text: string, kind: Toast['kind'] = 'info', action?: Toast['action'], ttl = 5000) {
    const id = nextToast++;
    this.toasts.push({ id, text, kind, action });
    if (ttl > 0) setTimeout(() => this.dismiss(id), ttl);
  }
  dismiss(id: number) {
    this.toasts = this.toasts.filter((t) => t.id !== id);
  }

  // ---- queue ----
  private ratioFor(item: Pick<Item, 'ratioId' | 'portrait'>) {
    return ratioValue(item.ratioId, this.settings.customRatio, item.portrait);
  }

  private pushItem(info: Item['info'], url: string, thumbUrl: string, file?: File) {
    if (this.items.some((i) => i.info.path === info.path)) return null;
    const ratioId = this.settings.ratioId;
    const portrait = this.settings.portrait;
    const sizeFrac = this.settings.sizeFrac;
    const r = ratioValue(ratioId, this.settings.customRatio, portrait);
    const item: Item = {
      id: `i${nextId++}`,
      info,
      url,
      thumbUrl,
      crop: makeCrop(info.width, info.height, r, sizeFrac),
      ratioId,
      portrait,
      sizeFrac,
      status: 'idle',
      file,
    };
    this.items.push(item);
    return item;
  }

  async addPaths(paths: string[]) {
    const fresh = paths.filter((p) => !this.items.some((i) => i.info.path === p));
    if (!fresh.length) return;
    this.busy = true;
    try {
      const results = await api.probeImages(fresh);
      let first: Item | null = null;
      const errors: string[] = [];
      for (const r of results) {
        if (r.info) {
          const it = this.pushItem(r.info, api.previewUrl(r.info.path), api.thumbUrl(r.info.path));
          if (it && !first) first = it;
        } else {
          errors.push(`${r.path.split(/[\\/]/).pop()}: ${r.error}`);
        }
      }
      if (first && !this.selected) this.selectedId = first.id;
      if (errors.length) this.toast(errors.slice(0, 3).join('\n') + (errors.length > 3 ? `\n…and ${errors.length - 3} more` : ''), 'error', undefined, 8000);
    } finally {
      this.busy = false;
    }
  }

  async addFiles(files: File[]) {
    let first: Item | null = null;
    for (const f of files) {
      if (!/^image\/(jpeg|png)$/.test(f.type)) continue;
      try {
        const { info, url } = await api.probeFile(f);
        const it = this.pushItem(info, url, url, f);
        if (it && !first) first = it;
      } catch {
        this.toast(`${f.name}: not a readable image`, 'error');
      }
    }
    if (first && !this.selected) this.selectedId = first.id;
  }

  remove(id: string) {
    const idx = this.items.findIndex((i) => i.id === id);
    if (idx < 0) return;
    const [gone] = this.items.splice(idx, 1);
    if (gone.file) URL.revokeObjectURL(gone.url);
    if (this.selectedId === id) {
      const next = this.items[idx] ?? this.items[idx - 1] ?? null;
      this.selectedId = next?.id ?? null;
    }
  }

  clear() {
    for (const i of this.items) if (i.file) URL.revokeObjectURL(i.url);
    this.items = [];
    this.selectedId = null;
  }

  select(id: string) {
    this.selectedId = id;
  }

  step(delta: number) {
    if (!this.items.length) return;
    const idx = Math.max(0, this.items.findIndex((i) => i.id === this.selectedId));
    const n = (idx + delta + this.items.length) % this.items.length;
    this.selectedId = this.items[n].id;
  }

  // ---- crop editing (on the selected item) ----
  private touch(item: Item) {
    if (item.status === 'saved' || item.status === 'error') item.status = 'idle';
  }

  setCrop(crop: Crop, finalize = false) {
    const it = this.selected;
    if (!it) return;
    it.crop = clampCrop(crop, it.info.width, it.info.height);
    this.touch(it);
    if (finalize) it.sizeFrac = sizeFracOf(it.crop, it.info.width, it.info.height, this.ratioFor(it));
  }

  private recompute(it: Item, keepCenter = true) {
    const r = this.ratioFor(it);
    const c = it.crop;
    const center = keepCenter ? { cx: c.x + c.w / 2, cy: c.y + c.h / 2 } : undefined;
    it.crop = makeCrop(it.info.width, it.info.height, r, it.sizeFrac, center);
    this.touch(it);
  }

  setRatio(id: string) {
    this.settings.ratioId = id;
    const it = this.selected;
    if (!it) return;
    it.ratioId = id;
    this.recompute(it);
  }

  setCustomRatio(s: string) {
    this.settings.customRatio = s;
    const it = this.selected;
    if (!it) return;
    it.ratioId = 'custom';
    this.settings.ratioId = 'custom';
    this.recompute(it);
  }

  setPortrait(p: boolean) {
    this.settings.portrait = p;
    const it = this.selected;
    if (!it) return;
    it.portrait = p;
    this.recompute(it);
  }

  setSizeFrac(f: number) {
    this.settings.sizeFrac = f;
    const it = this.selected;
    if (!it) return;
    it.sizeFrac = f;
    this.recompute(it);
  }

  /** Exact pixel size; switches the item to a custom ratio matching it. */
  setExactSize(w: number, h: number) {
    const it = this.selected;
    if (!it) return;
    w = Math.max(1, Math.min(Math.round(w), it.info.width));
    h = Math.max(1, Math.min(Math.round(h), it.info.height));
    const c = it.crop;
    it.ratioId = 'custom';
    this.settings.ratioId = 'custom';
    this.settings.customRatio = `${w}:${h}`;
    it.portrait = false;
    it.crop = clampCrop({ x: c.x + c.w / 2 - w / 2, y: c.y + c.h / 2 - h / 2, w, h }, it.info.width, it.info.height);
    it.sizeFrac = sizeFracOf(it.crop, it.info.width, it.info.height, w / h);
    this.touch(it);
  }

  center() {
    const it = this.selected;
    if (!it) return;
    this.recompute(it, false);
  }

  /** Copy the selected item's ratio/size to every queued item (each centred). */
  applyToAll() {
    const src = this.selected;
    if (!src) return;
    for (const it of this.items) {
      if (it === src) continue;
      it.ratioId = src.ratioId;
      it.portrait = src.portrait;
      it.sizeFrac = src.sizeFrac;
      this.recompute(it, false);
    }
    this.toast(`Applied to ${this.items.length - 1} other photo${this.items.length === 2 ? '' : 's'}`, 'ok');
  }

  setGrid(g: Grid) {
    this.settings.grid = g;
  }

  cycleGrid() {
    const order: Grid[] = ['none', 'thirds', 'golden', 'diagonals'];
    this.settings.grid = order[(order.indexOf(this.settings.grid) + 1) % order.length];
  }

  // ---- saving ----
  private suffixFor(it: Item): string {
    const o = this.settings.output;
    const tpl = o.mode === 'folder' ? o.suffixFolder : o.suffixBeside;
    return tpl
      .replace(/\{ratio\}/g, ratioToken(it.ratioId, this.settings.customRatio, it.portrait))
      .replace(/\{w\}/g, String(it.crop.w))
      .replace(/\{h\}/g, String(it.crop.h))
      .replace(/[<>:"|?*\\/]/g, '-');
  }

  async saveItem(it: Item, quiet = false): Promise<boolean> {
    const o = this.settings.output;
    if (o.mode === 'folder' && !o.folder && api.isTauri) {
      this.toast('Pick an output folder first', 'error');
      return false;
    }
    it.status = 'saving';
    it.error = undefined;
    try {
      const suffix = this.suffixFor(it);
      const res = api.isTauri
        ? await api.saveCrop({
            path: it.info.path,
            crop: it.crop,
            output: { mode: o.mode, folder: o.folder, suffix, overwrite: o.overwrite },
          })
        : await api.saveCropBrowser(it.url, it.info, it.crop, suffix);
      it.status = 'saved';
      it.savedPath = res.outPath;
      if (!quiet) {
        const name = res.outPath.split(/[\\/]/).pop();
        this.toast(
          `Saved ${name} · ${res.width}×${res.height}`,
          'ok',
          api.isTauri ? { label: 'Show in folder', run: () => api.revealPath(res.outPath) } : undefined,
        );
      }
      for (const w of res.warnings) this.toast(w, 'info', undefined, 7000);
      return true;
    } catch (e) {
      it.status = 'error';
      it.error = String(e);
      this.toast(`${it.info.name}: ${e}`, 'error', undefined, 8000);
      return false;
    }
  }

  async saveSelected() {
    const it = this.selected;
    if (it) await this.saveItem(it);
  }

  async saveAll() {
    const todo = this.items.filter((i) => i.status !== 'saved');
    if (!todo.length) {
      this.toast('Everything is already saved', 'info');
      return;
    }
    this.busy = true;
    let ok = 0;
    try {
      for (const it of todo) if (await this.saveItem(it, true)) ok++;
    } finally {
      this.busy = false;
    }
    const last = todo.find((i) => i.savedPath)?.savedPath;
    this.toast(
      `Saved ${ok} of ${todo.length}`,
      ok === todo.length ? 'ok' : 'error',
      last && api.isTauri ? { label: 'Open folder', run: () => api.revealPath(last) } : undefined,
    );
  }

  persist() {
    try {
      localStorage.setItem(SETTINGS_KEY, JSON.stringify(this.settings));
    } catch {
      /* ignore */
    }
  }
}

export const app = new AppState();
