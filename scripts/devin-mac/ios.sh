# shellcheck shell=bash
# Local dispatch. Pass only validated selectors and the checkout basename through ssh.
cmd_ios() {
	local action=${1:-} arg=${2:-} root name out
	(( $# <= 2 )) || die 'ios: too many arguments'
	case $action in
	build|clean) [[ -z $arg ]] || die "usage: ios $action" ;;
	test) [[ -z $arg || $arg =~ ^-only-testing:PiMateTests(/[A-Za-z0-9_]+){0,2}$ ]] || die 'expected -only-testing:PiMateTests[/Class[/test]]' ;;
	ui) case $arg in ProbeTests/testJourney|ProbeTests/testSheetOperations|ProbeTests/testMachineScreens|AgentReviewJourney/testChatPages) ;; *) die 'unknown UI test (expected Class/test)' ;; esac ;;
	shot) out=${arg:-/tmp/pimate-ios-$(date +%s).png}; arg='' ;;
	*) die 'usage: ios build|test [-only-testing:...]|ui Class/test|shot [local.png]|clean' ;;
	esac
	root=$(git rev-parse --show-toplevel); name=$(basename "$root")
	[[ $name =~ ^[[:alnum:]_][[:alnum:]_.-]*$ && $name != *..* ]] || die 'invalid worktree name'
	case $action in
	shot|clean) cmd_up ;;
	*) cmd_sync "$root" ;;
	esac
	vm "bash -s -- $name $action $arg" <"$HERE/ios-vm.sh"
	if [[ $action == shot ]]; then
		scp -q "${SCP_OPTS[@]}" "devin@127.0.0.1:.devin-mac/ios/$name/shot.png" "$out"
		printf '%s\n' "$out"
	fi
}
