#!/usr/bin/env bash
# Simultaneous allocations, sticky checkout, explicit exclusion, release and stale owner.
set -euo pipefail
D=$(realpath "$(dirname "$0")/devin-mac")
d=$(mktemp -d); trap 'rm -rf "$d"' EXIT
export HOME=$d
base=$HOME/.cache/pimate-devin-mac
mkdir -p "$base" "$base-2" "$d"/{a,b,c}
for n in 1 2; do printf 'devin-%032x\n' "$n"; done >"$d/ids"
head -1 "$d/ids" >"$base/session"; tail -1 "$d/ids" >"$base-2/session"
(cd "$d/a" && "$D" status >"$d/a.log") & a=$!
(cd "$d/b" && "$D" status >"$d/b.log") & b=$!
wait "$a"; wait "$b"
! cmp -s "$d/a.log" "$d/b.log" || exit 1
(cd "$d/a" && "$D" status | cmp - "$d/a.log")
cd "$d/c"
if "$D" status || DEVIN_MAC_STATE_DIR=$base "$D" down; then exit 1; fi
(cd "$d/a" && "$D" down)
"$D" status | cmp - "$d/a.log"
touch -d '3 hours ago' "$base/owner" "$base-2/owner"
(cd "$d/a" && "$D" status)

# Include normalized IDs and both actual ports, even across explicit/custom slots.
rm -f "$base"/{owner,resources} "$base-2"/{owner,resources}
aid=$(cat "$base/session"); bid=$(cat "$base-2/session")
(cd "$d/a" && DEVIN_MAC_STATE_DIR=$base "$D" status >/dev/null)
cd "$d/b"; export DEVIN_MAC_STATE_DIR=$base-2
reject() { if "$@"; then echo "unexpected success: $*" >&2; exit 1; fi; }
reject "$D" use "https://app.devin.ai/sessions/${aid#devin-}/"
reject env DEVIN_MAC_SESSION="${aid#devin-}" "$D" status
reject env DEVIN_MAC_VNC_PORT=2222 "$D" status
"$D" status >/dev/null; grep -q "^$bid 2223 16081 " "$base-2/resources"
reject env DEVIN_MAC_STATE_DIR="$d/custom" DEVIN_MAC_SESSION="$bid" DEVIN_MAC_SSH_PORT=2230 DEVIN_MAC_VNC_PORT=16090 "$D" status
"$D" down
# Legacy tunnels have no owner record: only an explicit matching down may release them.
setsid bash -c 'exec -a "devin forward (legacy test)" sleep 30' & legacy=$!
echo "$legacy" >"$base-2/tunnel.pid"; echo "$bid" >"$base-2/tunnel.session"
actual=$(printf 'devin-%032d' 3); echo "$actual" >"$base-2/tunnel.session"
reject env DEVIN_MAC_STATE_DIR="$d/custom" DEVIN_MAC_SSH_PORT=2230 DEVIN_MAC_VNC_PORT=16090 "$D" use "$actual"
echo "$bid" >"$base-2/tunnel.session"
reject "$D" status
reject env DEVIN_MAC_SESSION="$aid" "$D" down
"$D" down; wait "$legacy" || :

# Changing owners/ports must stop the old forward before publishing the new lease.
DEVIN_MAC_SSH_PORT=2240 "$D" status >/dev/null
setsid bash -c 'exec -a "devin forward (stale test)" sleep 30' & stale=$!
echo "$stale" >"$base-2/tunnel.pid"; echo "$bid" >"$base-2/tunnel.session"
touch -d '3 hours ago' "$base-2/owner"
(cd "$d/c" && "$D" status >/dev/null)
[[ ! -f $base-2/tunnel.pid ]] && ! kill -0 "$stale" 2>/dev/null || exit 1
# A forward that ignores TERM must keep its reservation.
setsid bash -c 'trap "" TERM; exec -a "devin forward (busy test)" sleep 30' & busy=$!
echo "$busy" >"$base-2/tunnel.pid"; touch -d '3 hours ago' "$base-2/owner"
reject "$D" status
[[ $(cat "$base-2/owner") == "$d/c" ]]; kill -KILL "$busy"; wait "$busy" 2>/dev/null || :
