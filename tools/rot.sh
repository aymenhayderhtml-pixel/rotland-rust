#!/usr/bin/env bash
# rotctl client (V3.1 C1): sends one command to the running game's text port and prints the reply.
# Dev and test only. The game listens on 127.0.0.1 only, and only when it has --ctl.
#
#   tools/rot.sh state                      one command (see `tools/rot.sh help`)
#   tools/rot.sh --port 47012 state         another port (default 47011)
#   tools/rot.sh start                      run the play build hidden with --ctl and a scratch save, wait until it answers
#   tools/rot.sh quit                       close the game (same as `tools/rot.sh stop`)
#   tools/rot.sh get player|camera|entity <id>   read values (player, camera eye, one thing from near)
#   tools/rot.sh set player.health <n>|world.time <h>   set health (0 = downed) or the hour
#   ROT_SAVE_DIR=<scratch folder> tools/rot.sh start   reuse that save folder (restart test)
#   ROT_LOAD=1 ROT_SAVE_DIR=<folder> tools/rot.sh start   also load slot 1 from that folder
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PORT=47011
if [ "${1:-}" = "--port" ]; then
  PORT="${2:?usage: --port <number>}"
  shift 2
fi
RUN_DIR="${XDG_RUNTIME_DIR:-/tmp}"
PIDFILE="$RUN_DIR/rotctl-$PORT.pid"

# Sends the words as one line; prints the reply. Fails when no game listens on the port.
send() {
  if ! (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null; then
    echo "ERR no game listening on 127.0.0.1:$PORT (start it: tools/rot.sh start)"
    return 1
  fi
  exec 3<>"/dev/tcp/127.0.0.1/$PORT"
  printf '%s\n' "$*" >&3
  timeout 10 cat <&3
  exec 3>&-
}

# Runs the play build hidden with --ctl and a scratch save folder, then waits until `state` answers.
start() {
  local reply
  if reply="$(send state 2>/dev/null)" && [[ "$reply" == OK* ]]; then
    echo "already running on port $PORT"
    echo "$reply"
    return 0
  fi
  # ROT_BIN=<path> starts another game binary (rotscript.sh --bin passes it through)
  local bin="${ROT_BIN:-$ROOT/target/play/rotland}"
  if [ ! -x "$bin" ]; then
    echo "ERR no play build at $bin (build: flock /tmp/rotland-heavy.lock tools/cargo.sh build --profile play -p rotland)"
    return 1
  fi
  local save
  # ROT_SAVE_DIR=<folder> reuses a scratch save folder (restart test); default is a new temp folder.
  save="${ROT_SAVE_DIR:-$(mktemp -d)}"
  mkdir -p "$save"
  local load=()
  [ -n "${ROT_LOAD:-}" ] && load=("--load=$ROT_LOAD")
  nohup setsid "$ROOT/tools/hidden.sh" "$bin" "--ctl=$PORT" "--save-dir=$save" "${load[@]}" >"$save/game.log" 2>&1 &
  echo $! >"$PIDFILE"
  for _ in $(seq 120); do
    if reply="$(send state 2>/dev/null)" && [[ "$reply" == OK* ]]; then
      echo "started on port $PORT, save dir $save, log $save/game.log"
      echo "$reply"
      return 0
    fi
    sleep 1
  done
  echo "ERR game did not answer on port $PORT in 120 s (see $save/game.log)"
  return 1
}

case "${1:-}" in
  "")
    sed -n 2,12p "$0"
    exit 2
    ;;
  start)
    start
    ;;
  stop)
    send quit
    ;;
  *)
    send "$@"
    ;;
esac
