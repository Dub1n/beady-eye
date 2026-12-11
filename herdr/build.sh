#!/bin/sh
# Build this checkout rather than fetching an upstream binary with the same tag.
# Local links and GitHub installations use the same canonical source build.
set -eu
root="$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)"
standalone=false
if [ "${1:-}" = "--binary" ] && [ "$#" -eq 2 ]; then
  standalone=true
  shift
elif [ "$#" -gt 1 ] || [ "${1:-}" = "--binary" ]; then
  echo "Usage: sh herdr/build.sh [destination-bin-directory] | --binary destination-binary" >&2
  exit 2
fi
destination="${1:-$root/bin}"
if ! command -v cargo >/dev/null 2>&1; then
  echo 'beady-eye: this fork requires Rust 1.88+ (cargo) for installation.' >&2
  exit 1
fi
cargo build --locked --release --manifest-path "$root/Cargo.toml" --target-dir "$root/target" --bin bdi
if [ "$standalone" = true ]; then
  mkdir -p "$(dirname -- "$destination")"
  install -m 0755 "$root/target/release/bdi" "$destination"
  exit 0
fi
mkdir -p "$destination"
install -m 0755 "$root/target/release/bdi" "$destination/bdi-real"
install -m 0755 "$root/herdr/viewer.sh" "$destination/bdi"
echo "beady-eye: installed $destination/bdi and $destination/bdi-real"
