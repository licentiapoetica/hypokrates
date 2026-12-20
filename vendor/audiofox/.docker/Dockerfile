FROM debian:trixie-slim

LABEL org.opencontainers.image.title="Audiofox CI"
LABEL org.opencontainers.image.description="This is a helper image for Audiofox's Woodpecker CI runs."

ENV RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:$PATH

RUN set -eux; \
    # Install required packages
    apt-get update && apt-get install -y --no-install-recommends \
        ca-certificates curl gcc libc6-dev \
        clang pkgconf libpipewire-0.3-dev \
    \
    # Fetch rustup-init
    && curl --proto '=https' --tlsv1.2 -sSfo rustup-init \
        https://static.rust-lang.org/rustup/archive/1.29.3/x86_64-unknown-linux-gnu/rustup-init \
    && echo "b1c8cb14e30889e7e2999e6b69e62d9e9b9ffc0f4df8180564d306d9680e6c55 *rustup-init" \
        | sha256sum -c - \
    && chmod +x rustup-init \
    \
    # Install required components
    && ./rustup-init -y --no-modify-path --profile minimal \
        --default-toolchain nightly \
        -c rustfmt -c clippy \
        -t x86_64-pc-windows-msvc -t aarch64-apple-darwin \
    \
    # Clean up
    && rm rustup-init \
    && apt-get remove -y --auto-remove curl \
    && rm -rf /var/lib/apt/lists/*;

RUN cargo install typos-cli --locked \
    && rm -rf "$CARGO_HOME/registry" "$CARGO_HOME/git"
