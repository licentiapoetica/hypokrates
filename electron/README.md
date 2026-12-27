# Electron packaging and update metadata

## Development

`pnpm --dir electron dev` runs the app against the Vite dev server, without packaging anything:

- Changes in `src/` show up live.
- Changes in `electron/src/` restart the app.
- Changes in `crates/` or `vendor/` need `pnpm --dir electron dev --core`, which compiles the Rust core first.

It uses the identity `io.github.licentiapoetica.hypokrates.dev`, so it can run beside an installed app and
needs its own sign-in. It doesn't register link schemes. Closing the window stops the dev server.

## Packaging

Build the web assets with `pnpm build`, then run
`pnpm --dir electron package --linux`, `--mac` or `--win`. On FreeBSD, `--linux dir -c.electronDist=/usr/local/share/electron45` packages
against the system Electron.
Set `VERSION` to override the root package version. macOS builds include a DMG and an update ZIP.
For a stable package, build the web assets and package with `HYPOKRATES_BUILD_FLAVOR=stable`.

To build `Hypokrates Sandboxed`, run `HYPOKRATES_BUILD_FLAVOR=stable pnpm build`, then
`pnpm --dir electron package --sandboxed --mac`. It uses the MAS runtime with App Sandbox
and Hardened Runtime. Signing requires the team's Developer ID Application certificate;
pass `-c.mac.identity=YOUR_TEAM_ID` to use another team.

Packages are written to `electron/release/sandboxed`. The app stores data in its own
`io.github.licentiapoetica.hypokrates.sandboxed` container and requires a fresh login. Update by installing
a new DMG. It shares stable's link schemes; macOS must route links to the app you are
using.

`package.mjs` picks `electron-builder.stable.yml` or `electron-builder.nightly.yml`, both
extending `electron-builder.yml`, from `HYPOKRATES_BUILD_FLAVOR`: only `stable` builds the stable
package. Stable builds use the identity (`io.github.licentiapoetica.hypokrates`) and its data directory;
nightlies use (`io.github.licentiapoetica.hypokrates.next.nightly`) and install alongside
stable as `Hypokrates Nightly`.

Sign-in opens the system browser and returns to a one-shot listener on `127.0.0.1`
(RFC 8252 loopback redirect).

Link schemes are unchanged by app renames: stable uses `io.github.licentiapoetica.hypokrates` and `hypokrates`;
nightly uses `io.github.licentiapoetica.hypokrates.next`, not `io.github.licentiapoetica.hypokrates.next.nightly`.
Flatpak, deb and rpm declare them in their desktop entry. Only AppImage, tarball and
`pnpm --dir electron start` runs register a handler in `~/.local/share/applications` at startup.

The app only looks for updates when the build sets `VITE_UPDATE_FEED`, the base URL of your
release files. It reads `<feed>/latest/` for stable and `<feed>/nightly/` for nightly builds.

Packaging generates `latest-mac.yml`, `latest-linux.yml`, `latest-linux-arm64.yml` and `latest.yml` (Windows); versions containing
`-nightly.` use `nightly` instead of `latest`. `--publish never` disables
electron-builder uploads but still generates these manifests.

The main process uses `electron-updater` with the feed for the channel chosen in
Settings → About. Stable macOS releases are signed and notarized, so they can install updates. Nightlies built without the signing secrets are unsigned and cannot.
Pass `-c.extraMetadata.autoUpdate=false` to disable it.

## Proxy

Pass Chromium's `--proxy-server` switch:

```sh
# Linux
hypokrates --proxy-server=socks5://127.0.0.1:9050
# macOS
open -a Hypokrates --args --proxy-server=socks5://127.0.0.1:9050
# Windows
Hypokrates.exe --proxy-server=socks5://127.0.0.1:9050
```

It applies to the window and the Hypokrates core. `socks5://` resolves host names on the proxy,
`socks://` is SOCKS4 and `host:port` is an HTTP proxy. Credentials and per-scheme rules
(`http=a:1;https=b:2`) are not supported, and the core refuses to start with the latter.

Calls use WebRTC over UDP, which SOCKS does not carry. Set Settings → Calls → Network interfaces
for calls to "Only through a proxy" to keep them off the direct route.

## HEVC video on Linux

Chromium has no software HEVC decoder, so HEVC videos only play when the GPU decodes them through
VA-API, otherwise the timeline offers a download. Check that the driver decodes HEVC:

```sh
vainfo 2>/dev/null | grep HEVC | grep VAEntrypointVLD
```

NVIDIA needs [nvidia-vaapi-driver](https://github.com/elFarto/nvidia-vaapi-driver). If `vainfo`
lists HEVC but videos still don't play, launch with `--enable-features=VaapiIgnoreDriverChecks`.
