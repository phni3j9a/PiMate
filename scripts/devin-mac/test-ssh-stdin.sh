#!/usr/bin/env bash
# Linux-side regression: the connection probe must not consume a piped remote script.
set -eu
d=$(mktemp -d)
export HOME=$d
D=$(realpath "$(dirname "$0")/devin-mac")
cat >"$d/devin" <<'MOCK'
#!/usr/bin/env bash
[[ ${!#} =~ (/tmp/devin-mac-[0-9a-f-]+) ]] || exit 1
marker=${BASH_REMATCH[1]}; [[ ! -f $HOME/no-ticks ]] || exit 1
while [[ -f $marker ]]; do date +%s >"$marker.tick"; sleep 1; done
MOCK
chmod +x "$d/devin"
bash -c 'exec -a "devin forward (test)" sleep 120' & pid=$!
trap 'kill "$pid" 2>/dev/null || :; rm -rf "$d"' EXIT
export DEVIN_MAC_STATE_DIR="$d" DEVIN_MAC_SESSION=devin-00000000000000000000000000000000
git rev-parse --show-toplevel >"$d/owner"
printf '%s\n' "$pid" >"$d/tunnel.pid"
printf '%s\n' "$DEVIN_MAC_SESSION" >"$d/tunnel.session"
cat >"$d/ssh" <<'MOCK'
#!/usr/bin/env bash
# The probe would consume stdin if the caller failed to redirect it.
case ${!#} in
true|cat) cat ;;
devin@127.0.0.1) : ;;
*) cd "$HOME"; bash -c "${!#}" ;;
esac
MOCK
chmod +x "$d/ssh"
export PATH="$d:$PATH"
result=$(printf 'payload' | "$D" ssh cat)
[[ $result == payload ]]
first=$(cat "$d/wait")
"$D" up
[[ $(cat "$d/wait") == "$first" ]]
read -r token wait_pid _ <<<"$first"
echo 0 >"/tmp/devin-mac-$token"  # force replacement, not renewal
"$D" up
[[ $(cat "$d/wait") != "$first" ]]
# A new CLI client without a remote tick must not enter a remote job.
touch "$d/no-ticks"; read -r token wait_pid _ <"$d/wait"; echo 0 >"/tmp/devin-mac-$token"
printf '#!/bin/bash\nif [[ $3 == 60 ]]; then shift 3; exec /usr/bin/timeout 3 "$@"; fi\nexec /usr/bin/timeout "$@"\n' >"$d/timeout"
chmod +x "$d/timeout"
if "$D" ssh "touch $d/ran"; then exit 1; fi
[[ ! -e $d/ran && ! -f $d/wait ]]
rm "$d/no-ticks" "$d/timeout"
"$D" up; first=$(cat "$d/wait")
read -r _ wait_pid _ <<<"$first"
"$D" down
[[ ! -f $d/wait && ! -f $d/owner ]]
# A reparented process may briefly remain a zombie.
for _ in {1..20}; do
  [[ -e /proc/$wait_pid/stat && $(awk '{print $3}' "/proc/$wait_pid/stat") != Z ]] || break
  sleep 0.05
done
[[ ! -e /proc/$wait_pid/stat || $(awk '{print $3}' "/proc/$wait_pid/stat") == Z ]]

# sync <path> belongs to the target checkout, even when invoked from elsewhere.
# Different local parents with the same basename must not overwrite or clean it.
git init -q "$d/a/same"; git init -q "$d/b/SAME"
fake_tunnel() { echo "$pid" >"$d/tunnel.pid"; echo "$DEVIN_MAC_SESSION" >"$d/tunnel.session"; }
# Seed an existing lease and fake a reachable tunnel.
printf '#!/bin/sh\ntouch "$HOME/synced"\n' >"$d/rsync"; chmod +x "$d/rsync"
git -C "$d/a/same" rev-parse --show-toplevel >"$d/owner"; fake_tunnel
(cd "$d/b" && "$D" sync "$d/a/same")
[[ $(cat "$d/owner") == "$d/a/same" && -f $d/synced ]]; rm "$d/synced"
(cd "$d/a/same" && "$D" down)
cd "$d/b/SAME"; pwd -P >"$d/owner"; fake_tunnel
if "$D" sync || "$D" ios clean; then exit 1; fi
for dst in WORK WORK/Same dERivedData DerivedData/another .devin-mac Library/Developer; do
  if "$D" sync . "$dst"; then exit 1; fi
done
[[ ! -e $d/synced ]]
# A deleted origin cannot block use/down or send the old token to a new session.
old=$DEVIN_MAC_SESSION; unset DEVIN_MAC_SESSION; echo "$old" >"$d/session"
echo '#!/bin/sh' >"$d/script"; echo 'exit 1' >>"$d/script"; chmod +x "$d/script"
read -r expired _ <"$d/wait"
rm "$d/tunnel.pid" "$d/tunnel.session"
new=$(printf 'devin-%032d' 1); "$D" use "$new" 2>"$d/warning"
grep -q "could not cancel wait on $old" "$d/warning"
[[ $(cat "$d/session") == "$new" && ! -f $d/wait ]]
"$D" down
rm -f "/tmp/devin-mac-$expired" "/tmp/devin-mac-$expired.tick"
