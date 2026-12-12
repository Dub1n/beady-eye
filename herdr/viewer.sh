#!/bin/sh
# Installed as bin/bdi beside the compiled bin/bdi-real executable.
set -eu

viewer_dir="$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)"
if ! command -v bd >/dev/null 2>&1 &&
  [ -n "${HOME:-}" ] && [ -f "$HOME/.local/bin/bd" ] && [ -x "$HOME/.local/bin/bd" ]; then
  PATH="${PATH:+$PATH:}$HOME/.local/bin"
  export PATH
fi

# Only the plugin's default launch uses this opt-in. A standalone invocation
# or a caller passing arguments retains its normal command-line/config rules.
if [ "$#" -eq 0 ] &&
  { [ "${BDI_HERDR_PANE:-}" = 1 ] || [ -n "${HERDR_PLUGIN_CONFIG_DIR:-}" ]; }; then
  set -- --start-in-project
  if [ -n "${HERDR_PLUGIN_CONFIG_DIR:-}" ] &&
    [ -f "$HERDR_PLUGIN_CONFIG_DIR/changes-socket" ]; then
    socket="$(cat "$HERDR_PLUGIN_CONFIG_DIR/changes-socket")"
    case "$socket" in
      /*) set -- "$@" --socket "$socket" ;;
      *) echo 'beady-eye: changes-socket must name an absolute socket path' >&2; exit 2 ;;
    esac
  fi
fi
exec "${BDI_VIEWER_BINARY:-$viewer_dir/bdi-real}" "$@"
