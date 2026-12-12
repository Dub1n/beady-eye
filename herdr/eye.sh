#!/bin/sh

entry="$HERDR_PLUGIN_ROOT/bin/bdi"
magic="$(dd if="$entry" bs=1 count=2 2>/dev/null || :)"
status=0
if [ "$magic" = '#!' ]; then
  BDI_HERDR_PANE=1 "$entry" "$@" || status=$?
else
  BDI_HERDR_PANE=1 BDI_VIEWER_BINARY="$entry" \
    sh "$HERDR_PLUGIN_ROOT/herdr/viewer.sh" "$@" || status=$?
fi
if [ "${status:-0}" -ne 0 ]; then
  printf '\nbdi exited %s. Press Enter to close.' "$status" >&2
  IFS= read -r _ || :
  exit "$status"
fi
