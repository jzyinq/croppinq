export interface JpegInfo {
  quality: number;
  progressive: boolean;
  subsampling: string;
  mpf: boolean;
}

export interface ImageInfo {
  path: string;
  dir: string;
  name: string;
  stem: string;
  ext: string;
  width: number;
  height: number;
  format: 'jpeg' | 'png';
  fileSize: number;
  oriented: boolean;
  jpeg: JpegInfo | null;
}

export interface ProbeResult {
  path: string;
  info: ImageInfo | null;
  error: string | null;
}

export interface Crop {
  x: number;
  y: number;
  w: number;
  h: number;
}

export type Status = 'idle' | 'saving' | 'saved' | 'error';

export interface Item {
  id: string;
  info: ImageInfo;
  url: string;
  thumbUrl: string;
  crop: Crop;
  ratioId: string;
  portrait: boolean;
  sizeFrac: number;
  status: Status;
  savedPath?: string;
  error?: string;
  /** browser-only fallback: the dropped File */
  file?: File;
}

export type OutputMode = 'beside' | 'folder';

export interface OutputSettings {
  mode: OutputMode;
  folder: string | null;
  suffixBeside: string;
  suffixFolder: string;
  overwrite: boolean;
}

export type Grid = 'none' | 'thirds' | 'golden' | 'diagonals';

export interface Settings {
  output: OutputSettings;
  ratioId: string;
  portrait: boolean;
  sizeFrac: number;
  customRatio: string;
  grid: Grid;
  theme: 'dark' | 'light';
}

export interface SaveRequest {
  path: string;
  crop: Crop;
  output: { mode: OutputMode; folder: string | null; suffix: string; overwrite: boolean };
}

export interface SaveResult {
  outPath: string;
  bytes: number;
  width: number;
  height: number;
  warnings: string[];
}

export interface Toast {
  id: number;
  text: string;
  kind: 'info' | 'ok' | 'error';
  action?: { label: string; run: () => void };
}
