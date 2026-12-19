# croppinq

Fast, local photo cropping. Drop in JPEGs or PNGs, pick an aspect ratio, drag the frame, see exactly what the saved file will look like, save — or queue a batch and save them all at once. Nothing leaves your machine.

Built with [Tauri 2](https://tauri.app/) (Rust) and Svelte 5. Website: [cropp.inq.pm](https://cropp.inq.pm).

## Install

Download it from the [latest release](https://github.com/jzyinq/croppinq/releases/latest):

| Platform | Files |
|---|---|
| Windows | `.msi` or `-setup.exe` |
| Debian, Ubuntu | `.deb` |
| Fedora, openSUSE | `.rpm` |
| Other Linux | `.AppImage` |

On Arch-based distros, build it from a clone: `cd packaging/arch/croppinq-git && makepkg -si` (see [`packaging/arch/`](packaging/arch/README.md)).

## Features

- Aspect ratios: 1:1, 4:3, 3:2, 16:10, 16:9, 21:9, 2.35:1, 2.39:1, free, paper sizes, social presets, and custom (`21:9` or `2560x1440`); landscape/portrait flip
- Crop size presets (Small/Medium/Big/Max), slider, exact pixel size
- Drag to move, 8 resize handles (ratio-locked), click anywhere to jump the frame, arrow-key nudging
- Guides: thirds, golden ratio, diagonals
- Live outcome preview of the saved file
- Queue: drag & drop, file dialog, paste files copied in Explorer / Dolphin / Nautilus, paste a screenshot straight from the clipboard (saved as a PNG in the temp folder), or pasted paths
- Save next to the original (`name_16x9.jpg`) or into a fixed folder keeping the filename; "Apply to all" + "Save all"
- Pixel-exact crops, no resampling
- JPEG output re-uses the **source file's own quantization tables**, chroma subsampling and progressive mode, so quality matches the input; EXIF and ICC profile are carried over
- PNG stays lossless

## Develop

```bash
npm install
npm run tauri dev
```

The UI also runs in a plain browser (`npm run dev`) with a canvas-based fallback for saving — handy for layout work.

## Build

```bash
npm run tauri build
```

## Tests

```bash
npm test                     # Vitest: crop geometry + ratio parsing (src/lib/*.test.ts)
npm run build                # once: Tauri embeds the built frontend at compile time
cd src-tauri && cargo test   # Rust: JPEG quality matching, PNG, output paths
```

One Rust test needs a local Ultra HDR screenshot and is skipped by default; run it with `cargo test -- --ignored`.

GitHub Actions runs the tests on every push to `main` and on pull requests (`.github/workflows/ci.yml`).

See [LINUX.md](LINUX.md) for building on Linux and a manual test checklist.

## Releasing

1. Set the new version in `package.json`, `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json`, update the lockfiles (`npm install`, `cargo check`), and commit to `main`.
2. Tag it and push the tag: `git tag v1.2.3 && git push origin v1.2.3`.
3. The release workflow (`.github/workflows/release.yml`) runs the tests and builds the Windows and Linux packages, then publishes a [GitHub Release](https://github.com/jzyinq/croppinq/releases). If anything fails, the release stays a draft.

## Known limitations

- Ultra HDR JPEGs: the gain map is not carried over; output is SDR (the app shows a badge and a warning)
- EXIF is dropped when the source had a rotation tag (rotation is baked into the pixels instead)
- No lossless MCU-aligned JPEG cropping yet: each save is one re-encode at matched quality
- PNG ancillary chunks (ICC, text) are not preserved

## License

MIT, see [LICENSE](LICENSE).
