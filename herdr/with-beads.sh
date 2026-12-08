#!/bin/sh
# Explicitly start the selected project's local beads store before a handoff.
set -eu

if [ "$#" -lt 2 ]; then
  echo "Usage: sh herdr/with-beads.sh /absolute/project herdr|omo [args...]" >&2
  exit 2
fi

project=$1
launcher=$2
shift 2

case "$project" in
  /*) ;;
  *)
    echo "beady-eye: project path must be absolute: $project" >&2
    exit 2
    ;;
esac
case "$launcher" in
  herdr)
    case "${HERDR_BIN_PATH:-}" in
      /*) [ -z "${HERDR_SOCKET_PATH:-}" ] || launcher="$HERDR_BIN_PATH" ;;
    esac
    ;;
  omo) ;;
  *)
    echo "beady-eye: launcher must be 'herdr' or 'omo': $launcher" >&2
    exit 2
    ;;
esac
if [ ! -f "$project/.beads/metadata.json" ]; then
  echo "beady-eye: no initialized beads store at $project/.beads" >&2
  exit 1
fi
if [ -L "$project/.beads" ] || [ -e "$project/.beads/redirect" ] ||
  [ -n "${BEADS_DOLT_SERVER_PORT:-}${BEADS_DOLT_PORT:-}${BEADS_DOLT_SERVER_SOCKET:-}" ]; then
  echo "beady-eye: refusing to start a redirected store or a Dolt endpoint selected by the environment" >&2
  exit 1
fi

PATH="${PATH:+$PATH:}${HOME:?HOME is required}/.local/bin"
export PATH

(
  CDPATH='' cd -- "$project"
  # Use Beads' effective configuration, not guesses based on metadata keys.
  # Status does not start a server, and labels non-local lifecycle modes
  # separately. Do not guess if a different bd version changes the response.
  export BEADS_DIR="$PWD/.beads"
  status="$(LC_ALL=C bd --no-color dolt status)"
  newline='
'
  case "${status%%"$newline"*}" in
    'Dolt server: running' | 'Dolt server: not running') ;;
    *)
      echo "beady-eye: bd did not report a project-local Dolt server; run bd dolt status in $PWD" >&2
      exit 1
      ;;
  esac
  if [ "${status%%"$newline"*}" = 'Dolt server: not running' ]; then
    bd dolt start
  fi
)
exec "$launcher" "$@"
