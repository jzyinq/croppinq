import type { Crop } from './types';

export type Handle = 'n' | 's' | 'e' | 'w' | 'ne' | 'nw' | 'se' | 'sw';
export const HANDLES: Handle[] = ['nw', 'n', 'ne', 'e', 'se', 's', 'sw', 'w'];

const MIN = 16;

/** Largest crop of ratio r (w/h) that fits; r null → whole image. */
export function maxCrop(iw: number, ih: number, r: number | null): { w: number; h: number } {
  if (r == null) return { w: iw, h: ih };
  if (iw / ih > r) {
    const h = ih;
    return { w: Math.min(iw, Math.round(h * r)), h };
  }
  const w = iw;
  return { w, h: Math.min(ih, Math.round(w / r)) };
}

/** Crop of ratio r at `frac` of the maximum size, centred on `center` (or the image). */
export function makeCrop(
  iw: number,
  ih: number,
  r: number | null,
  frac: number,
  center?: { cx: number; cy: number },
): Crop {
  const m = maxCrop(iw, ih, r);
  const f = Math.min(1, Math.max(0.02, frac));
  let w = Math.max(MIN, Math.round(m.w * f));
  let h = r == null ? Math.max(MIN, Math.round(m.h * f)) : Math.max(1, Math.round(w / r));
  if (h > ih) {
    h = ih;
    if (r != null) w = Math.round(h * r);
  }
  if (w > iw) {
    w = iw;
    if (r != null) h = Math.round(w / r);
  }
  const cx = center?.cx ?? iw / 2;
  const cy = center?.cy ?? ih / 2;
  return clampCrop({ x: Math.round(cx - w / 2), y: Math.round(cy - h / 2), w, h }, iw, ih);
}

/** Keep the crop inside the image by shifting (and shrinking if it cannot fit). */
export function clampCrop(c: Crop, iw: number, ih: number): Crop {
  let { x, y, w, h } = c;
  w = Math.min(w, iw);
  h = Math.min(h, ih);
  x = Math.max(0, Math.min(x, iw - w));
  y = Math.max(0, Math.min(y, ih - h));
  return { x: Math.round(x), y: Math.round(y), w: Math.round(w), h: Math.round(h) };
}

export function moveCrop(start: Crop, dx: number, dy: number, iw: number, ih: number): Crop {
  return clampCrop({ ...start, x: start.x + dx, y: start.y + dy }, iw, ih);
}

export function sizeFracOf(c: Crop, iw: number, ih: number, r: number | null): number {
  const m = maxCrop(iw, ih, r);
  return r == null ? Math.min(c.w / m.w, c.h / m.h) : c.w / m.w;
}

/**
 * Resize from a handle. The opposite side stays put; for ratio-locked edge
 * handles the perpendicular axis stays centred.
 */
export function resizeCrop(
  start: Crop,
  handle: Handle,
  dx: number,
  dy: number,
  r: number | null,
  iw: number,
  ih: number,
): Crop {
  const hasE = handle.includes('e');
  const hasW = handle.includes('w');
  const hasN = handle.includes('n');
  const hasS = handle.includes('s');
  const horiz = hasE || hasW;
  const vert = hasN || hasS;

  let w = hasE ? start.w + dx : hasW ? start.w - dx : start.w;
  let h = hasS ? start.h + dy : hasN ? start.h - dy : start.h;

  const cx = start.x + start.w / 2;
  const cy = start.y + start.h / 2;

  // Space available on each axis, given what is anchored.
  const availW = horiz ? (hasW ? start.x + start.w : iw - start.x) : 2 * Math.min(cx, iw - cx);
  const availH = vert ? (hasN ? start.y + start.h : ih - start.y) : 2 * Math.min(cy, ih - cy);

  if (r != null) {
    if (horiz && vert) {
      // corner: follow whichever axis the pointer moved further along
      w = Math.max(w, h * r);
    } else if (vert) {
      w = h * r;
    }
    w = Math.max(MIN, Math.min(w, availW, availH * r));
    h = w / r;
  } else {
    w = Math.max(MIN, Math.min(w, availW));
    h = Math.max(MIN, Math.min(h, availH));
  }

  const x = hasW ? start.x + start.w - w : horiz ? start.x : cx - w / 2;
  const y = hasN ? start.y + start.h - h : vert ? start.y : cy - h / 2;

  return clampCrop({ x, y, w, h }, iw, ih);
}

export function gcd(a: number, b: number): number {
  while (b) [a, b] = [b, a % b];
  return a;
}

export function fmtBytes(n: number): string {
  if (n < 1024) return `${n} B`;
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(0)} KB`;
  return `${(n / 1024 / 1024).toFixed(1)} MB`;
}
