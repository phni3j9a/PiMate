#!/usr/bin/env bash
# macOS tools are stubbed: exactly one device, no pairing with a reserved port,
# and no mock link in output even when xcodebuild fails after reading the clipboard.
set -euo pipefail
D=$(realpath "$(dirname "$0")/ios-vm.sh")
d=$(mktemp -d); trap 'rm -rf "$d"' EXIT
export HOME=$d PATH="$d/bin:$PATH" TMPDIR="$d"
mkdir -p "$d/bin" "$d/work/tree/apps/ios" "$d/work/tree/scripts"
for tool in cargo curl; do printf '#!/bin/sh\nexit 0\n' >"$d/bin/$tool"; done
printf '#!/bin/sh\nexit 0\n' >"$d/work/tree/apps/ios/prepare.sh"
cat >"$d/bin/xcrun" <<'MOCK'
#!/bin/sh
echo "$*" >>"$HOME/sim"
case "$2" in iphonesimulator) echo 26.5 ;; create) echo 00000000-0000-0000-0000-000000000001 ;; pbcopy) cat >"$HOME/clipboard" ;; esac
MOCK
cat >"$d/bin/xcodebuild" <<'MOCK'
#!/bin/sh
printf '%s\n' "$*" >>"$HOME/xcb"
if [ "${TEST_RUNNER_PIMATE_FIXTURE_PORT:-}" = 12345 ]; then
  grep -q 'not-for-logs' "$HOME/clipboard" && touch "$HOME/tested"
  exit 9
fi
MOCK
cat >"$d/work/tree/scripts/android-demo.py" <<'MOCK'
#!/bin/sh
echo "adb -s SERIAL reverse tcp:$PORT tcp:$PORT"
echo 'pimate://pair?not-for-logs'
exec sleep 15
MOCK
chmod +x "$d/bin/"* "$d/work/tree/apps/ios/prepare.sh" "$d/work/tree/scripts/android-demo.py"
bash "$D" tree build
bash "$D" tree test -only-testing:PiMateTests/FoundationTests
[[ $(grep -c 'simctl create ' "$d/sim") == 1 ]]
grep -q -- '-destination id=00000000-0000-0000-0000-000000000001' "$d/xcb"
for port in 47800 12345; do
  if PORT=$port bash "$D" tree ui AgentReviewJourney/testChatPages >"$d/log" 2>&1; then exit 1; fi
  ! grep -q not-for-logs "$d/log" || exit 1
  [[ ! -s $d/clipboard ]]
  if [[ $port == 47800 ]]; then grep -q 'Invalid mock Host port' "$d/log"; else [[ -e $d/tested ]]; fi
done
# Recover a uniquely marked mock after a lost ssh session; never kill by name alone.
lab=$(mktemp -d /tmp/pimate-ios.XXXXXX)
printf 'import time; time.sleep(15)\n' >"$d/work/tree/scripts/android-demo.py"
(cd "$d/work/tree" && exec python3 scripts/android-demo.py "$lab") & orphan=$!
for _ in {1..50}; do [[ $(ps -ww -p "$orphan" -o command=) == *" scripts/android-demo.py $lab" ]] && break; sleep 0.05; done
printf '%s %s\n' "$orphan" "$lab" >"$d/.devin-mac/ios/tree/mock"
bash "$D" tree clean
[[ ! -e $lab ]] && ! kill -0 "$orphan" 2>/dev/null || exit 1
[[ ! -e $d/.devin-mac/ios/tree ]]
