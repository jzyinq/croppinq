export interface Ratio {
  id: string;
  label: string;
  /** width / height in landscape orientation; null = free */
  value: number | null;
  group: 'standard' | 'paper' | 'social';
  key?: string;
}

export const RATIOS: Ratio[] = [
  { id: '1:1', label: '1:1', value: 1, group: 'standard', key: '1' },
  { id: '4:3', label: '4:3', value: 4 / 3, group: 'standard', key: '2' },
  { id: '3:2', label: '3:2', value: 3 / 2, group: 'standard', key: '3' },
  { id: '16:10', label: '16:10', value: 16 / 10, group: 'standard', key: '4' },
  { id: '16:9', label: '16:9', value: 16 / 9, group: 'standard', key: '5' },
  { id: '21:9', label: '21:9', value: 21 / 9, group: 'standard', key: '6' },
  { id: '2.35:1', label: '2.35:1', value: 2.35, group: 'standard', key: '7' },
  { id: '2.39:1', label: '2.39:1', value: 2.39, group: 'standard', key: '8' },
  { id: 'free', label: 'Free', value: null, group: 'standard', key: '9' },

  { id: 'letter', label: 'Letter', value: 11 / 8.5, group: 'paper' },
  { id: 'a4', label: 'A4', value: 297 / 210, group: 'paper' },
  { id: 'card', label: 'Credit card', value: 85.6 / 53.98, group: 'paper' },
  { id: 'golden', label: 'Golden', value: 1.6180339887, group: 'paper' },

  { id: 'ig-portrait', label: 'IG portrait 4:5', value: 4 / 5, group: 'social' },
  { id: 'ig-landscape', label: 'IG landscape 1.91:1', value: 1.91, group: 'social' },
  { id: 'story', label: 'Story 9:16', value: 9 / 16, group: 'social' },
  { id: 'fb-cover', label: 'FB cover', value: 820 / 312, group: 'social' },
  { id: 'x-header', label: 'X header 3:1', value: 3, group: 'social' },
];

export const SIZE_PRESETS = [
  { id: 'small', label: 'Small', frac: 0.5 },
  { id: 'medium', label: 'Medium', frac: 0.75 },
  { id: 'big', label: 'Big', frac: 0.9 },
  { id: 'max', label: 'Max', frac: 1 },
];

export function byId(id: string): Ratio | undefined {
  return RATIOS.find((r) => r.id === id);
}

/** Parse "21:9", "2560x1440", "2.35" → w/h or null when unparsable. */
export function parseCustom(s: string): number | null {
  const t = s.trim().toLowerCase();
  const m = t.match(/^(\d+(?:\.\d+)?)\s*[:x\/×]\s*(\d+(?:\.\d+)?)$/);
  if (m) {
    const a = parseFloat(m[1]);
    const b = parseFloat(m[2]);
    return a > 0 && b > 0 ? a / b : null;
  }
  const f = parseFloat(t);
  return Number.isFinite(f) && f > 0 ? f : null;
}

/** Effective w/h for an item, honouring custom + portrait. null = free. */
export function ratioValue(id: string, customRatio: string, portrait: boolean): number | null {
  let v: number | null;
  if (id === 'custom') v = parseCustom(customRatio);
  else v = byId(id)?.value ?? null;
  if (v == null) return null;
  return portrait ? 1 / v : v;
}

/** Filename token: "16x9", "2560x1440", "free". */
export function ratioToken(id: string, customRatio: string, portrait: boolean): string {
  let base: string;
  if (id === 'custom') base = customRatio.trim().replace(/[:\/×]/g, 'x').replace(/\s+/g, '') || 'custom';
  else if (id === 'free') return 'free';
  else {
    const r = byId(id);
    base = r ? r.id.replace(':', 'x') : id;
  }
  if (portrait) {
    const parts = base.split('x');
    if (parts.length === 2) base = `${parts[1]}x${parts[0]}`;
  }
  return base;
}

export function displayLabel(id: string, customRatio: string): string {
  if (id === 'custom') return customRatio.trim() || 'Custom';
  return byId(id)?.label ?? id;
}
