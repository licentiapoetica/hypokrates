# Credits

Hypokrates is a modified version of [Sable](https://git.sable.moe/SableClient/sable-next),
a Matrix client. Copyright © SableClient contributors. It was forked from commit
`28ec33ccb` on 2026-12-20 and has been changed since. The original history and authors are
in that repository.

Like Sable, it is licensed under AGPL-3.0-or-later, with the App Store permission at
the end of [`LICENSE`](LICENSE).

The call and message sounds are by [Mae](https://mae.wtf/), under CC BY-NC 4.0. See
[`LICENSE.sound`](LICENSE.sound).

## Bundled dependencies

Copied into `vendor/` at the revision Sable used. Each keeps its own license.
In `link-preview`, the crate name and the prefix of its own preview keys were changed to Hypokrates's, and the
code that loaded web pages was removed.

| Directory         | Source                                    | Revision       | License                                   |
| ----------------- | ----------------------------------------- | -------------- | ----------------------------------------- |
| `matrix-rust-sdk` | git.sable.moe/SableClient/matrix-rust-sdk | `762081d9494d` | Apache-2.0                                |
| `link-preview`    | git.sable.moe/SableClient/link-preview    | `28f1ba72b1e3` | AGPL-3.0-or-later                         |
| `audiofox`        | codeberg.org/eleboucher/audiofox          | `c2ea2b52f716` | GPL-2.0-or-later with Classpath exception |
