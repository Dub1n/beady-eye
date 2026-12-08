#!/bin/sh
# No-op unless the operator selected this exact Herdr session and project.
set -eu

project_file="$HERDR_PLUGIN_CONFIG_DIR/startup-project"
socket_file="$HERDR_PLUGIN_CONFIG_DIR/startup-socket"
if [ ! -e "$project_file" ] && [ ! -e "$socket_file" ]; then
  exit 0
fi
if [ ! -f "$project_file" ] || [ ! -f "$socket_file" ]; then
  echo 'beady-eye: set both startup-project and startup-socket in the plugin config directory' >&2
  exit 1
fi
socket="$(cat "$socket_file")"
case "$socket" in
  /*) ;;
  *) echo 'beady-eye: startup-socket must contain an absolute socket path' >&2; exit 1 ;;
esac
[ "$socket" = "$HERDR_SOCKET_PATH" ] || exit 0
project="$(cat "$project_file")"
case "$project" in
  /*) project="$(CDPATH='' cd -P -- "$project" && pwd -P)" ;;
  *) echo 'beady-eye: startup-project must contain an absolute directory path' >&2; exit 1 ;;
esac

PATH="${PATH:+$PATH:}${HOME:?HOME is required}/.local/bin"
export PATH
if ! command -v jq >/dev/null 2>&1; then
  echo 'beady-eye: automatic viewer startup requires jq' >&2
  exit 1
fi

# A live handoff may still have the original viewer. Do not send shell
# commands to a restored pane or close it based on its saved label.
panes="$("$HERDR_BIN_PATH" pane list)"
candidates="$(printf '%s\n' "$panes" | jq -r --arg cwd "$project" '
  .result.panes[] | select(.label == "bdi" and .cwd == $cwd)
  | .pane_id
')"
set -- plugin pane open --plugin "$HERDR_PLUGIN_ID" --entrypoint eye \
  --placement tab --cwd "$project" --no-focus
while IFS= read -r pane; do
  [ -n "$pane" ] || continue
  processes="$("$HERDR_BIN_PATH" pane process-info --pane "$pane")"
  if printf '%s\n' "$processes" | jq -e --arg bin "$HERDR_PLUGIN_ROOT/bin/bdi" '
    any(.result.process_info.foreground_processes[]?; .argv[0] == $bin or .argv[0] == ($bin + "-real"))
  ' >/dev/null; then
    set -- status
    break
  fi
done <<EOF
$candidates
EOF

exec sh "$HERDR_PLUGIN_ROOT/herdr/with-beads.sh" "$project" herdr "$@"
