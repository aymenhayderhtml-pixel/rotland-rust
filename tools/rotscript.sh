#!/usr/bin/env bash
# Recorded rotctl test scripts (V3.1 W10): runs `tests/rot/<name>.rot`, one step per line, each
# script against its own fresh hidden game with a scratch save. Prints one PASS/FAIL line per
# script and a last total line; exit 1 when any script fails. Dev and test only.
#
#   tools/rotscript.sh                     every script in tests/rot/
#   tools/rotscript.sh combat_bat state_basics   only these (file names without .rot)
#   tools/rotscript.sh --out <folder>      where the logs go (default /tmp/rotland-rotscript)
#   tools/rotscript.sh --bin <path>        the game binary (default target/play/rotland); bot.sh passes its --bin here
#
# Steps: a rotctl command (`tp 200 289.5`), `expect <regex>` (the last reply must match), `expect_not <regex>` (must not),
# `expect_log <regex>` (`log 50` must match), `wait <seconds>` (max 10),
# `wait_until <regex> <max s>` (polls `state`), `goto_first <kind>` (`near 40 <kind>`, then
# `goto` the nearest id). `#` comments and blank lines are skipped. A command whose reply
# starts with ERR fails the script.
set -uo pipefail
cd "$(dirname "$0")/.."

OUT="/tmp/rotland-rotscript"
BIN="$PWD/target/play/rotland"
# Own port, so a game someone started on the default 47011 is left alone.
PORT="${ROTSCRIPT_PORT:-47013}"
NAMES=()

while [ $# -gt 0 ]; do
  case "$1" in
    --out) OUT="${2:?--out needs a folder}"; shift 2 ;;
    --bin) BIN="$(realpath -m "${2:?--bin needs a path}")"; shift 2 ;;
    -h|--help) sed -n '2,14p' "$0"; exit 0 ;;
    -*) echo "rotscript.sh: unknown argument: $1" >&2; exit 2 ;;
    *) NAMES+=("$1"); shift ;;
  esac
done

if [ ! -x "$BIN" ]; then
  echo "rotscript.sh: no game binary at $BIN" >&2
  echo "  build: flock /tmp/rotland-heavy.lock tools/cargo.sh build --profile play -p rotland" >&2
  exit 2
fi

if [ "${#NAMES[@]}" -eq 0 ]; then
  for f in tests/rot/*.rot; do
    [ -e "$f" ] || continue
    NAMES+=("$(basename "$f" .rot)")
  done
fi
if [ "${#NAMES[@]}" -eq 0 ]; then
  echo "rotscript.sh: no scripts in tests/rot/" >&2
  exit 2
fi

# --out is wiped below: only scratch folders under /tmp are allowed
case "$OUT" in
  /tmp/?*) ;;
  *) echo "${0##*/}: --out must be a folder under /tmp (it is deleted first): $OUT" >&2; exit 2 ;;
esac
rm -rf "$OUT"
mkdir -p "$OUT"
LOG=""

# One command on our own port; prints the game's reply.
ctl() { tools/rot.sh --port "$PORT" "$@"; }

# True while a game answers on our port.
port_open() { (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null; }

# Closes a game left on our port (a crashed run) and waits until the port is free.
stop_game() {
  if port_open; then
    ctl quit >/dev/null 2>&1
  fi
  for _ in $(seq 1 40); do
    port_open || return 0
    sleep 0.5
  done
  return 1
}

# Newest reply text as one line, so a FAIL line never wraps.
one_line() { printf '%s\n' "$1" | paste -sd'|' -; }

# Runs one script. Prints nothing; returns 1 when it fails (FAIL_LINE/FAIL_STEP/FAIL_REPLY set).
FAIL_LINE=0
FAIL_STEP=""
FAIL_REPLY=""
run_script() {
  local name="$1"
  local save="$OUT/$name/save"
  LOG="$OUT/$name.log"
  rm -rf "$OUT/$name"
  mkdir -p "$save"
  printf '# rotscript %s (port %s, save %s)\n' "$name" "$PORT" "$save" >"$LOG"

  if ! stop_game; then
    FAIL_LINE=0
    FAIL_STEP="start"
    FAIL_REPLY="port $PORT is still busy"
    return 1
  fi
  local start code
  export ROT_SAVE_DIR="$save"
  start="$(ROT_BIN="$BIN" ctl start 2>&1)"
  code=$?
  unset ROT_SAVE_DIR
  printf '>>> start\n%s\n' "$start" >>"$LOG"
  if [ "$code" -ne 0 ]; then
    FAIL_LINE=0
    FAIL_STEP="start"
    FAIL_REPLY="$start"
    return 1
  fi

  local n=0 failed=0 step word rest reply
  LAST_REPLY=""
  while IFS= read -r line || [ -n "$line" ]; do
    n=$((n + 1))
    step="$(printf '%s' "${line%$'\r'}" | sed -e 's/^[[:space:]]*//' -e 's/[[:space:]]*$//')"
    case "$step" in ''|'#'*) continue ;; esac
    word="${step%% *}"
    rest=""
    if [ "$word" != "$step" ]; then rest="${step#* }"; fi

    case "$word" in
      wait)
        if ! [[ "$rest" =~ ^[0-9]+([.][0-9]+)?$ ]]; then
          failed=1; FAIL_LINE=$n; FAIL_STEP=$step; FAIL_REPLY="wait needs seconds (max 10)"
          break
        fi
        printf '>>> %s\n' "$step" >>"$LOG"
        sleep "$(awk -v s="$rest" 'BEGIN { if (s > 10) s = 10; printf "%.2f", s }')"
        ;;
      expect)
        if [ -z "$rest" ]; then
          failed=1; FAIL_LINE=$n; FAIL_STEP=$step; FAIL_REPLY="expect needs a regex"
          break
        fi
        printf '>>> %s\n' "$step" >>"$LOG"
        if ! printf '%s\n' "$LAST_REPLY" | grep -Eq -- "$rest"; then
          failed=1; FAIL_LINE=$n; FAIL_STEP=$step
          FAIL_REPLY="${LAST_REPLY:-no reply yet}"
          break
        fi
        ;;
      expect_not)
        if [ -z "$rest" ]; then
          failed=1; FAIL_LINE=$n; FAIL_STEP=$step; FAIL_REPLY="expect_not needs a regex"
          break
        fi
        printf '>>> %s\n' "$step" >>"$LOG"
        if printf '%s\n' "$LAST_REPLY" | grep -Eq -- "$rest"; then
          failed=1; FAIL_LINE=$n; FAIL_STEP=$step
          FAIL_REPLY="$LAST_REPLY"
          break
        fi
        ;;
      expect_log)
        if [ -z "$rest" ]; then
          failed=1; FAIL_LINE=$n; FAIL_STEP=$step; FAIL_REPLY="expect_log needs a regex"
          break
        fi
        printf '>>> %s\n' "$step" >>"$LOG"
        found=0
        reply=""
        # A toast lands a frame or two later, so look again for up to about 4 s
        for _ in $(seq 1 8); do
          reply="$(ctl log 50 2>&1)"
          if printf '%s\n' "$reply" | grep -Eq -- "$rest"; then found=1; break; fi
          sleep 0.5
        done
        printf '%s\n' "$reply" >>"$LOG"
        if [ "$found" -eq 0 ]; then
          failed=1; FAIL_LINE=$n; FAIL_STEP=$step
          FAIL_REPLY="log 50: no match (last: $(one_line "$(printf '%s\n' "$reply" | tail -2)"))"
          break
        fi
        LAST_REPLY="$reply"
        ;;
      goto_first)
        printf '>>> %s\n' "$step" >>"$LOG"
        reply="$(ctl near 40 "$rest" 2>&1)"
        printf 'near 40 %s\n%s\n' "$rest" "$reply" >>"$LOG"
        case "$reply" in
          ERR*)
            failed=1; FAIL_LINE=$n; FAIL_STEP=$step; FAIL_REPLY="$reply"; break ;;
        esac
        local id
        id="$(printf '%s\n' "$reply" | sed -n '2p' | awk '{print $2}')"
        if [ -z "$id" ]; then
          failed=1; FAIL_LINE=$n; FAIL_STEP=$step; FAIL_REPLY="no $rest within 40 m"
          break
        fi
        reply="$(ctl goto "$id" 2>&1)"
        printf 'goto %s\n%s\n' "$id" "$reply" >>"$LOG"
        case "$reply" in
          ERR*)
            failed=1; FAIL_LINE=$n; FAIL_STEP=$step; FAIL_REPLY="$reply"; break ;;
        esac
        LAST_REPLY="$reply"
        ;;
      wait_until)
        local pat="${rest% *}" max="${rest##* }"
        if [ "$pat" = "$rest" ] || ! [[ "$max" =~ ^[0-9]+$ ]]; then
          failed=1; FAIL_LINE=$n; FAIL_STEP=$step
          FAIL_REPLY="usage: wait_until <regex> <max seconds>"
          break
        fi
        printf '>>> %s\n' "$step" >>"$LOG"
        found=0
        local i=0 polls=$((max * 2))
        while [ "$i" -lt "$polls" ]; do
          LAST_REPLY="$(ctl state 2>&1)"
          if printf '%s\n' "$LAST_REPLY" | grep -Eq -- "$pat"; then found=1; break; fi
          sleep 0.5
          i=$((i + 1))
        done
        printf '%s\n' "$LAST_REPLY" >>"$LOG"
        if [ "$found" -eq 0 ]; then
          failed=1; FAIL_LINE=$n; FAIL_STEP=$step
          FAIL_REPLY="${LAST_REPLY:-no reply}"
          break
        fi
        ;;
      *)
        read -r -a words <<<"$step"
        reply="$(ctl "${words[@]}" 2>&1)"
        printf '>>> %s\n%s\n' "$step" "$reply" >>"$LOG"
        case "$reply" in
          ERR*)
            failed=1; FAIL_LINE=$n; FAIL_STEP=$step; FAIL_REPLY="$reply"; break ;;
        esac
        LAST_REPLY="$reply"
        ;;
    esac
  done <"tests/rot/$name.rot"

  # Always close the game, also after a failure, and wait until the port is free again
  ctl quit >/dev/null 2>&1
  for _ in $(seq 1 40); do
    port_open || break
    sleep 0.5
  done
  [ "$failed" -eq 0 ]
}

pass=0
for name in "${NAMES[@]}"; do
  if [ ! -f "tests/rot/$name.rot" ]; then
    echo "FAIL $name: tests/rot/$name.rot not found"
    continue
  fi
  if run_script "$name"; then
    echo "PASS $name"
    pass=$((pass + 1))
  else
    echo "FAIL $name line $FAIL_LINE: $FAIL_STEP -> $(one_line "$FAIL_REPLY")"
  fi
done

total="${#NAMES[@]}"
if [ "$pass" -eq "$total" ]; then
  echo "PASS $pass/$total"
  exit 0
fi
echo "FAIL $((total - pass))/$total"
exit 1
