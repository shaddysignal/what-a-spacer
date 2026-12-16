#!/bin/sh
# Full-path smoke test without Steam: two game windows on localhost, each played from the first menu
# to the exit button through mouse and keyboard events only (see tools/smoke_dev.gd for the script).
# Run from the repo root:  tools/smoke_dev.sh            (needs a built rust/target/debug library)
#                          SMOKE_SHOW=1 tools/smoke_dev.sh        to watch it being played
# Exits 0 only if both windows end with PASS, both left through the game's own exit button, and
# neither log has an error or warning other than the two the script provokes on purpose.
# Logs and screenshots: $TMPDIR/spacers-smoke/
set -u
root=$(cd "$(dirname "$0")/.." && pwd)
port=${SMOKE_PORT:-24575}
out="${TMPDIR:-/tmp}/spacers-smoke"
rm -rf "$out"; mkdir -p "$out"
host_log="$out/host.log"
client_log="$out/client.log"
# Where the two windows live:
#   default          a virtual display (Xvfb): nothing appears on the desktop, pictures are saved
#   SMOKE_SHOW=1     a nested display (Xephyr): one window on the desktop with both games in it
# A display of their own keeps both windows drawn and side by side whatever the window manager does.
# (Godot's own --headless has no window to click in, so it cannot play this test.)
xpid=""
number=${SMOKE_DISPLAY:-97}
if [ "${SMOKE_SHOW:-0}" = "1" ]; then
	Xephyr ":$number" -screen 1900x1000 -title "Spacers smoke test" >"$out/display.log" 2>&1 &
else
	Xvfb ":$number" -screen 0 1900x1000x24 -nolisten tcp >"$out/display.log" 2>&1 &
fi
xpid=$!
trap 'kill "$xpid" 2>/dev/null' EXIT
tries=0
until xdpyinfo -display ":$number" >/dev/null 2>&1; do
	tries=$((tries + 1))
	if [ "$tries" -gt 50 ] || ! kill -0 "$xpid" 2>/dev/null; then
		echo "CHECK cannot start a display :$number (see $out/display.log; SMOKE_DISPLAY picks another number)"
		exit 1
	fi
	sleep 0.1
done
export DISPLAY=":$number"
unset WAYLAND_DISPLAY

run() { # role, window x position
	godot --resolution 940x1000 --position "$2,0" --path "$root/godot" -s "$root/tools/smoke_dev.gd" -- \
		--dev="127.0.0.1:$port" --smoke="$1" --smoke-out="$out"
}

run host 0 >"$host_log" 2>&1 &
host=$!
# the second window starts once the first one is hosting
tries=0
until grep -q "^SMOKE host hosting" "$host_log" 2>/dev/null; do
	tries=$((tries + 1))
	if [ "$tries" -gt 60 ] || ! kill -0 "$host" 2>/dev/null; then
		break
	fi
	sleep 0.5
done
run join 960 >"$client_log" 2>&1 &
client=$!

wait "$host"; host_rc=$?
wait "$client"; client_rc=$?
grep -h "^SMOKE" "$host_log" "$client_log"

rc=0
[ "$host_rc" -eq 0 ] && [ "$client_rc" -eq 0 ] || { echo "CHECK exit codes: host $host_rc, client $client_rc"; rc=1; }
grep -q "^SMOKE host PASS" "$host_log" || { echo "CHECK no host PASS"; rc=1; }
grep -q "^SMOKE join PASS" "$client_log" || { echo "CHECK no join PASS"; rc=1; }

# Anything that looks like trouble fails the run, except what the script provokes on purpose:
# hosting on the busy port and joining the session in progress (asked by the second window).
# The V-Sync warning comes from the virtual display, not from the game.
allowed="Couldn't create an ENet host|cannot listen on port|refused: The session has already started|Not joining: The session has already started|Could not set V-Sync mode"
for log in "$host_log" "$client_log"; do
	bad=$(grep -nE "ERROR|WARN|panic|SCRIPT|Parse Error|leaked" "$log" | grep -vE "^[0-9]+:SMOKE " | grep -vE "$allowed")
	if [ -n "$bad" ]; then
		echo "CHECK unexpected lines in $log:"
		echo "$bad"
		rc=1
	fi
done
[ "$rc" -eq 0 ] && echo "SMOKE ALL PASS ($out)" || echo "SMOKE FAILED ($out)"
exit "$rc"
