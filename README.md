# <img src="src/lib/assets/res/svg/logo.svg" alt="" width="32" height="32"> Hypokrates

> "Hypocrisy is the homage that vice pays to virtue." (La Rochefoucauld, *Maxims*)

## Host the web version

You need a server with Docker and a domain or subdomain that points to it. The container only
serves the app's files, so accounts and messages stay on each user's homeserver.

```sh
mkdir hypokrates && cd hypokrates
curl -fLO https://raw.githubusercontent.com/licentiapoetica/hypokrates/main/packaging/docker/compose.yml
cat > .env <<EOF
HYPOKRATES_DOMAIN=chat.example.com
COMPOSE_PROFILES=https
EOF
docker compose up -d
```

This also runs Caddy, which gets the HTTPS certificate and needs ports 80 and 443. If you already
have a reverse proxy, leave out `.env` and point the proxy at `127.0.0.1:8080`.

To update, run `docker compose pull && docker compose up -d`. A new `latest` image is built
whenever the web version changes on `main`.

To offer your own homeservers, save [`static/config.json`](static/config.json) next to
`compose.yml`, edit it, and uncomment the volume in `compose.yml`.

## Development

Paste this into your coding agent, from the root of the repository:

```text
Get this project running on my machine.

It is a Matrix client: a SvelteKit frontend in src/ and a Rust core in crates/ that
is compiled to WebAssembly. The desktop app is in electron/. Forked Rust
libraries are in vendor/.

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
