# syntax=docker/dockerfile:1

# Builds the web version from source. The output does not depend on the CPU, so
# it is built once on the build machine and packaged for every platform.

FROM --platform=$BUILDPLATFORM node:26-bookworm AS node

FROM --platform=$BUILDPLATFORM rust:1.100.1-bookworm AS rust
ENV CARGO_INCREMENTAL=0

FROM rust AS wasm-build
WORKDIR /src
COPY --from=node /usr/local /usr/local
ARG BUILDARCH
RUN apt-get update \
    && apt-get install --no-install-recommends -y ca-certificates clang curl llvm \
    && rm -rf /var/lib/apt/lists/* \
    && case "$BUILDARCH" in \
         amd64) binaryen_arch=x86_64 ;; \
         arm64) binaryen_arch=aarch64 ;; \
         *) echo "unsupported Docker architecture: $BUILDARCH" >&2; exit 1 ;; \
       esac \
    && curl -fsSL "https://github.com/WebAssembly/binaryen/releases/download/version_133/binaryen-version_133-${binaryen_arch}-linux.tar.gz" \
       | tar -xz -C /tmp \
    && install "/tmp/binaryen-version_133/bin/wasm-opt" /usr/local/bin/wasm-opt \
    && rustup target add wasm32-unknown-unknown \
    && cargo install wasm-bindgen-cli --version 0.2.130 --locked
COPY package.json pnpm-lock.yaml pnpm-workspace.yaml* ./
# Node 25+ no longer ships corepack.
RUN npm install --global "$(node -p "require('./package.json').packageManager")"
COPY patches ./patches
RUN pnpm install --frozen-lockfile --ignore-scripts
# Only what the core needs, so that changes to the interface reuse this stage.
COPY Cargo.toml Cargo.lock ./
COPY .cargo ./.cargo
COPY scripts ./scripts
COPY vendor ./vendor
COPY crates ./crates
ENV AR_wasm32_unknown_unknown=llvm-ar \
    CARGO_TARGET_DIR=/var/cache/target
RUN --mount=type=cache,id=hypokrates-cargo-home,target=/var/cache/cargo \
    --mount=type=cache,id=hypokrates-target,target=/var/cache/target \
    mkdir -p src/generated && CARGO_HOME=/var/cache/cargo pnpm wasm:build

FROM scratch AS wasm
COPY --from=wasm-build /src/src/generated/wasm /

FROM node AS frontend
WORKDIR /src
COPY package.json pnpm-lock.yaml pnpm-workspace.yaml* ./
# Node 25+ no longer ships corepack.
RUN npm install --global "$(node -p "require('./package.json').packageManager")"
COPY patches ./patches
RUN pnpm install --frozen-lockfile --ignore-scripts
COPY . .
COPY --from=wasm / src/generated/wasm/
ARG VITE_APP_VERSION=dev
ENV VITE_APP_VERSION=$VITE_APP_VERSION \
    HYPOKRATES_BUILD_FLAVOR=stable
RUN pnpm exec vite build

FROM scratch AS dist
COPY --from=frontend /src/dist /

FROM caddy:2.11-alpine

# Strip the file capability set by the base image (cap_net_bind_service=+ep).
# With --cap-drop=ALL the bounding set is empty, and the kernel refuses to exec
# any binary that has file capabilities not present in the bounding set — even
# if those capabilities aren't actually needed at runtime (we listen on :8080).
RUN setcap -r /usr/bin/caddy && chown nobody:nobody /data /config

COPY --from=dist --chown=nobody:nobody / /app
COPY packaging/docker/Caddyfile /etc/caddy/Caddyfile

USER nobody

EXPOSE 8080
