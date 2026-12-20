#!/usr/bin/env bash

# This script is used as a replacement for 'napi artifacts', as builds are not yet done in CI
set -euo pipefail

for file in dist/audiofox.*.node; do
  [ -e "$file" ] || continue

  filename="${file##*/}"
  target="${filename#audiofox.}"
  target="${target%.node}"

  destination="npm/$target"

  if [ ! -d "$destination" ]; then
    echo "No platform directory exists for $file: $destination" >&2
    exit 1
  fi

  cp "$file" "$destination/"
  echo "Moved $file -> $destination/"
done
