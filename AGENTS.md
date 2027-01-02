# AGENTS.md — croppInq

Guide for AI agents (and humans) working on this repo. Read this before touching code.

## What this is

A desktop app for cropping photos quickly and locally. Typical use: take ultrawide (3440×1440) game screenshots, crop them to 16:9, save next to the original or into a dedicated folder. No network, no resampling, output quality matches input.

Stack: **Tauri 2** (Rust backend, WebView2/WebKit frontend host) + **SvelteKit in SPA mode** with **Svelte 5 runes** + TypeScript. Package manager: npm. Multiplatform target (Windows is the primary dev machine).

## Layout

```
cropper/
├── src/                       # frontend (SvelteKit, ssr = false)
│   ├── app.css                # design tokens (dark default, [data-theme=light]) + base styles
│   ├── app.html
│   ├── routes/
│   │   ├── +layout.ts         # ssr=false
│   │   ├── +layout.svelte     # imports app.css, applies theme, persists settings
│   │   └── +page.svelte       # shell layout, global keyboard/paste/drop handling, empty state
│   └── lib/
│       ├── types.ts           # shared TS types (mirror the Rust serde structs)
│       ├── ratios.ts          # aspect-ratio + size presets, custom ratio parsing, filename tokens
│       ├── paths.ts           # pasted text → image paths (plain paths and file:// URIs)
│       ├── geometry.ts        # pure crop math: makeCrop / clampCrop / moveCrop / resizeCrop
│       ├── api.ts             # invoke() wrappers, preview URLs, dialogs + a browser-only fallback
│       ├── state.svelte.ts    # the single app store (class with $state/$derived) — all mutations live here
│       └── components/
│           ├── Stage.svelte     # image + draggable/resizable crop frame + guides
│           ├── Panel.svelte     # right side: file info, size inputs, outcome preview, ratios, size, guides, output
│           ├── Filmstrip.svelte # bottom queue with thumbnails + crop rect overlay
│           ├── TopBar.svelte    # brand, Add / Paste / theme / shortcuts help
│           ├── Wordmark.svelte  # Inq wordmark: stem + speech-bubble capsule
│           └── Toasts.svelte
├── src-tauri/                 # Rust backend
│   ├── src/
│   │   ├── lib.rs             # Tauri builder, commands, preview:// protocol registration
│   │   ├── clipboard.rs       # copied file lists (Windows CF_HDROP, Linux text/uri-list via GTK), text + pasted screenshots → temp PNG
│   │   ├── imaging.rs         # probe(), load_oriented(), save_crop(), output-path resolution, tests
│   │   ├── jpeg_meta.rs       # JPEG header sniffing: DQT tables, SOF sampling/progressive, MPF
│   │   └── protocol.rs        # preview:// handler: raw file bytes or cached thumbnails
│   ├── capabilities/default.json  # permissions for the main window
│   ├── tauri.conf.json        # window size/title, dev/build commands
│   ├── tauri.linux.conf.json  # Linux-only overrides: lowercase productName, icons, .deb/.rpm desktop file
│   ├── Cargo.toml
│   └── tests/fixtures/        # sample JPEG used by cargo tests
├── packaging/
│   ├── linux/croppinq.desktop # menu entry shared by Linux packages (name = window app ID `croppinq`)
│   └── arch/              # croppinq-git/ (local clone) and croppinq/ (v* tag) PKGBUILDs; see packaging/arch/README.md
└── static/                    # favicon only — do NOT leave test images here, they ship in the bundle
```

## How it works (data flow)

1. **Adding photos.** Paths arrive via Tauri's native drag-drop event (`onDragDropEvent`), the file dialog (`plugin-dialog`), or paste. Paste tries, in order: `clipboard_paths` (copied files: CF_HDROP on Windows, `text/uri-list` via GTK on Linux), `clipboard_image` (screenshot pixels, written as `pasted-<UTC time>.png` into `<temp>/croppinq/` and added like any file), then `clipboard_text` lines (plain paths or `file://` URIs ending in .jpg/.png, see `paths.ts`). The clipboard commands are sync on purpose: Tauri runs sync commands on the main thread, which GTK's clipboard needs. `app.addPaths()` calls `probe_images` (Rust) which returns `ImageInfo` per file: oriented width/height, format, file size, and for JPEGs a `JpegInfo` (estimated quality, subsampling, progressive, MPF flag). Each becomes an `Item` with its own crop, ratio, portrait flag and size fraction.

2. **Displaying.** The webview loads the *original* file through the custom `preview://` scheme (`convertFileSrc(path, 'preview')`). The browser honours EXIF orientation automatically; Rust applies the same orientation on decode, so pixel coordinates agree. Thumbnails use `preview://…?thumb=256`, generated and cached in `protocol.rs`.

3. **Editing.** All crop coordinates are **integers in source-pixel space**. `Stage.svelte` converts pointer deltas by the display scale and calls `app.setCrop()`; the math is in `geometry.ts` and is pure/testable. Ratio or size changes recompute the crop around its current centre (`AppState.recompute`). `sizeFrac` is the crop width as a fraction of the largest crop that fits at that ratio.

4. **Saving.** `app.saveItem()` expands the suffix template (`{ratio}`, `{w}`, `{h}`) and calls `save_crop` (Rust): decode → apply orientation → `crop_imm` → encode → write. Output path is resolved in Rust (`resolve_output`): never overwrites the source, appends ` (n)` on conflict unless `overwrite` is set.

### JPEG quality matching (important)

`jpeg_meta::sniff` parses the DQT segments (de-zigzagged to natural order) and the SOF component sampling. `encode_jpeg` feeds those exact tables to `jpeg-encoder` as `QuantizationTableType::Custom`, with the same `SamplingFactor` and progressive flag. Result: the re-encoded crop has byte-identical quant tables to the source — that is what "match quality" means here. `img-parts` then copies EXIF and ICC from the source. Tests in `imaging.rs` assert this on a Steam (4:2:0, q90) fixture and, if present on disk, on an Nvidia Ultra HDR file (4:4:4 + ICC).

### Browser fallback

`api.isTauri` is false when `window.__TAURI_INTERNALS__` is absent. Then `addFiles(File[])` + `probeFile` + `saveCropBrowser` (canvas → download) let the UI run under plain `npm run dev` for layout work. Keep this working; it is how the UI gets previewed without a native window.

## Conventions

- **State mutations only through `AppState` methods** (`state.svelte.ts`). Components read `app.*` and call methods; they don't poke `item.crop` directly. Exception: trivial settings toggles bound with `bind:` in Panel.
- Svelte 5 runes everywhere (`$state`, `$derived`, `$props`, `$effect`); no legacy `export let`, no stores.
- TS types in `types.ts` mirror the Rust structs; Rust uses `#[serde(rename_all = "camelCase")]` where the struct has multi-word fields. Keep them in sync when adding fields.
- Rust commands that do I/O or decoding run inside `tauri::async_runtime::spawn_blocking`.
- Images are never passed through IPC as pixel data — only paths and crop rects. The webview gets pixels via `preview://`.
- Styling: CSS custom properties from `app.css`; component-scoped `<style>` blocks; no CSS framework. Accent colour is the amber `--accent`; neutral greys are untinted on purpose so they don't bias how photos look.
- Brand follows the Inq design system: the top bar shows `Wordmark.svelte` (stem in Roboto Slab 800 + the Inq speech-bubble capsule, `--capsule` / `--capsule-letters`, which swap with the theme). Don't edit the capsule SVG paths. Fonts are bundled via `@fontsource` packages imported in `+layout.svelte` (`--font-display` Roboto Slab, `--font-ui` Geist Sans, `--font-mono` Geist Mono); the app must never fetch fonts from the web.
- Keyboard shortcuts are registered in one place: `onKey` in `+page.svelte`. Add new ones there and to the help popover in `TopBar.svelte`.
- Settings persist to `localStorage` under `croppinq.settings.v1`; bump the key if the shape changes incompatibly.
- Naming: the display name is **croppInq** (window title, productName, top-bar wordmark, docs). Code, package, crate and file names use lowercase `croppinq`. The app ID is `com.inq.croppinq` (author: Inq). The repo folder is still `cropper/`.

## Commands

```bash
npm install                 # once
npm run tauri dev           # native app with hot reload (starts vite on :1420 first)
npm run dev                 # UI only in a browser (fallback mode)
npm run check               # svelte-check (type errors)
npm test                    # Vitest unit tests for pure TS (src/lib/*.test.ts: geometry, ratios)
cd src-tauri && cargo test  # Rust unit tests (JPEG round-trip, PNG, output paths); -- --ignored adds the local Ultra HDR sample
npm run tauri build         # release bundle → src-tauri/target/release/bundle/
```

`cargo test` needs `build/` to exist (Tauri embeds it at compile time): run `npm run build` once first.

CI: `.github/workflows/ci.yml` runs tests only, on pushes to main and PRs: `npm run check`, `npm test`, `cargo test --locked` on Ubuntu, plus `cargo test --locked` on Windows (keeps Windows-only code compiling). `.github/workflows/release.yml` builds installers only on a `v*` tag: Windows MSI + NSIS and Linux .deb / .rpm / AppImage (on ubuntu-22.04 for older glibc), all attached to one draft GitHub Release that is published automatically once CI (run again on the tag) and every build pass; it fails first if the tag doesn't match the version in `package.json` / `Cargo.toml` / `tauri.conf.json`. A manual run of the Release workflow builds the same files as run artifacts without a release. Keep `Cargo.lock` and `package-lock.json` committed — CI uses `--locked` / `npm ci`. Linux packaging: `src-tauri/tauri.linux.conf.json` is merged over `tauri.conf.json` on Linux builds only. It sets `productName` to lowercase `croppinq` (so the .deb/.rpm package, the AppImage file and `croppinq.desktop` all match the window's app ID; the visible name stays croppInq via the window title and the desktop file), uses standard-size icons, and points .deb/.rpm at `packaging/linux/croppinq.desktop`. Arch PKGBUILDs are in `packaging/arch/`.

`npm run tauri dev` binds vite to 127.0.0.1:1420 with `strictPort`; a second dev server on that port will fail. Windows shows a firewall prompt for Node on first run — it's the dev server, not the app; cancelling is fine.

## Gotchas

- `Cargo.toml` sets `[profile.dev.package."*"] opt-level = 2` so image decoding isn't painfully slow in debug builds. Keep it.
- `jpeg-encoder` expects quant tables in **natural** order; JPEG files store them in **zig-zag** order. `jpeg_meta.rs` does the conversion — don't pass raw DQT bytes through.
- `jpeg-encoder` ignores the `quality` argument when custom tables are supplied; quality is only used as a fallback when sniffing fails.
- When the source has an EXIF orientation ≠ 1, pixels are rotated on decode and EXIF is **dropped** (otherwise viewers would rotate twice). A warning is returned in `SaveResult.warnings`.
- Ultra HDR / MPF JPEGs (Nvidia HDR screenshots converted with a gain map): the gain map is not carried over in v0.1; output is SDR. The UI shows a badge from `JpegInfo.mpf`.
- `preview://` on Windows resolves to `http://preview.localhost/<percent-encoded path>`; the handler percent-decodes `uri.path()`. Query `?thumb=N` selects thumbnail mode.
- Capabilities: new plugin calls from the frontend need a permission in `src-tauri/capabilities/default.json` or they fail at runtime with a "not allowed" error.
- Don't put sample images in `static/` — everything there ends up in the bundle. Test fixtures go to `src-tauri/tests/fixtures/`.

## Roadmap / open ideas

- Carry Ultra HDR gain maps through a crop (crop the MPF secondary image consistently, rebuild the container).
- Lossless MCU-aligned JPEG cropping (jpegtran-style) for the 8/16-px-aligned case.
- Preserve PNG ancillary chunks (ICC, text).
- Drag-to-reorder in the filmstrip; per-item output overrides.
