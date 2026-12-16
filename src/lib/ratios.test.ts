import { describe, expect, it } from 'vitest';
import { RATIOS, SIZE_PRESETS, byId, displayLabel, parseCustom, ratioToken, ratioValue } from './ratios';

describe('parseCustom', () => {
  it.each([
    ['21:9', 21 / 9],
    ['2560x1440', 16 / 9],
    ['2560 × 1440', 16 / 9],
    ['4/3', 4 / 3],
    [' 16:9 ', 16 / 9],
    ['2.35:1', 2.35],
    ['2.35', 2.35],
    ['1X1', 1],
  ])('%s', (input, expected) => {
    expect(parseCustom(input)).toBeCloseTo(expected, 10);
  });

  it.each(['', 'abc', '0:9', '16:0', '-1', '0'])('rejects %j', (input) => {
    expect(parseCustom(input)).toBeNull();
  });
});

describe('ratioValue', () => {
  it('looks up presets', () => {
    expect(ratioValue('16:9', '', false)).toBeCloseTo(16 / 9);
  });
  it('inverts for portrait', () => {
    expect(ratioValue('16:9', '', true)).toBeCloseTo(9 / 16);
    expect(ratioValue('custom', '21:9', true)).toBeCloseTo(9 / 21);
  });
  it('is null for free, unknown ids and unparsable custom input', () => {
    expect(ratioValue('free', '', false)).toBeNull();
    expect(ratioValue('nope', '', false)).toBeNull();
    expect(ratioValue('custom', 'junk', false)).toBeNull();
  });
});

describe('ratioToken (filename {ratio})', () => {
  it.each([
    ['16:9', '', false, '16x9'],
    ['16:9', '', true, '9x16'],
    ['2.35:1', '', false, '2.35x1'],
    ['2.35:1', '', true, '1x2.35'],
    ['free', '', true, 'free'],
    ['a4', '', false, 'a4'],
    ['custom', '2560:1440', false, '2560x1440'],
    ['custom', ' 21 : 9 ', false, '21x9'],
    ['custom', '4/3', true, '3x4'],
    ['custom', '', false, 'custom'],
  ] as const)('%s %j portrait=%s → %s', (id, custom, portrait, expected) => {
    expect(ratioToken(id, custom, portrait)).toBe(expected);
  });

  it('never contains characters that are invalid in Windows filenames', () => {
    for (const r of RATIOS) {
      for (const portrait of [false, true]) {
        expect(ratioToken(r.id, '', portrait)).not.toMatch(/[<>:"/\\|?*]/);
      }
    }
  });
});

describe('displayLabel', () => {
  it('uses the preset label or the custom text', () => {
    expect(displayLabel('ig-portrait', '')).toBe('IG portrait 4:5');
    expect(displayLabel('custom', ' 21:9 ')).toBe('21:9');
    expect(displayLabel('custom', '')).toBe('Custom');
  });
});

describe('preset tables', () => {
  it('have unique ids and keyboard keys', () => {
    const ids = RATIOS.map((r) => r.id);
    expect(new Set(ids).size).toBe(ids.length);
    const keys = RATIOS.flatMap((r) => (r.key ? [r.key] : []));
    expect(new Set(keys).size).toBe(keys.length);
  });
  it('have positive ratios (free is the only null)', () => {
    for (const r of RATIOS) {
      if (r.id === 'free') expect(r.value).toBeNull();
      else expect(r.value).toBeGreaterThan(0);
    }
    expect(byId('free')?.value).toBeNull();
  });
  it('size presets are fractions in (0, 1]', () => {
    for (const p of SIZE_PRESETS) {
      expect(p.frac).toBeGreaterThan(0);
      expect(p.frac).toBeLessThanOrEqual(1);
    }
  });
});
