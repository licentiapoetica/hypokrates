# Hypokrates

A Matrix client, forked from Sable at `28ec33ccb` (2026-12-20). SvelteKit frontend, Rust core.
The Android and iOS apps, the self-hosted server mode, Sentry, widgets and integrations, calendar
and forum views, per-message profile sending, GIF search, social embeds other than YouTube, location sharing and maps
were removed on purpose. Forum and calendar rooms open as normal rooms, and profiles that bridges put
on incoming messages still show.
The internal `sable` names (crates, `sable-app:`, `sable:*` messages, CSS hooks) were kept on purpose.

## Layout

- `src/`: the frontend. Features are in `src/lib/features/`, shared UI in `src/lib/ui/`.
- `src/transport/`: how the UI reaches the core: a WASM worker on the web, or the native core in Electron.
- `crates/sable-core`: sync, encryption, timeline and everything else that touches the Matrix SDK.
- `crates/sable-model`: pure logic with no I/O. The page also calls it synchronously, as WASM.
- `electron/`: the desktop app.
- `vendor/`: bundled forks, including the Matrix Rust SDK. Sources and revisions are in `CREDITS.md`.
- `docs/`: `TESTING.md`, `session-lifecycle.md`, `theming.md` and more.

## Commands

`.mise/config.toml` has the full task list. Without mise, run these directly:

| Task                    | Command                                                                                                                             |
| ----------------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| Run in the browser      | `pnpm dev` (builds the WASM core first)                                                                                             |
| Rebuild the core        | `pnpm wasm:dev`                                                                                                                     |
| Frontend tests          | `pnpm exec vitest run --project node --project happy-dom`                                                                           |
| Script tests            | `node --test scripts/lib/*.test.mjs scripts/build/*.test.mjs`                                                                       |
| Type check              | `pnpm check`                                                                                                                        |
| Lint and format         | `pnpm lint`, `pnpm stylelint`, `pnpm fmt`, `cargo fmt --all`                                                                        |
| Rust tests              | `cargo test --locked -p sable-core -p sable-model`                                                                                  |
| Desktop app, hot reload | `pnpm --dir electron dev` (`--core` also rebuilds the Rust core)                                                                    |
| Desktop app             | `pnpm --dir electron start`                                                                                                         |
| Package the desktop app | `pnpm build`, then `pnpm --dir electron package --linux AppImage`, both with `SABLE_BUILD_FLAVOR=stable` and `VITE_APP_VERSION` set |

- `sable-core` takes minutes to compile and has used over 10 GB of memory. Limit jobs with `-j`,
  and add `--config profile.dev.debug=false` to use less. It refuses to build at `opt-level = 0`.
- The hot-reload desktop app has its own profile, so it needs its own sign-in. Changes in `src/` show
  live, changes in `electron/src/` restart it, and changes in `crates/` need a restart with `--core`.
- Set `LC_ALL=en_US.UTF-8` for the frontend tests. Some compare dates and fail in other locales.
- Missing exports from `src/generated/wasm` mean the WASM build is stale. Run `pnpm wasm:dev`.

## Generated files: never edit by hand

- `src/generated/protocol.ts`, after changing Rust protocol types:
  `cargo run --locked -p sable-core --example generate-types --features typegen`
- `docs/settings.md` and `static/*.schema.json`, after changing settings or config:
  `pnpm exec vitest run --project node src/lib/config/config-reference.test.ts -u`

## Rules

- **Don't rename `moe.sable.*` data keys**, such as `moe.sable.app.bio` or `moe.sable.next.settings`,
  or `gay.fomx.biography`. They are stored in accounts and shared with other clients, so renaming
  them loses users' data. The app's own ID is `io.github.licentiapoetica.hypokrates`.
- **The app ID is in many places**: the Electron configs, packaging, OAuth redirects, link schemes
  and escaped regexes. Change them together.
- **No default may contact upstream's servers.** Optional services stay off until configured.
- **Only the YouTube player may be framed.** Its origin is in `csp.json`, `src/lib/features/room/media/youtube.ts`
  and `electron/src/youtube.ts`. In encrypted rooms, nothing loads from YouTube before play unless the user opts in.
- **Pronouns stay.** Supporter features, animal identity, and pride and flag icons were removed
  on purpose. Don't bring them or the removed features above back when porting upstream code.
- Rust warnings are errors and Clippy pedantic is on. `#[allow]` is denied; use `#[expect]` with a reason.
- UI text goes in `src/locales/en.json`, not in components.
- Don't change lockfile versions as a side effect. Files in `vendor/` can match `.gitignore`,
  so stage them with `git add -f vendor`.
- Keep `LICENSE`, `LICENSE.sound`, `CREDITS.md` and the licenses in `vendor/`. The AGPL also
  requires that `links.source` in `static/config.json` leads to the source of the running version.

## Optional services

| Feature             | Setting                                                   |
| ------------------- | --------------------------------------------------------- |
| Push, link previews | `static/config.json`: `pushNotificationDetails`, `embeds` |
| Desktop updates     | `VITE_UPDATE_FEED` at build time, no trailing slash       |
| Theme browser       | `VITE_THEME_CATALOG` at build time, with a trailing slash |

## Known test failures

These also fail on the original Sable code. Don't mistake them for regressions:

- `MediaContent.svelte.test.ts`: "a video the platform cannot decode offers a download instead".
- `sable-core`: `large_cached_photos_do_not_replace_plain_thumbnails`,
  `sticker_previews_prefer_the_persisted_thumbnail_over_the_original` and `a_knock_alerts_like_a_join`.

The browser, Storybook and end-to-end tests haven't been run on the fork.

## Porting upstream fixes

This repository has no upstream history, so Git can't merge from Sable. Port fixes as patches and
test them. Put security and encryption fixes first, including those in `vendor/matrix-rust-sdk`.
