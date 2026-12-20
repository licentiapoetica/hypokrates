#!/usr/bin/env bash

# This script gates the publish commands when releasing builds manually to avoid any mistakes
set -euo pipefail

# Initial safety check
echo "WARNING: This command publishes the Audiofox library to npm."
echo ""
echo "Make sure the version is set, and you are ready for release!"
echo ""
read -p "Ready for release? (YES): " confirmation

if [ "$confirmation" != "YES" ]; then
  exit 1
fi

# Publish platform packages
echo ""
echo "Publishing platform packages..."
napi pre-publish -t npm

# Second safety check
echo ""
echo "All platform packages successfully published!"
echo ""
echo "Make sure everything looks as expected!"
echo ""
read -p "All packages OK? (YES): " confirmation

if [ "$confirmation" != "YES" ]; then
  exit 1
fi

# Publish root package
echo ""
echo "Publishing the root package..."
npm publish
