#!/bin/sh
# Installed as bin/bdi beside the compiled bin/bdi-real executable.
set -eu

viewer_dir="$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)"
if [ -n "${HOME:-}" ]; then
  PATH="${PATH:+$PATH:}$HOME/.local/bin"
  export PATH
fi

exec "$viewer_dir/bdi-real" "$@"
