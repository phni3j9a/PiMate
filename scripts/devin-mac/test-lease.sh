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
