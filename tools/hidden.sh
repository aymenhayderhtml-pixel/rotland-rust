#!/usr/bin/env bash
# Runs a command on a hidden screen, so test game windows never pop up over the owner's work.
#
#   tools/hidden.sh <command> [args...]    # e.g. tools/hidden.sh target/debug/rotland --save-dir=/tmp/x --shot=/tmp/x/a.png
#   tools/hidden.sh --stop                 # close the hidden screen (it stays open between runs to save start-up time)
#
# The hidden screen is a second, invisible GNOME session (gnome-shell --headless) with its own private
# D-Bus, so it never touches the owner's desktop. The game still runs on the real graphics card.
# ROTLAND_SHOW=1 skips the hidden screen (the owner's own runs, e.g. tools/owner_fps.sh).
# If gnome-shell is missing or the hidden screen does not start, the command runs normally.
set -u
NAME="rotland-hidden"
RUN_DIR="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}"
SOCK="$RUN_DIR/$NAME"
PIDFILE="$RUN_DIR/$NAME.pid"
LOG="/tmp/rotland-hidden-shell.log"

alive() {
  [ -S "$SOCK" ] && [ -f "$PIDFILE" ] && kill -0 "$(cat "$PIDFILE")" 2>/dev/null
}

if [ "${1:-}" = "--stop" ]; then
  if [ -f "$PIDFILE" ]; then
    pid="$(cat "$PIDFILE")"
    # Kill only the hidden session's own process group (it was started with setsid), never by name.
    kill -TERM -- "-$pid" 2>/dev/null || kill -TERM "$pid" 2>/dev/null
    rm -f "$PIDFILE"
  fi
  exit 0
fi

if [ "$#" -eq 0 ]; then
  sed -n 2,10p "$0"
  exit 2
fi

if [ "${ROTLAND_SHOW:-}" = "1" ] || ! command -v gnome-shell >/dev/null 2>&1; then
  exec "$@"
fi

if ! alive; then
  # A socket left by a hidden screen that already quit would block the new one.
  rm -f "$SOCK" "$SOCK.lock"
  # Close inherited fds 3-9: under `flock /tmp/rotland-heavy.lock` the lock is fd 3, and this
  # long-lived screen would otherwise hold the heavy lock forever and stall every build.
  setsid dbus-run-session -- gnome-shell --headless --no-x11 \
    --virtual-monitor 1920x1080 --wayland-display "$NAME" >"$LOG" 2>&1 </dev/null \
    3>&- 4>&- 5>&- 6>&- 7>&- 8>&- 9>&- &
  echo $! >"$PIDFILE"
  for _ in $(seq 1 60); do
    [ -S "$SOCK" ] && break
    sleep 0.25
  done
fi

if ! alive; then
  echo "tools/hidden.sh: hidden screen did not start (see $LOG); running on the normal screen" >&2
  exec "$@"
fi

WAYLAND_DISPLAY="$NAME" DISPLAY="" exec "$@"
