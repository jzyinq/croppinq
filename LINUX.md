# Building and testing croppInq on Linux

croppInq is developed on Windows, but nothing in the code is tied to it: Tauri, the Svelte UI and the
image pipeline are cross-platform. This page is the checklist for building it on a Linux machine and
checking it by hand. Release builds of the .deb, .rpm and AppImage come from GitHub Actions
(`.github/workflows/release.yml`) when a `v*` tag is pushed.

On Linux the app renders in **WebKitGTK** instead of WebView2, so the UI needs a once-over even where
the code is identical.

## Installing

| Distro | How |
|---|---|
| Arch / Manjaro / CachyOS / EndeavourOS | [`packaging/arch/`](packaging/arch/README.md): `cd packaging/arch/croppinq-git && makepkg -si` builds your clone; `packaging/arch/croppinq` builds the latest release |
| Debian / Ubuntu | `.deb` from GitHub Releases: `sudo apt install ./croppinq_*_amd64.deb` |
| Fedora / openSUSE | `.rpm` from GitHub Releases: `sudo dnf install ./croppinq-*.x86_64.rpm` |
| Any other | `.AppImage` from GitHub Releases: `chmod +x croppinq_*.AppImage`, then run it. Needs FUSE 2 (`fuse2` / `libfuse2`); without it run with `APPIMAGE_EXTRACT_AND_RUN=1` |
| Anything | build from source (below) |

## 1. System packages

Tauri 2 needs WebKitGTK 4.1 and a few build libraries.

**Debian / Ubuntu (22.04+)**

```bash
sudo apt update
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file \
  libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
```

**Fedora**

```bash
sudo dnf check-update
sudo dnf install webkit2gtk4.1-devel openssl-devel curl wget file libappindicator-gtk3-devel librsvg2-devel libxdo-devel
sudo dnf group install "c-development"
```

**Arch**

```bash
sudo pacman -Syu
sudo pacman -S --needed webkit2gtk-4.1 base-devel curl wget file openssl appmenu-gtk-module libappindicator-gtk3 librsvg xdotool
```

Other distros: see Tauri's prerequisites page, <https://v2.tauri.app/start/prerequisites/#linux>.

## 2. Rust and Node

- **Rust**: stable via rustup (`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`).
  The crate uses edition 2024, so Rust 1.85 or newer.
- **Node**: the latest LTS, with npm.

## 3. Build and run

```bash
git clone https://github.com/jzyinq/croppinq.git
cd croppinq
npm ci

npm run check                     # svelte-check
npm test                          # Vitest (crop geometry, ratios)
npm run build                     # frontend, needed once before cargo test
(cd src-tauri && cargo test)      # Rust tests (JPEG quality, PNG, output paths incl. non-ASCII names)
npm run tauri dev                 # run the app with hot reload
npm run tauri build               # release bundles
```

`cargo test` needs the frontend built once (`npm run build`), because Tauri embeds `build/` at compile
time. `npm run tauri dev` / `build` do that for you.

`npm run tauri build` puts the bundles in `src-tauri/target/release/bundle/`:

| Folder | What | Install / run |
|---|---|---|
| `deb/` | Debian/Ubuntu package | `sudo apt install ./croppinq_*.deb` |
| `rpm/` | Fedora/openSUSE package | `sudo dnf install ./croppinq-*.rpm` |
| `appimage/` | Portable single file | `chmod +x croppinq_*.AppImage && ./croppinq_*.AppImage` |

Building only one format: `npm run tauri build -- --bundles deb` (or `rpm`, `appimage`).
AppImage builds download `linuxdeploy` on first run, so they need network access.

## 4. Manual test checklist

Use a mix of files: a large JPEG (e.g. a 3440×1440 screenshot), a phone photo with EXIF rotation, a PNG,
and a file whose path has spaces and non-ASCII characters (e.g. `~/Obrazy/zrzut ekranu ż.jpg`).

- [x] App window opens, fonts and dark/light theme look right
- [x] **Add** button opens the file dialog and loads images
- [x] Drag & drop from the file manager (Nautilus / Dolphin; tested in Dolphin) loads images, and the "Drop to add"
      overlay disappears after the drop or when the drag leaves the window
- [x] Main image and filmstrip thumbnails display (they go through the custom `preview://` protocol;
      a blank image here means `src-tauri/src/protocol.rs` doesn't decode Linux paths correctly)
- [x] Path with spaces / non-ASCII characters displays and saves
- [x] EXIF-rotated photo shows the right way up, and the crop lands where the frame was
- [x] Crop frame: move, resize handles, arrow-key nudge, ratio presets, portrait flip
- [x] Save next to original → file appears as `name_16x9.jpg`, opens fine, never overwrites the source
- [x] Save into a chosen folder works
- [x] Saved JPEG keeps EXIF and looks like the source quality (compare file sizes)
- [x] **Show in folder** / **Open folder** in the toast opens the file manager
- [x] Ctrl+V with files copied in Dolphin / Nautilus adds them (tested in Dolphin)
- [x] Ctrl+V with a screenshot on the clipboard (tested with Spectacle) adds it as
      `/tmp/croppinq/pasted-<UTC time>.png`
- [x] Keyboard shortcuts: Ctrl+O (add), Ctrl+V (paste), Enter / Ctrl+Enter (save / save all),
      PageUp / PageDown (previous / next image)
- [x] HiDPI / fractional scaling: frame handles line up with the pointer
- [x] Wayland session behaves (CachyOS, KDE Plasma, Dec 2026)
- [ ] X11 session behaves (if available: `GDK_BACKEND=x11 ./croppInq…` forces X11)

## Tested so far

- CachyOS (Arch), KDE Plasma, Wayland, Dec 30 2026: the full manual checklist above passes on Wayland —
  add dialog, `preview://` thumbnails (including non-ASCII paths), EXIF rotation, crop frame, both save
  modes, EXIF and quality of the saved file, "Show in folder", keyboard shortcuts and HiDPI are all good.
  `npm run tauri build` also produces all three bundles for v0.3.0 (.deb 3.2 MiB, .rpm 3.2 MiB,
  AppImage 110 MiB); the .deb carries the binary, `croppinq.desktop` and the hicolor icons.
  Remaining for Linux support: an X11 session pass.
- CachyOS (Arch), KDE Plasma, Wayland, Dec 2026: builds and all tests pass; app runs; paste (files and
  screenshots) and drag & drop work. The `xdotool`, `libappindicator-gtk3` and `appmenu-gtk-module`
  packages weren't installed and weren't needed to build.

## Known gaps on Linux

- Pasted screenshots go to `/tmp/croppinq/`, which is cleared on reboot. A crop saved "next to
  original" from a pasted screenshot ends up there too, so use folder mode for those.
- If the window is blank or flickers on some NVIDIA / Wayland setups, try
  `WEBKIT_DISABLE_DMABUF_RENDERER=1 npm run tauri dev`. That's a WebKitGTK issue, not croppInq's.

Report anything that fails with the distro, desktop (GNOME/KDE…), Wayland or X11, and the
terminal output of `npm run tauri dev`.
