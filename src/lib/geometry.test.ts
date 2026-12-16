import { describe, expect, it } from 'vitest';
import {
  clampCrop,
  fmtBytes,
  gcd,
  makeCrop,
  maxCrop,
  moveCrop,
  resizeCrop,
  sizeFracOf,
} from './geometry';
import type { Crop } from './types';

const R169 = 16 / 9;
// The typical use: a 3440×1440 ultrawide screenshot.
const UW = { w: 3440, h: 1440 };

function inside(c: Crop, iw: number, ih: number) {
  expect(c.x).toBeGreaterThanOrEqual(0);
  expect(c.y).toBeGreaterThanOrEqual(0);
  expect(c.x + c.w).toBeLessThanOrEqual(iw);
  expect(c.y + c.h).toBeLessThanOrEqual(ih);
  for (const v of [c.x, c.y, c.w, c.h]) expect(Number.isInteger(v)).toBe(true);
}

describe('maxCrop', () => {
  it('is height-limited on a wider image', () => {
    expect(maxCrop(UW.w, UW.h, R169)).toEqual({ w: 2560, h: 1440 });
  });
  it('is width-limited on a taller image', () => {
    expect(maxCrop(1920, 1920, R169)).toEqual({ w: 1920, h: 1080 });
  });
  it('returns the whole image for a free ratio', () => {
    expect(maxCrop(800, 600, null)).toEqual({ w: 800, h: 600 });
  });
});

describe('makeCrop', () => {
  it('centres the largest 16:9 crop on an ultrawide', () => {
    expect(makeCrop(UW.w, UW.h, R169, 1)).toEqual({ x: 440, y: 0, w: 2560, h: 1440 });
  });
  it('scales by frac around the centre', () => {
    expect(makeCrop(UW.w, UW.h, R169, 0.5)).toEqual({ x: 1080, y: 360, w: 1280, h: 720 });
  });
  it('clamps frac above 1 to the max crop', () => {
    expect(makeCrop(UW.w, UW.h, R169, 5)).toEqual(makeCrop(UW.w, UW.h, R169, 1));
  });
  it('keeps a minimum size for tiny fracs', () => {
    const c = makeCrop(UW.w, UW.h, R169, 0);
    expect(c.w).toBeGreaterThanOrEqual(16);
    inside(c, UW.w, UW.h);
  });
  it('shifts a crop centred near the corner back inside the image', () => {
    const c = makeCrop(UW.w, UW.h, R169, 0.5, { cx: 0, cy: 0 });
    expect(c).toEqual({ x: 0, y: 0, w: 1280, h: 720 });
  });
  it('never exceeds an image smaller than the minimum size', () => {
    expect(makeCrop(10, 10, null, 1)).toEqual({ x: 0, y: 0, w: 10, h: 10 });
  });
  it('round-trips with sizeFracOf', () => {
    const c = makeCrop(UW.w, UW.h, R169, 0.75);
    expect(sizeFracOf(c, UW.w, UW.h, R169)).toBeCloseTo(0.75, 3);
  });
});

describe('clampCrop / moveCrop', () => {
  it('shifts a crop that sticks out back inside', () => {
    expect(clampCrop({ x: 40, y: 10, w: 20, h: 20 }, 50, 50)).toEqual({ x: 30, y: 10, w: 20, h: 20 });
  });
  it('shrinks a crop larger than the image', () => {
    expect(clampCrop({ x: -5, y: -5, w: 100, h: 100 }, 50, 50)).toEqual({ x: 0, y: 0, w: 50, h: 50 });
  });
  it('moves by the delta and stops at the edges', () => {
    const start = { x: 100, y: 100, w: 200, h: 100 };
    expect(moveCrop(start, 50, -20, 1000, 1000)).toEqual({ x: 150, y: 80, w: 200, h: 100 });
    expect(moveCrop(start, 10_000, -10_000, 1000, 1000)).toEqual({ x: 800, y: 0, w: 200, h: 100 });
  });
});

describe('resizeCrop', () => {
  const full = { x: 440, y: 0, w: 2560, h: 1440 };

  it('east handle with a locked ratio keeps the left edge and centres vertically', () => {
    expect(resizeCrop(full, 'e', -256, 0, R169, UW.w, UW.h)).toEqual({ x: 440, y: 72, w: 2304, h: 1296 });
  });
  it('west handle keeps the right edge', () => {
    const c = resizeCrop(full, 'w', 256, 0, R169, UW.w, UW.h);
    expect(c).toEqual({ x: 696, y: 72, w: 2304, h: 1296 });
    expect(c.x + c.w).toBe(full.x + full.w);
  });
  it('south handle with a locked ratio grows width around the centre', () => {
    const start = { x: 1000, y: 400, w: 1600, h: 900 };
    expect(resizeCrop(start, 's', 0, 100, R169, UW.w, UW.h)).toEqual({ x: 911, y: 400, w: 1778, h: 1000 });
  });
  it('a corner dragged past the image stops at the largest crop and keeps the ratio', () => {
    const c = resizeCrop({ x: 0, y: 0, w: 1600, h: 900 }, 'se', 10_000, 0, R169, UW.w, UW.h);
    expect(c).toEqual({ x: 0, y: 0, w: 2560, h: 1440 });
  });
  it('free ratio resizes both axes independently', () => {
    const start = { x: 100, y: 100, w: 200, h: 100 };
    expect(resizeCrop(start, 'se', 100, 50, null, 1000, 1000)).toEqual({ x: 100, y: 100, w: 300, h: 150 });
  });
  it('north-west handle keeps the bottom-right corner', () => {
    const start = { x: 100, y: 100, w: 200, h: 100 };
    expect(resizeCrop(start, 'nw', 50, 20, null, 1000, 1000)).toEqual({ x: 150, y: 120, w: 150, h: 80 });
  });
  it('does not shrink below the minimum size', () => {
    const c = resizeCrop({ x: 100, y: 100, w: 200, h: 100 }, 'se', -1000, -1000, null, 1000, 1000);
    expect(c.w).toBe(16);
    expect(c.h).toBe(16);
  });
  it('always stays inside the image', () => {
    for (const handle of ['n', 's', 'e', 'w', 'ne', 'nw', 'se', 'sw'] as const) {
      for (const [dx, dy] of [[5000, 5000], [-5000, -5000], [5000, -5000], [-5000, 5000]]) {
        for (const r of [R169, 1, 9 / 16, null]) {
          inside(resizeCrop({ x: 1000, y: 300, w: 800, h: 600 }, handle, dx, dy, r, UW.w, UW.h), UW.w, UW.h);
        }
      }
    }
  });
});

describe('helpers', () => {
  it('gcd', () => {
    expect(gcd(2560, 1440)).toBe(160); // 16×160 : 9×160
    expect(gcd(7, 0)).toBe(7);
  });
  it('fmtBytes', () => {
    expect(fmtBytes(512)).toBe('512 B');
    expect(fmtBytes(2048)).toBe('2 KB');
    expect(fmtBytes(5 * 1024 * 1024)).toBe('5.0 MB');
  });
});
