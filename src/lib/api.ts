import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import type { Crop, ImageInfo, ProbeResult, SaveRequest, SaveResult } from './types';

export const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

export async function probeImages(paths: string[]): Promise<ProbeResult[]> {
  return invoke<ProbeResult[]>('probe_images', { paths });
}

export async function saveCrop(req: SaveRequest): Promise<SaveResult> {
  return invoke<SaveResult>('save_crop', { req });
}

export async function clipboardPaths(): Promise<string[]> {
  if (!isTauri) return [];
  try {
    return await invoke<string[]>('clipboard_paths');
  } catch {
    return [];
  }
}

/** Saves a pasted screenshot (image pixels on the clipboard) to a temp PNG; its path, or null. */
export async function clipboardImage(): Promise<string | null> {
  if (!isTauri) return null;
  return await invoke<string | null>('clipboard_image');
}

/** Plain text on the clipboard. Read in Rust, because WebKitGTK rejects `readText()`; the web API is the fallback. */
export async function clipboardText(): Promise<string> {
  if (isTauri) {
    const text = await invoke<string | null>('clipboard_text');
    if (text) return text;
  }
  return await navigator.clipboard.readText();
}

export function previewUrl(path: string): string {
  return convertFileSrc(path, 'preview');
}

export function thumbUrl(path: string, size = 256): string {
  return `${previewUrl(path)}?thumb=${size}`;
}

const IMAGE_FILTER = [{ name: 'Images', extensions: ['jpg', 'jpeg', 'png'] }];

export async function pickFiles(): Promise<string[]> {
  const { open } = await import('@tauri-apps/plugin-dialog');
  const r = await open({ multiple: true, directory: false, filters: IMAGE_FILTER });
  if (Array.isArray(r)) return r;
  return r ? [r] : [];
}

export async function pickFolder(defaultPath?: string | null): Promise<string | null> {
  const { open } = await import('@tauri-apps/plugin-dialog');
  const r = await open({ directory: true, multiple: false, defaultPath: defaultPath ?? undefined });
  return typeof r === 'string' ? r : null;
}

export async function revealPath(path: string): Promise<void> {
  const { revealItemInDir } = await import('@tauri-apps/plugin-opener');
  await revealItemInDir(path);
}

/**
 * Native drag & drop. `hover` tracks whether files are being dragged over the
 * window: the native handler swallows the HTML `drop` event, so HTML drag
 * events can't be used for that in Tauri (WebKitGTK would never clear it).
 */
export async function onFileDrop(
  cb: (paths: string[]) => void,
  hover: (over: boolean) => void
): Promise<() => void> {
  if (!isTauri) return () => {};
  const { getCurrentWebview } = await import('@tauri-apps/api/webview');
  return getCurrentWebview().onDragDropEvent((e) => {
    const t = e.payload.type;
    if (t === 'enter' || t === 'over') hover(true);
    else hover(false);
    if (t === 'drop') cb(e.payload.paths);
  });
}

// ---------- browser fallback (lets the UI run in a plain browser for development) ----------

export async function probeFile(file: File): Promise<{ info: ImageInfo; url: string }> {
  const url = URL.createObjectURL(file);
  const dims = await new Promise<{ w: number; h: number }>((res, rej) => {
    const im = new Image();
    im.onload = () => res({ w: im.naturalWidth, h: im.naturalHeight });
    im.onerror = () => rej(new Error('not an image'));
    im.src = url;
  });
  const dot = file.name.lastIndexOf('.');
  const ext = dot >= 0 ? file.name.slice(dot + 1).toLowerCase() : '';
  const format = file.type === 'image/png' ? 'png' : 'jpeg';
  return {
    url,
    info: {
      path: file.name,
      dir: '',
      name: file.name,
      stem: dot >= 0 ? file.name.slice(0, dot) : file.name,
      ext,
      width: dims.w,
      height: dims.h,
      format,
      fileSize: file.size,
      oriented: false,
      jpeg: format === 'jpeg' ? { quality: 92, progressive: false, subsampling: '4:2:0', mpf: false } : null,
    },
  };
}

export async function saveCropBrowser(url: string, info: ImageInfo, crop: Crop, suffix: string): Promise<SaveResult> {
  const im = await new Promise<HTMLImageElement>((res, rej) => {
    const i = new Image();
    i.onload = () => res(i);
    i.onerror = rej;
    i.src = url;
  });
  const canvas = document.createElement('canvas');
  canvas.width = crop.w;
  canvas.height = crop.h;
  canvas.getContext('2d')!.drawImage(im, crop.x, crop.y, crop.w, crop.h, 0, 0, crop.w, crop.h);
  const mime = info.format === 'png' ? 'image/png' : 'image/jpeg';
  const blob = await new Promise<Blob>((res) => canvas.toBlob((b) => res(b!), mime, 0.92));
  const name = `${info.stem}${suffix}.${info.ext || (info.format === 'png' ? 'png' : 'jpg')}`;
  const a = document.createElement('a');
  a.href = URL.createObjectURL(blob);
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 10_000);
  return { outPath: name, bytes: blob.size, width: crop.w, height: crop.h, warnings: [] };
}
