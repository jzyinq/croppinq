// Turning pasted clipboard text into image file paths.

const IMAGE_EXT = /\.(jpe?g|png)$/i;

/** `file:///home/a%20b.jpg` → `/home/a b.jpg`; `file:///C:/x.jpg` → `C:/x.jpg`. Null if not a local file URI. */
export function fileUriToPath(uri: string): string | null {
  const m = /^file:\/\/([^/]*)(\/.*)$/i.exec(uri);
  if (!m) return null;
  const host = m[1];
  if (host && host.toLowerCase() !== 'localhost') return null;
  let path: string;
  try {
    path = decodeURIComponent(m[2]);
  } catch {
    return null;
  }
  // Windows drive letter: /C:/… → C:/…
  if (/^\/[a-zA-Z]:\//.test(path)) path = path.slice(1);
  return path;
}

/**
 * Image paths from pasted text: one per line, optionally quoted, plain paths or
 * `file://` URIs (what Linux file managers put on the clipboard). Lines starting
 * with `#` are comments in `text/uri-list` and are skipped.
 */
export function pathsFromText(text: string): string[] {
  const out: string[] = [];
  for (const line of text.split(/\r?\n/)) {
    let l = line.trim().replace(/^["']|["']$/g, '');
    if (!l || l.startsWith('#')) continue;
    if (/^file:/i.test(l)) {
      const p = fileUriToPath(l);
      if (!p) continue;
      l = p;
    }
    if (IMAGE_EXT.test(l)) out.push(l);
  }
  return out;
}
