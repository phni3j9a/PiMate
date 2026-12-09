#!/usr/bin/env bash
# Executed on macOS via ssh. Never look up a device to operate on by name.
set -euo pipefail
umask 077
name=$1; action=$2; state=$HOME/.devin-mac/ios/$name
build=$HOME/DerivedData/devin-mac/$name
mkdir -p "$state"
if [[ -f $state/udid ]]; then
	read -r id <"$state/udid"
	[[ $id =~ ^[a-fA-F0-9]{8}(-[a-fA-F0-9]{4}){3}-[a-fA-F0-9]{12}$ ]] || exit 1
else
	case $action in clean) exit 0 ;; shot) echo 'no simulator: run ios build first' >&2; exit 1 ;; esac
	runtime=$(xcrun --sdk iphonesimulator --show-sdk-version)
	id=$(xcrun simctl create "PiMate-$name" com.apple.CoreSimulator.SimDeviceType.iPhone-15 "com.apple.CoreSimulator.SimRuntime.iOS-${runtime//./-}")
	echo "$id" >"$state/udid"
fi
case $action in
clean)
	# A gateway disconnect can kill the remote shell without running its EXIT trap.
	if [[ -f $state/mock ]]; then
		read -r pid lab <"$state/mock"
		[[ $pid =~ ^[0-9]+$ && $lab =~ ^/tmp/pimate-ios\.[A-Za-z0-9]{6}$ ]] || exit 1
		mock_running() { [[ $(ps -ww -p "$pid" -o command=) == *" scripts/android-demo.py $lab" ]]; }
		if mock_running; then
			kill -TERM "$pid"
			for _ in {1..50}; do mock_running || break; sleep 0.1; done
			if mock_running; then echo 'Mock Host did not stop; retry ios clean' >&2; exit 1; fi
		fi
		rm -rf "$lab"
	fi
	xcrun simctl delete "$id"; rm -rf "$state" "$build"; exit ;;
shot) xcrun simctl bootstatus "$id" -b; xcrun simctl io "$id" screenshot "$state/shot.png"; exit ;;
esac
cd "$HOME/work/$name"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
apps/ios/prepare.sh
xcrun simctl bootstatus "$id" -b
xcb=(xcodebuild -project apps/ios/PiMate.xcodeproj -scheme PiMate -destination "id=$id" -derivedDataPath "$build" -parallel-testing-enabled NO)
case $action in
build) exec "${xcb[@]}" build ;;
test) exec "${xcb[@]}" -collect-test-diagnostics never "${3:--only-testing:PiMateTests}" test ;;
esac
# Only the local mock Host produces links. Keep its output private, even on failure.
[[ ! -f $state/mock ]] || { echo 'Previous mock Host not cleaned up; run ios clean first' >&2; exit 1; }
lab=$(mktemp -d /tmp/pimate-ios.XXXXXX); fixture=''
cleanup() {
	if [[ -n $fixture ]]; then kill -TERM "$fixture" 2>/dev/null || :; wait "$fixture" || :; fi
	xcrun simctl pbcopy "$id" </dev/null || :
	rm -rf "$lab"
	if [[ $(cat "$state/mock" 2>/dev/null) == "$fixture $lab" ]]; then rm -f "$state/mock"; fi
}
trap cleanup EXIT
trap 'exit 130' INT HUP TERM PIPE
export PIMATE_DEMO_NAME='デモ PC' TEST_RUNNER_PIMATE_REQUIRE_DEMO=1
case $3 in
ProbeTests/testSheetOperations) export PIMATE_DEMO_REJECT_FIRST_TREE=1 ;;
ProbeTests/testJourney)
	if [[ ! -f $state/photos ]]; then
		python3 - "$lab" <<'PHOTOS'
import base64, runpy, sys
from pathlib import Path
picture = runpy.run_path('scripts/android-demo.py')['picture']
for n in range(4):
    (Path(sys.argv[1]) / f'swatch-{n}.png').write_bytes(base64.b64decode(picture(n, True)['data']))
PHOTOS
		xcrun simctl addmedia "$id" "$lab"/*.png; touch "$state/photos"
	fi ;;
AgentReviewJourney/testChatPages) export PIMATE_DEMO_CHAT_FAILURE=1 TEST_RUNNER_PIMATE_CHAT_FIXTURE=1 TEST_RUNNER_PIMATE_DEMO_CHAT_FAILURE=1 ;;
ProbeTests/testMachineScreens)
	ws=$(node -p 'require("./packages/pimate/package-lock.json").packages["node_modules/ws"].version')
	npm install --prefix "$state/ws" --ignore-scripts --no-audit --no-fund "ws@$ws"
	export NODE_PATH="$state/ws/node_modules" PIMATE_DEMO_SCREENS=list TEST_RUNNER_PIMATE_SCREEN_FIXTURE=list
	export PIMATE_DEMO_GITHUB_TABLES=1 PIMATE_DEMO_DRAWER_BOT=1 TEST_RUNNER_PIMATE_DEMO_GITHUB_TABLES=1 TEST_RUNNER_PIMATE_DEMO_DRAWER_BOT=1 ;;
esac
cargo build --locked -p pimate-host
scripts/android-demo.py "$lab" >"$lab/fixture" 2>&1 & fixture=$!
printf '%s %s\n' "$fixture" "$lab" >"$state/mock"
for _ in {1..90}; do
	grep -q '^pimate://pair?' "$lab/fixture" && break
	kill -0 "$fixture" 2>/dev/null || break
	sleep 1
done
port=$(awk '$1 == "adb" && $4 == "reverse" && $5 == $6 && $5 ~ /^tcp:[0-9]+$/ {print substr($5,5)}' "$lab/fixture")
[[ $port =~ ^[0-9]+$ ]] && (( port > 0 && port <= 65535 && port != 47800 )) || { echo 'Invalid mock Host port' >&2; exit 1; }
curl --noproxy '*' --silent --show-error --fail --max-time 3 "http://127.0.0.1:$port/health" >/dev/null
grep -m1 '^pimate://pair?' "$lab/fixture" | tr -d '\r\n' | xcrun simctl pbcopy "$id"
TEST_RUNNER_PIMATE_FIXTURE_PORT=$port "${xcb[@]}" -collect-test-diagnostics never "-only-testing:PiMateUITests/$3" test
