#!/bin/sh

BDI_HERDR_PANE=1 "$HERDR_PLUGIN_ROOT/bin/bdi" "$@" || {
  status=$?
  printf '\nbdi exited %s. Press Enter to close.' "$status" >&2
  IFS= read -r _ || :
  exit "$status"
}
