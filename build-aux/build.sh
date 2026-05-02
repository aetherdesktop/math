#!/bin/sh
set -e

MANIFEST="$1"
TARGET_DIR="$2"
OUTPUT="$3"
PROFILE="$4"

if [ "$PROFILE" = "release" ]; then
    cargo build --release --manifest-path "$MANIFEST" --target-dir "$TARGET_DIR"
else
    cargo build --manifest-path "$MANIFEST" --target-dir "$TARGET_DIR"
fi

cp "$TARGET_DIR/$PROFILE/math" "$OUTPUT"
