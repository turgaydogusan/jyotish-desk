#!/usr/bin/env bash
# Doğrulanmış kaynaklardan yenile; Rust'ın kullandığı simgeyi ve çıktı eşitliğini denetle.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

cp -R "$ROOT/scripts" "$WORK/scripts"
bash "$WORK/scripts/vendor-swisseph.sh"
VENDOR="$WORK/crates/ephemeris/vendor/swisseph"
cc -w -c "$VENDOR/swecl.c" -o "$WORK/swecl.o"
if ! nm -g "$WORK/swecl.o" | awk '$2 == "T" && $3 ~ /^_?jyotish_next_eclipse$/ { found = 1 } END { exit !found }'; then
  echo "HATA: yenilenen swecl.o içinde jyotish_next_eclipse tanımlı değil" >&2
  exit 1
fi
diff -r "$ROOT/crates/ephemeris/vendor/swisseph" "$VENDOR"
echo "Swiss Ephemeris yenileme, simge ve çıktı denetimi geçti."
