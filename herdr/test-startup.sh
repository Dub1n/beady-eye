#!/bin/sh
# Fixture checks for the installed wrapper and explicit beads handoff.
set -eu
unset HERDR_SOCKET_PATH HERDR_BIN_PATH HERDR_PLUGIN_CONFIG_DIR BDI_HERDR_PANE

root="$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT HUP INT TERM

repo="$tmp/repo"
mkdir -p "$repo/herdr" "$tmp/fake-bin" "$tmp/home/.local/bin" "$tmp/project/.beads" "$tmp/caller"
cp "$root/herdr/build.sh" "$repo/herdr/build.sh"
cp "$root/herdr/eye.sh" "$repo/herdr/eye.sh"
cp "$root/herdr/viewer.sh" "$repo/herdr/viewer.sh"
cp "$root/herdr/with-beads.sh" "$repo/herdr/with-beads.sh"
cp "$root/herdr/startup.sh" "$repo/herdr/startup.sh"
cp "$root/herdr/configure.sh" "$repo/herdr/configure.sh"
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
printf 'path=%s\nbd=%s\n' "$PATH" "$(command -v bd)"
printf 'arg=<%s>\n' "$@"
exit "${BINARY_STATUS:-0}"
EOF
chmod +x "$tmp/fake-bin/cargo" "$tmp/bdi-real"

printf '#!/bin/sh\nexit 0\n' >"$tmp/home/.local/bin/bd"
chmod +x "$tmp/home/.local/bin/bd"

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
printf '%s\n' "$output" | grep -Fx "bd=$tmp/home/.local/bin/bd" >/dev/null
printf '%s\n' "$output" | grep -F 'arg=<two words>' >/dev/null
printf '%s\n' "$output" | grep -F 'arg=<--flag>' >/dev/null
cp "$tmp/home/.local/bin/bd" "$tmp/fake-bin/bd"
output="$(HOME="$tmp/home" PATH="$tmp/fake-bin:/usr/bin:/bin" "$tmp/linked-bin/bdi")"
printf '%s\n' "$output" | grep -Fx "bd=$tmp/fake-bin/bd" >/dev/null
printf '%s\n' "$output" | grep -Fx "path=$tmp/fake-bin:/usr/bin:/bin" >/dev/null
if printf '%s\n' "$output" | grep -Fx 'arg=<--start-in-project>' >/dev/null; then
  echo 'standalone launch unexpectedly focused its project' >&2
  exit 1
fi
pane() {
  HOME="$tmp/home" PATH="$tmp/fake-bin:/usr/bin:/bin" HERDR_PLUGIN_ROOT="$repo" \
    sh "$repo/herdr/eye.sh" "$@"
}
output="$(pane)"
printf '%s\n' "$output" | grep -Fx 'arg=<--start-in-project>' >/dev/null
for input in "$tmp/enter" /dev/null; do
  printf '\n' >"$tmp/enter"
  status=0
  BINARY_STATUS=23 pane <"$input" >"$tmp/pane-output" 2>&1 || status=$?
  [ "$status" -eq 23 ]
  grep -F 'bdi exited 23.' "$tmp/pane-output" >/dev/null
done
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
  'plugin config-dir dub1n.beady-eye')
    printf '%s\n' "$HERDR_PLUGIN_CONFIG_DIR"
    exit
    ;;
  'session list --json')
    printf '{"sessions":[{"name":"default","socket_path":"%s"}]}\n' "$HERDR_SOCKET_PATH"
    exit
    ;;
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

mkdir "$tmp/setup-config"
export HERDR_PLUGIN_CONFIG_DIR="$tmp/setup-config"
export XDG_STATE_HOME="$tmp/state with spaces"
setup="$repo/herdr/configure.sh"
sh "$setup" startup "$tmp/project" default
sh "$setup" startup "$tmp/project"
[ "$(cat "$HERDR_PLUGIN_CONFIG_DIR/startup-project")" = "$tmp/project" ]
[ "$(cat "$HERDR_PLUGIN_CONFIG_DIR/startup-socket")" = "$HERDR_SOCKET_PATH" ]
if sh "$setup" startup "$tmp/project" other; then
  echo 'setup accepted a nonexistent Herdr session' >&2
  exit 1
fi

sh "$setup" private-socket
socket="$XDG_STATE_HOME/beady-eye/runtime/changes.sock"
[ "$(cat "$HERDR_PLUGIN_CONFIG_DIR/changes-socket")" = "$socket" ]
[ -n "$(find "${socket%/*}" -prune -perm 0700 -print)" ]
if sh "$setup" private-socket "$tmp/other/changes.sock"; then
  echo 'setup overwrote an existing change socket setting' >&2
  exit 1
fi
[ "$(cat "$HERDR_PLUGIN_CONFIG_DIR/changes-socket")" = "$socket" ]
output="$(pane)"
printf '%s\n' "$output" | grep -Fx 'arg=<--start-in-project>' >/dev/null
printf '%s\n' "$output" | grep -Fx 'arg=<--socket>' >/dev/null
printf '%s\n' "$output" | grep -Fx "arg=<$socket>" >/dev/null
output="$(pane --version)"
printf '%s\n' "$output" | grep -Fx 'arg=<--version>' >/dev/null
if printf '%s\n' "$output" | grep -Ex 'arg=<--(socket|start-in-project)>' >/dev/null; then
  echo 'the installed wrapper changed an explicit command line' >&2
  exit 1
fi
printf '%s\n' 'relative.sock' >"$HERDR_PLUGIN_CONFIG_DIR/changes-socket"
status=0
pane </dev/null >"$tmp/pane-output" 2>&1 || status=$?
[ "$status" -eq 2 ]
grep -F 'changes-socket must name an absolute socket path' "$tmp/pane-output" >/dev/null

# A standalone build replaces bin/bdi with an ELF. Simulate its ELF magic and
# make the sibling bdi-real stale so the pane must launch the selected entry.
printf '%s\n' "$socket" >"$HERDR_PLUGIN_CONFIG_DIR/changes-socket"
cp "$tmp/bdi-real" "$repo/bin/bdi"
cat >"$repo/bin/bdi-real" <<'EOF'
#!/bin/sh
echo stale sibling >&2
exit 99
EOF
chmod +x "$repo/bin/bdi-real"
cat >"$tmp/fake-bin/dd" <<'EOF'
#!/bin/sh
printf 'EL'
EOF
chmod +x "$tmp/fake-bin/dd"
output="$(pane)"
printf '%s\n' "$output" | grep -Fx "bd=$tmp/fake-bin/bd" >/dev/null
printf '%s\n' "$output" | grep -Fx 'arg=<--start-in-project>' >/dev/null
printf '%s\n' "$output" | grep -Fx 'arg=<--socket>' >/dev/null
printf '%s\n' "$output" | grep -Fx "arg=<$socket>" >/dev/null
if printf '%s\n' "$output" | grep -F 'stale sibling' >/dev/null; then
  echo 'standalone launch used the stale bdi-real sibling' >&2
  exit 1
fi
output="$(pane --version)"
printf '%s\n' "$output" | grep -Fx 'arg=<--version>' >/dev/null
if printf '%s\n' "$output" | grep -Ex 'arg=<--(socket|start-in-project)>' >/dev/null; then
  echo 'standalone launch changed an explicit command line' >&2
  exit 1
fi

echo 'startup shell fixtures passed'
