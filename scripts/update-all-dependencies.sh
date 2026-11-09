#!/usr/bin/env bash

set -e

echo "Updating dependencies..."

# Rust (Cargo)
if command -v cargo &> /dev/null; then
    echo "Updating Rust dependencies..."
    cargo update
fi

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"

cd "$ROOT_DIR"

(
    cd client
    npm update
)

clear