#!/usr/bin/env bash
# Pictures of every shop screen:  tools/neon_round/pics_shops.sh before|after
# Writes neon/pics/<name>/*.png and one sheet neon/pics/<name>.jpg. Build first (cargo build).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
OUT="$PWD/neon/pics/${1:?before or after}"
rm -rf "$OUT"; mkdir -p "$OUT"
SAVES="$(mktemp -d)"
trap 'rm -rf "$SAVES"' EXIT
shot() {
  local name="$1"; shift
  rm -rf "${SAVES:?}/s"; mkdir "$SAVES/s"
  flock /tmp/rotland-heavy.lock timeout 120 target/debug/rotland --save-dir="$SAVES/s" \
    --shot="$OUT/$name.png" "$@" >"$SAVES/log" 2>&1 || true
  if [ -f "$OUT/$name.png" ]; then echo "ok   $name"; else echo "FAIL $name"; tail -3 "$SAVES/log"; fi
}
GIVE=--give=scrap_metal:60,rifle_ammo:30
shot camp_shop --camp-screen=shop "$GIVE"
shot camp_bank --camp-screen=bank "$GIVE"
shot camp_guild --camp-screen=guild "$GIVE"
shot gunsmith_buy --gunsmith=buy "$GIVE"
shot gunsmith_sell --gunsmith=sell "$GIVE"
shot gunsmith_repair --gunsmith=repair "$GIVE" --wear=pistol:0.25
shot gunsmith_upgrade --gunsmith=upgrade "$GIVE" --weapon=rifle --mods=rifle:scope_4x,suppressor
shot town_shop --gunsmith-town=dusthollow
shot rooftop_trader --metro=rooftop_trader
python3 -I tools/pic_sheet.py "$PWD/neon/pics/$1.jpg" "$OUT" --cols 3 --width 2100
