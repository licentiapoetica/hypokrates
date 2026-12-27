#!/bin/sh
export TMPDIR="$XDG_RUNTIME_DIR/app/$FLATPAK_ID"
export CHROME_DESKTOP="$FLATPAK_ID.desktop"
dir=/app/hypokrates-electron
[ -d /app/extra/hypokrates-electron ] && dir=/app/extra/hypokrates-electron
exec zypak-wrapper "$dir/hypokrates-nightly" "$@"
