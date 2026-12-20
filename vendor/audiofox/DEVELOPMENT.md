# Development

## Project structure

Audiofox consists of three main units, whose names correspond to that of their directories:

1. Core (`audiofox`) - the core Audiofox library, containing the public API in its `lib.rs`.
2. Showcases (`audiofox-showcases`) - examples and reference implementations of `audiofox`.
3. Bindings (`bindings/audiofox-*`) - wrappers of the public API defined by `audiofox`.

## Building

Audiofox has three transitive build dependencies on Linux: `libpipewire-0.3`, `clang`, and `pkgconf`. At runtime, Audiofox requires the full `pipewire` package, which this library assumes is present.

| Distribution      | Command                                              |
| ----------------- | ---------------------------------------------------- |
| **Alpine**        | `sudo apk add pipewire-dev clang pkgconf`            |
| **Arch/Manjaro**  | `sudo pacman -S libpipewire clang pkgconf`           |
| **Debian/Ubuntu** | `sudo apt install libpipewire-0.3-dev clang pkgconf` |
| **Fedora/RHEL**   | `sudo dnf install pipewire-devel clang pkgconf`      |

## Toolchains

Audiofox requires the following toolchains for building and development:

| Toolchain              | Building                                                         | Development                        | Required for         |
| ---------------------- | ---------------------------------------------------------------- | ---------------------------------- | -------------------- |
| **Rust**               | [`MSRV`](README.md#minimum-supported-rust-version-msrv) or later | Nightly (<3 months, earlier pref.) | All library features |
| **JS package manager** | `npm`-compatible                                                 | `pnpm` via `corepack enable`       | Node bindings        |

## Contributing

Please [sign](https://docs.codeberg.org/security/gpg-key/) all commits with a valid GPG key attached to your account, and [sign-off](https://git-scm.com/docs/git-commit#Documentation/git-commit.txt---s) to indicate that you agree to the Developer Certificate of Origin, found in [`DCO-1.1.txt`](DCO-1.1.txt).
