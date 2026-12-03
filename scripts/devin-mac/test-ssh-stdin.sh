#!/usr/bin/env bash
# Linux-side regression: the connection probe must not consume a piped remote script.
set -eu
d=$(mktemp -d)
export HOME=$d
D=$(realpath "$(dirname "$0")/devin-mac")
printf '#!/bin/sh\nexec sleep 30\n' >"$d/devin"; chmod +x "$d/devin"
bash -c 'exec -a "devin forward (test)" sleep 30' & pid=$!
trap 'kill "$pid" 2>/dev/null || :; rm -rf "$d"' EXIT
export DEVIN_MAC_STATE_DIR="$d" DEVIN_MAC_SESSION=devin-00000000000000000000000000000000
git rev-parse --show-toplevel >"$d/owner"
printf '%s\n' "$pid" >"$d/tunnel.pid"
printf '%s\n' "$DEVIN_MAC_SESSION" >"$d/tunnel.session"
cat >"$d/ssh" <<'MOCK'
#!/usr/bin/env bash
# The probe would consume stdin if the caller failed to redirect it.
case ${!#} in true|cat) cat ;; esac
MOCK
chmod +x "$d/ssh"
export PATH="$d:$PATH"
result=$(printf 'payload' | "$D" ssh cat)
[[ $result == payload ]]
first=$(cat "$d/wait")
"$D" up
[[ $(cat "$d/wait") == "$first" ]]
read -r _ wait_pid _ <<<"$first"
"$D" down
[[ ! -f $d/wait && ! -f $d/owner ]]
# A reparented process may briefly remain a zombie.
for _ in {1..20}; do
  [[ -e /proc/$wait_pid/stat && $(awk '{print $3}' "/proc/$wait_pid/stat") != Z ]] || break
  sleep 0.05
done
[[ ! -e /proc/$wait_pid/stat || $(awk '{print $3}' "/proc/$wait_pid/stat") == Z ]]
