# <img src="src/lib/assets/res/svg/logo.svg" alt="" width="32" height="32"> Hypokrates

> "Hypocrisy is the homage that vice pays to virtue." (La Rochefoucauld, *Maxims*)

## Development

Paste this into your coding agent, from the root of the repository:

```text
Get this project running on my machine.

It is a Matrix client: a SvelteKit frontend in src/ and a Rust core in crates/ that
is compiled to WebAssembly. The desktop app is in electron/ and the mobile apps are in
src-tauri/. Forked Rust libraries are in vendor/.

1. Check which of these I have, and ask before installing anything that is missing:
   - Node, pnpm and wasm-bindgen-cli, in the versions .mise/config.toml and package.json pin.
     wasm-bindgen-cli must match the wasm-bindgen version in Cargo.lock exactly.
   - Rust, at least the rust-version in Cargo.toml, with the wasm32-unknown-unknown target.
   - clang, llvm-ar and binaryen (wasm-opt).
   If I use mise, `mise install` covers most of these.
2. Run `pnpm install --frozen-lockfile`.
3. Run `pnpm wasm:dev` to build the Rust core. The first build takes several minutes and
   several GB of memory, so limit CARGO_BUILD_JOBS if my machine is short on either.
4. Run `pnpm dev`, confirm the page loads, and give me the address.

If a step fails, read the error and fix the cause. Don't change dependency versions or
lockfiles to get past it. When it works, ask whether I also want the desktop app
(`pnpm --dir electron start`).
```

## License

AGPL-3.0-or-later, with an additional permission for App Store executables under MPL 2.0. See [`LICENSE`](LICENSE).

## Credits

A Matrix client in Rust and Svelte, forked from [Sable](https://git.sable.moe/SableClient/sable-next).
It is not affiliated with or endorsed by the Sable team. See [`CREDITS.md`](CREDITS.md).
