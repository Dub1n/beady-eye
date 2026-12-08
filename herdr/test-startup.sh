#!/bin/sh
# Fixture checks for the installed wrapper and explicit beads handoff.
set -eu
unset HERDR_SOCKET_PATH HERDR_BIN_PATH

root="$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT HUP INT TERM

repo="$tmp/repo"
mkdir -p "$repo/herdr" "$tmp/fake-bin" "$tmp/home/.local/bin" "$tmp/project/.beads" "$tmp/caller"
cp "$root/herdr/build.sh" "$repo/herdr/build.sh"
cp "$root/herdr/viewer.sh" "$repo/herdr/viewer.sh"
cp "$root/herdr/with-beads.sh" "$repo/herdr/with-beads.sh"
cp "$root/herdr/startup.sh" "$repo/herdr/startup.sh"
: >"$repo/Cargo.toml"
printf '{"dolt_mode":"server","dolt_server_port":19999}\n' >"$tmp/project/.beads/metadata.json"

cat >"$tmp/fake-bin/cargo" <<'EOF'
#!/bin/sh
set -eu
while [ "$#" -gt 0 ]; do
  case "$1" in
    --target-dir) target=$2; shift 2 ;;
    *) shift ;;
  esac
done
mkdir -p "$target/release"
cp "$BINARY_FIXTURE" "$target/release/bdi"
EOF
cat >"$tmp/bdi-real" <<'EOF'
#!/bin/sh
printf 'path=%s\nprecedence=%s\nfallback=%s\n' "$PATH" "$(command -v precedence)" "$(command -v fallback)"
printf 'arg=<%s>\n' "$@"
exit "${BINARY_STATUS:-0}"
EOF
chmod +x "$tmp/fake-bin/cargo" "$tmp/bdi-real"

printf '#!/bin/sh\nexit 0\n' >"$tmp/fake-bin/precedence"
printf '#!/bin/sh\nexit 0\n' >"$tmp/home/.local/bin/precedence"
printf '#!/bin/sh\nexit 0\n' >"$tmp/home/.local/bin/fallback"
chmod +x "$tmp/fake-bin/precedence" "$tmp/home/.local/bin/"*

(
  cd "$repo"
  PATH="$tmp/fake-bin:/usr/bin:/bin" BINARY_FIXTURE="$tmp/bdi-real" \
    sh herdr/build.sh "$tmp/linked-bin"
)
[ -x "$tmp/linked-bin/bdi" ] && [ -x "$tmp/linked-bin/bdi-real" ]
(
  cd "$repo"
  PATH="$tmp/fake-bin:/usr/bin:/bin" BINARY_FIXTURE="$tmp/bdi-real" \
    sh herdr/build.sh
)
[ -x "$repo/bin/bdi" ] && [ -x "$repo/bin/bdi-real" ]
output="$(HOME="$tmp/home" PATH="$tmp/fake-bin:/usr/bin:/bin" "$tmp/linked-bin/bdi" 'two words' --flag)"
printf '%s\n' "$output" | grep -F "precedence=$tmp/fake-bin/precedence" >/dev/null
printf '%s\n' "$output" | grep -F "fallback=$tmp/home/.local/bin/fallback" >/dev/null
printf '%s\n' "$output" | grep -F 'arg=<two words>' >/dev/null
printf '%s\n' "$output" | grep -F 'arg=<--flag>' >/dev/null
if HOME="$tmp/home" PATH="$tmp/fake-bin:/usr/bin:/bin" BINARY_STATUS=23 "$tmp/linked-bin/bdi" >/dev/null 2>&1; then
  echo 'viewer wrapper did not preserve the binary exit status' >&2
  exit 1
else
  status=$?
  [ "$status" -eq 23 ] || {
    echo "viewer wrapper returned $status instead of 23" >&2
    exit 1
  }
fi

cat >"$tmp/fake-bin/bd" <<'EOF'
#!/bin/sh
case "$*" in
  '--no-color dolt status')
    printf '%s\n' "${DOLT_STATUS:-Dolt server: not running}" "  Expected port: 19999"
    exit 0
    ;;
esac
printf 'cwd=%s\nstore=%s\nargs=%s\n' "$PWD" "$BEADS_DIR" "$*" >>"$BD_LOG"
exit "${BD_STATUS:-0}"
EOF
cat >"$tmp/fake-bin/herdr" <<'EOF'
#!/bin/sh
case "$*" in
  'pane list')
    printf '{"result":{"panes":[{"label":"bdi","cwd":"%s","pane_id":"wT:p8"}]}}\n' "$STARTUP_PROJECT"
    exit
    ;;
  'pane process-info --pane wT:p8')
    printf '{"result":{"process_info":{"foreground_processes":[{"argv":["%s"]}]}}}\n' "$FOREGROUND"
    exit
    ;;
esac
printf 'cwd=%s\nargs=%s\n' "$PWD" "$*" >>"$LAUNCH_LOG"
EOF
chmod +x "$tmp/fake-bin/bd" "$tmp/fake-bin/herdr"

(
  cd "$tmp/caller"
  PATH="$tmp/fake-bin:/usr/bin:/bin" BEADS_DIR="$tmp/other" BD_LOG="$tmp/bd.log" LAUNCH_LOG="$tmp/launch.log" \
    sh "$repo/herdr/with-beads.sh" "$tmp/project" herdr 'two words' --flag
)
grep -F "cwd=$tmp/project" "$tmp/bd.log" >/dev/null
grep -F "store=$tmp/project/.beads" "$tmp/bd.log" >/dev/null
grep -F 'args=dolt start' "$tmp/bd.log" >/dev/null
grep -F "cwd=$tmp/caller" "$tmp/launch.log" >/dev/null
grep -F 'args=two words --flag' "$tmp/launch.log" >/dev/null

for status in 'Dolt server: not reachable (external)' 'Dolt engine: embedded (in-process, no server)' 'Dolt mode: proxied-server'; do
  rm -f "$tmp/bd.log" "$tmp/launch.log"
  if (
    cd "$tmp/caller"
    PATH="$tmp/fake-bin:/usr/bin:/bin" BD_LOG="$tmp/bd.log" LAUNCH_LOG="$tmp/launch.log" DOLT_STATUS="$status" \
      sh "$repo/herdr/with-beads.sh" "$tmp/project" herdr
  ); then
    echo "beads handoff accepted: $status" >&2
    exit 1
  fi
  [ ! -e "$tmp/bd.log" ] && [ ! -e "$tmp/launch.log" ] || {
    echo "beads handoff started a process for: $status" >&2
    exit 1
  }
done

rm -f "$tmp/launch.log"
if (
  cd "$tmp/caller"
  PATH="$tmp/fake-bin:/usr/bin:/bin" BD_LOG="$tmp/bd.log" LAUNCH_LOG="$tmp/launch.log" BD_STATUS=9 \
    sh "$repo/herdr/with-beads.sh" "$tmp/project" herdr
); then
  echo 'beads handoff ignored bd dolt start failure' >&2
  exit 1
fi
[ ! -e "$tmp/launch.log" ] || {
  echo 'beads handoff launched after bd dolt start failed' >&2
  exit 1
}

mkdir "$tmp/config"
export HERDR_PLUGIN_CONFIG_DIR="$tmp/config" HERDR_PLUGIN_ROOT="$repo"
export HERDR_PLUGIN_ID=dub1n.beady-eye HERDR_BIN_PATH="$tmp/fake-bin/herdr"
export HERDR_SOCKET_PATH="$tmp/session.sock" STARTUP_PROJECT="$tmp/project"
export BD_LOG="$tmp/bd.log" LAUNCH_LOG="$tmp/launch.log"
export PATH="$tmp/fake-bin:/usr/bin:/bin"
rm -f "$BD_LOG"
sh "$repo/herdr/startup.sh"
[ ! -e "$BD_LOG" ] && [ ! -e "$LAUNCH_LOG" ]
printf '%s\n' "$tmp/project" >"$tmp/config/startup-project"
printf '%s\n' "$tmp/other.sock" >"$tmp/config/startup-socket"
sh "$repo/herdr/startup.sh"
[ ! -e "$BD_LOG" ] && [ ! -e "$LAUNCH_LOG" ]
printf '%s\n' "$HERDR_SOCKET_PATH" >"$tmp/config/startup-socket"
FOREGROUND=/bin/sh sh "$repo/herdr/startup.sh"
grep -F 'args=dolt start' "$BD_LOG" >/dev/null
grep -F "args=plugin pane open --plugin dub1n.beady-eye --entrypoint eye --placement tab --cwd $tmp/project --no-focus" "$LAUNCH_LOG" >/dev/null
rm -f "$BD_LOG" "$LAUNCH_LOG"
DOLT_STATUS='Dolt server: running' FOREGROUND="$repo/bin/bdi-real" sh "$repo/herdr/startup.sh"
[ ! -e "$BD_LOG" ]
grep -Fx 'args=status' "$LAUNCH_LOG" >/dev/null

echo 'startup shell fixtures passed'
