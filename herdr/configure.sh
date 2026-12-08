#!/bin/sh
# Write opt-in settings in the installed Herdr plugin's config directory.
set -eu
umask 077

usage() {
  echo 'Usage: sh herdr/configure.sh startup /absolute/project [session]' >&2
  echo '       sh herdr/configure.sh private-socket [/absolute/changes.sock]' >&2
  exit 2
}

fail() {
  printf 'beady-eye: %s\n' "$*" >&2
  exit 1
}

case "${1:-}" in
  startup) [ "$#" -ge 2 ] && [ "$#" -le 3 ] || usage ;;
  private-socket) [ "$#" -le 2 ] || usage ;;
  *) usage ;;
esac

PATH="${PATH:+$PATH:}${HOME:?HOME is required}/.local/bin"
export PATH
command -v jq >/dev/null 2>&1 || fail 'setup requires jq'
plugin="$(herdr plugin config-dir dub1n.beady-eye)"
[ -d "$plugin" ] || fail 'install or link the beady-eye plugin first'

check_setting() {
  setting="$plugin/$1"
  if [ -L "$setting" ] || { [ -e "$setting" ] && {
    [ ! -f "$setting" ] || [ "$(cat "$setting")" != "$2" ]
  }; }; then
    fail "$setting already exists with different contents; left it unchanged"
  fi
}

save_setting() {
  check_setting "$1" "$2"
  [ ! -e "$setting" ] || return 0
  tmp="$(mktemp "$plugin/.setup.XXXXXXXX")"
  trap 'rm -f "$tmp"' EXIT
  printf '%s\n' "$2" > "$tmp"
  ln "$tmp" "$setting"
  rm -f "$tmp"
  trap - EXIT
}

case "$1" in
  startup)
    case "$2" in /*) ;; *) usage ;; esac
    project="$(CDPATH='' cd -P -- "$2" && pwd -P)"
    [ -f "$project/.beads/metadata.json" ] && [ ! -L "$project/.beads" ] &&
      [ ! -e "$project/.beads/redirect" ] || fail "no project-local Beads store in $project"
    session="${3:-default}"
    listed="$(herdr session list --json)"
    socket="$(printf '%s\n' "$listed" | jq -er --arg name "$session" '
      [.sessions[] | select(.name == $name) | .socket_path]
      | if length == 1 then .[0] | select(type == "string" and startswith("/")) else empty end
    ')" || fail "no exact Herdr session named $session"
    check_setting startup-project "$project"
    check_setting startup-socket "$socket"
    save_setting startup-project "$project"
    save_setting startup-socket "$socket"
    printf 'Startup enabled for %s in Herdr session %s, on the next server start.\n' "$project" "$session"
    ;;
  private-socket)
    socket="${2:-${XDG_STATE_HOME:-$HOME/.local/state}/beady-eye/runtime/changes.sock}"
    case "$socket" in /*/*) ;; *) usage ;; esac
    directory="${socket%/*}"
    [ -n "${socket##*/}" ] || usage
    check_setting changes-socket "$socket"
    if [ ! -d "$directory" ]; then mkdir -p -m 700 "$directory"; fi
    [ ! -L "$directory" ] &&
      [ -n "$(find "$directory" -prune -type d -user "$(id -un)" -perm 0700 -print)" ] ||
      fail "socket directory must be owned by you and have mode 0700: $directory"
    save_setting changes-socket "$socket"
    printf 'New Herdr BDI panes will listen at %s. Point notification producers at the same path.\n' "$socket"
    ;;
esac
