#!/bin/bash
# Starts a built app without a game or a screen and checks that it answers and stops cleanly.
# Usage: smoke_test.sh <path to the GenshinHelper program> <empty folder for its data>
set -euo pipefail
program=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
data=$2 port=18765
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$(dirname "$0")/../../rust/Cargo.toml" | head -1)
cd "$data" # inside a source checkout the app would keep its data there
export XDG_DATA_HOME=$data GH_DESKTOP_SANDBOX=1
fail() { echo "FAIL: $*"; tail -40 "$data/app.log" 2> /dev/null || true; exit 1; }

"$program" --sync-data || fail "--sync-data"
find "$data" -name multimap_v4.json -size +100k | grep -q . || fail "no map data"

"$program" --no-tray --port "$port" > "$data/app.log" 2>&1 &
pid=$!
trap 'kill -9 "$pid" 2> /dev/null || true' EXIT
status=
for _ in $(seq 60); do
  status=$(curl -s --max-time 2 "http://127.0.0.1:$port/status" || true)
  [ -n "$status" ] && break
  kill -0 "$pid" 2> /dev/null || fail "the app stopped by itself"
  sleep 1
done
echo "$status" | grep -q "\"version\":\"$version\"" || fail "/status: $status"

# Requests are judged by the program and the web page behind them; 200 for this very script shows
# that the app can tell which program is calling.
expect() {
  local want=$1 path=$2 code
  shift 2
  code=$(curl -s -o /dev/null -w '%{http_code}' "$@" "http://127.0.0.1:$port$path")
  [ "$code" = "$want" ] || fail "$path $* gave $code, not $want"
}
extension=chrome-extension://nfkijdoblmphmdljfogooajhbldkeojh
expect 200 /internal/firefox_token
expect 200 /poll?since=0 -H "Origin: $extension"
expect 403 /internal/firefox_token -H "Origin: $extension"
expect 403 /status -H "Origin: https://example.com"

if [ "$(uname)" = Darwin ]; then
  # Features this version does not have must not look switched on.
  for path in set_nav_hud set_radar set_audio; do
    reply=$(curl -s -X POST -d '{"enabled":true}' "http://127.0.0.1:$port/$path")
    echo "$reply" | grep -q '"\(nav_hud\|radar\|audio\)_enabled":false' || fail "$path: $reply"
  done
fi

kill -INT "$pid"
for _ in $(seq 20); do
  kill -0 "$pid" 2> /dev/null || { echo "smoke test passed (v$version)"; exit 0; }
  sleep 0.5
done
fail "still running 10 seconds after SIGINT"
