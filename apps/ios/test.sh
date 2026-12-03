#!/usr/bin/env bash
# Run on a *disposable*, shut-down simulator. No personal registration or TS Host is used.
set -euo pipefail
if [[ $# != 1 || ! $1 =~ ^[0-9a-fA-F]{8}(-[0-9a-fA-F]{4}){3}-[0-9a-fA-F]{12}$ ]]; then
  echo 'usage: apps/ios/test.sh <disposable-simulator-UDID>' >&2; exit 64
fi
id=$1
suite=${PIMATE_IOS_SUITE:-all}
case $suite in all|machine|light|dark|large) ;; *) echo 'Unknown iOS suite' >&2; exit 64;; esac
umask 077
cd "$(dirname "$0")/../.."
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR="$PWD/target"
lab=$(mktemp -d /tmp/pimate-ios.XXXXXX)
export PIMATE_RUN_DIR="$lab/run" PIMATE_CONFIG_DIR="$lab/config" PI_CODING_AGENT_DIR="$lab/agent" XDG_CONFIG_HOME="$lab/xdg"
fixtures=(); links=(); booted=
stop_fixtures() {
  for pid in ${fixtures[@]+"${fixtures[@]}"}; do kill -TERM "$pid" 2>/dev/null || :; wait "$pid" || :; done
  fixtures=()
}
cleanup() {
  stop_fixtures
  for file in ${links[@]+"${links[@]}"}; do rm -f "$file"; done
  if [[ -n $booted ]]; then xcrun simctl shutdown "$id"; fi
  rm -rf "$lab"
}
trap cleanup EXIT
xcrun simctl boot "$id"; booted=yes
if [[ ${GITHUB_ACTIONS:-} == true ]]; then
  # A headless iOS 26 simulator can time out on simctl pbcopy. Do not sync links to the Mac.
  defaults write com.apple.iphonesimulator PasteboardAutomaticSync -bool false
  open -a "${DEVELOPER_DIR:-$(xcode-select -p)}/Applications/Simulator.app" --args -CurrentDeviceUDID "$id"
fi
xcrun simctl bootstatus "$id" -b
# Only generated swatches enter this disposable photo library.
python3 - "$lab" <<'PHOTOS'
import base64, runpy, sys
from pathlib import Path
picture = runpy.run_path('scripts/android-demo.py')['picture']
for n in range(4):
    (Path(sys.argv[1]) / f'swatch-{n}.png').write_bytes(base64.b64decode(picture(n, True)['data']))
PHOTOS
xcrun simctl addmedia "$id" "$lab"/swatch-*.png
build="$PWD/apps/ios/build"
xcb=(xcodebuild -destination "id=$id" -parallel-testing-enabled NO)
if [[ ${PIMATE_IOS_PREBUILT:-0} == 1 ]]; then
  xcb+=(-xctestrun "$build"/Build/Products/*.xctestrun)
else
  apps/ios/prepare.sh
  xcb+=(-project apps/ios/PiMate.xcodeproj -scheme PiMate -derivedDataPath "$build")
  "${xcb[@]}" build-for-testing
fi
xcrun simctl install "$id" "$build/Build/Products/Debug-iphonesimulator/PiMate.app"
link="$(xcrun simctl get_app_container "$id" dev.pimate.app.rs.debug data)/Library/Caches/pimate-test-link"
mkdir -p "$(dirname "$link")"
# Bring the app to the foreground before using the iOS 26 pasteboard on a fresh simulator.
SIMCTL_CHILD_PIMATE_TEST_STORE=1 xcrun simctl launch "$id" dev.pimate.app.rs.debug
cargo build --locked -p pimate-host
start_fixture() {
  local n=$1 fixture_pid
  # Completed journeys no longer need their live Hosts and streaming mock agents.
  if (( n > 2 )); then stop_fixtures; fi
  if (( n <= 2 )); then file="$link-$n"; else file="$lab/link-$n"; fi
  links+=("$file")
  PIMATE_DEMO_NAME="デモ PC" scripts/android-demo.py >"$lab/fixture-$n" 2>&1 &
  fixture_pid=$!; fixtures+=("$fixture_pid")
  for _ in {1..60}; do
    grep -q '^pimate://pair?' "$lab/fixture-$n" && break
    kill -0 "$fixture_pid" 2>/dev/null || break
    sleep 1
  done
  if ! grep -q '^pimate://pair?' "$lab/fixture-$n"; then
    echo "Fixture $n did not produce a pairing link:" >&2
    return 1
  fi
  grep -m1 '^pimate://pair?' "$lab/fixture-$n" | tr -d '\r\n' >"$file"
  [[ -s $file ]]
  # Trust only the port announced by this process; never derive the expected address from a link.
  fixture_port=$(awk '$1 == "adb" && $4 == "reverse" && $5 == $6 && $5 ~ /^tcp:[0-9]+$/ {print substr($5,5)}' "$lab/fixture-$n")
  [[ $fixture_port =~ ^[0-9]+$ ]] && (( fixture_port > 0 && fixture_port <= 65535 && fixture_port != 47800 )) || return 1
  # Exercise the same HTTP listener (including the management proxy) without consuming the link.
  curl --noproxy '*' --silent --show-error --fail --max-time 3 --retry 5 --retry-all-errors --retry-delay 1 \
    "http://127.0.0.1:$fixture_port/health" > /dev/null
  export TEST_RUNNER_PIMATE_FIXTURE_PORT=$fixture_port
}
copy_link() {
  # Only retry a transport timeout while seeding the disposable clipboard, never a UI tap.
  local rc
  xcrun simctl pbcopy "$id" <"$file" || {
    rc=$?; [[ $rc == 60 ]] || return "$rc"
    xcrun simctl pbcopy "$id" <"$file"
  }
  rm -f "$file"
}
# Reuse the loopback management fixture for Host 1 only. Never contact an actual provider.
if [[ $suite == all || $suite == machine ]]; then
  ws_version=$(node -p 'require("./packages/pimate/package-lock.json").packages["node_modules/ws"].version')
  npm install --prefix "$lab/ws" --ignore-scripts --no-audit --no-fund "ws@$ws_version"
  NODE_PATH="$lab/ws/node_modules" PIMATE_DEMO_SCREENS=list start_fixture 1
  start_fixture 2
  result="$build/Tests-$(date +%s).xcresult"
  TEST_RUNNER_PIMATE_REQUIRE_DEMO=1 "${xcb[@]}" -only-testing:PiMateTests -resultBundlePath "$result" test-without-building
  [[ ! -e $link-1 && ! -e $link-2 ]]
  # One fresh link for the failure/retry and edit journey; do not reuse the screenshot fixture.
  PIMATE_DEMO_REJECT_FIRST_TREE=1 start_fixture 3
  copy_link
  TEST_RUNNER_PIMATE_REQUIRE_DEMO=1 "${xcb[@]}" -only-testing:PiMateUITests/ProbeTests/testSheetOperations test-without-building
fi
if [[ $suite == all || $suite == light ]]; then
  # Exercise the two first-pairing routes separately; each uses a fresh link and test-store namespace.
  agent_start=$SECONDS
  PIMATE_DEMO_CHAT_FAILURE=1 start_fixture 4
  copy_link
  TEST_RUNNER_PIMATE_CHAT_FIXTURE=1 TEST_RUNNER_PIMATE_DEMO_CHAT_FAILURE=1 "${xcb[@]}" -only-testing:PiMateUITests/AgentReviewJourney/testChatPages test-without-building
  printf 'AgentReviewJourney (#52; fixture + UI): %d s\n' "$((SECONDS-agent_start))" | tee -a "${GITHUB_STEP_SUMMARY:-/dev/null}"
fi
if [[ $suite == all || $suite == machine ]]; then
  NODE_PATH="$lab/ws/node_modules" PIMATE_DEMO_SCREENS=list PIMATE_DEMO_GITHUB_TABLES=1 PIMATE_DEMO_DRAWER_BOT=1 start_fixture 5
  copy_link
  machine_result="$build/Machine-$(date +%s).xcresult"
  TEST_RUNNER_PIMATE_SCREEN_FIXTURE=list TEST_RUNNER_PIMATE_DEMO_GITHUB_TABLES=1 TEST_RUNNER_PIMATE_DEMO_DRAWER_BOT=1 "${xcb[@]}" -only-testing:PiMateUITests/ProbeTests/testMachineScreens -resultBundlePath "$machine_result" test-without-building
  xcrun xcresulttool export attachments --path "$machine_result" --output-path "$build/attachments/machine"
fi
failed=0
for variant in light dark large; do
  [[ $suite == all || $suite == "$variant" ]] || continue
  mode=light; size=large
  [[ $variant != dark ]] || mode=dark
  [[ $variant != large ]] || size=extra-extra-extra-large
  xcrun simctl ui "$id" appearance "$mode"
  xcrun simctl ui "$id" content_size "$size"
  start_fixture 6
  copy_link
  result="$build/$variant-$(date +%s).xcresult"
  journey() {
    TEST_RUNNER_PIMATE_REQUIRE_DEMO=1 TEST_RUNNER_PIMATE_VARIANT="$variant" "${xcb[@]}" -only-testing:PiMateUITests/ProbeTests/testJourney -resultBundlePath "$result" test-without-building
  }
  # Retry only XCTest's simulator launch failure, before the journey has consumed its link.
  if journey 2>&1 | tee "$lab/journey.log"; then ok=1
  elif grep -Eq 'testJourney] : Failed to get launch progress.*reason: Busy .*is installing or uninstalling' "$lab/journey.log"; then
    result="${result%.xcresult}-retry.xcresult"
    if journey; then ok=1; else ok=0; fi
  else ok=0; fi
  if (( ok )); then
    # The last copy is a table from the demo, not just its visible cells. Never log the clipboard.
    xcrun simctl pbpaste "$id" >"$lab/copied"
    python3 - "$lab/copied" <<'TABLE' || failed=1
import runpy, sys
from pathlib import Path
body = runpy.run_path('scripts/android-demo.py')['BODY']
tables = [p for p in body.split('\n\n') if p.startswith('|')]
if Path(sys.argv[1]).read_text().rstrip('\n') not in tables:
    sys.exit('Copied text did not match a complete fixture Markdown table')
TABLE
  else
    failed=1
  fi
  mkdir -p "$build/attachments/$variant"
  xcrun xcresulttool export attachments --path "$result" --output-path "$build/attachments/$variant"
done
exit "$failed"
