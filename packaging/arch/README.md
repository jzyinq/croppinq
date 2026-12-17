# Arch Linux packages

Two PKGBUILDs that install the same files:

| Folder | Builds from | Use it when |
|---|---|---|
| [`croppinq-git/`](croppinq-git/PKGBUILD) | **your local clone**: the last commit on the checked-out branch | now: works with a private repo, no tag needed |
| [`croppinq/`](croppinq/PKGBUILD) | the `v$pkgver` tag tarball from GitHub, checksum-verified | once the repo is public; this is the one for the AUR |

Installed files:

| Path | What |
|---|---|
| `/usr/bin/croppinq` | the app |
| `/usr/share/applications/croppinq.desktop` | menu entry (from `packaging/linux/`) |
| `/usr/share/icons/hicolor/{32x32,128x128,256x256,512x512,scalable}/apps/croppinq.*` | icons |

The desktop file, icon and `StartupWMClass` are all named `croppinq`, because that is the window's
Wayland app ID / X11 class (Tauri's `enable_gtk_app_id` is off, so GTK uses the binary name).
Keep them in sync if that changes.

## Prerequisites

```bash
sudo pacman -S --needed base-devel git rustup nodejs npm webkit2gtk-4.1
rustup default stable        # skip if you already have a Rust toolchain
```

makepkg checks build dependencies against **pacman**, so it needs the `rustup` (or `rust`) package
to count `cargo` as installed. If Rust came from the rustup install script (`~/.cargo`), either
install the `rustup` package (it reuses your existing `~/.rustup` toolchains) or pass `-d`
(`makepkg -d -si`) to skip the dependency check.

## Install from your local clone (croppinq-git)

```bash
cd packaging/arch/croppinq-git
makepkg -si                  # builds (a few minutes: release LTO), runs tests, installs
```

- Only **committed** changes are built; commit first. The branch is whichever one is checked out.
- Version looks like `0.3.0.r12.g1a2b3c4` (app version, commit count, commit hash), so pacman sees
  each new commit as an upgrade. Re-run `makepkg -si` to update.
- `makepkg --nocheck -si` skips the test run.
- makepkg rewrites the `pkgver=` line in `croppinq-git/PKGBUILD` on every build (normal for `-git`
  packages). Don't commit that; `git checkout packaging/arch/croppinq-git/PKGBUILD` undoes it.

## Install a release (croppinq), once the repo is public

```bash
mkdir croppinq-pkg && cd croppinq-pkg
curl -LO https://raw.githubusercontent.com/jzyinq/croppinq/main/packaging/arch/croppinq/PKGBUILD
makepkg -si
```

The two packages conflict with each other; installing one replaces the other.
Uninstall: `sudo pacman -R croppinq` (or `croppinq-git`).

## Releasing a new version

1. Bump the version in `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`,
   `src-tauri/Cargo.lock` and `src-tauri/tauri.conf.json`, commit, push.
2. Tag and push, e.g. `git tag v0.3.0 && git push origin v0.3.0` (the Release workflow builds the Windows and
   Linux installers into a draft GitHub Release).
3. In `croppinq/PKGBUILD`: set `pkgver`, reset `pkgrel=1`, then `updpkgsums` to replace `SKIP`
   with the tarball's sha256. Commit.

## Testing the release PKGBUILD before tagging

Pack the working tree like GitHub's tag tarball and build from it (makepkg uses a local file with
the source's name instead of downloading):

```bash
v=$(sed -n 's/^pkgver=//p' packaging/arch/croppinq/PKGBUILD)
T=/tmp/croppinq-pkgtest; rm -rf $T; mkdir -p $T; cp packaging/arch/croppinq/PKGBUILD $T/
git ls-files -co --exclude-standard -z \
  | tar --null -T - --transform "s,^,croppinq-$v/," -czf $T/croppinq-$v.tar.gz
cd $T && makepkg -f
```

## AUR

Not published yet. When the repo is public: `croppinq/` goes to `ssh://aur@aur.archlinux.org/croppinq.git`
with real checksums (step 3 above) and a `.SRCINFO` (`makepkg --printsrcinfo > .SRCINFO`). An AUR
`croppinq-git` would need its `source` switched from the local path to
`git+https://github.com/jzyinq/croppinq.git`. Add a `LICENSE` file to the repo before publishing.
