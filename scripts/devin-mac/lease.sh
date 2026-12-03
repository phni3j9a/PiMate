# shellcheck shell=bash
# Sourced on Linux. Allocate under one short pool lock, then hold fd 8 only for this
# command. Between commands the worktree owns the slot for two hours after last use.
select_vm() {
	local base=$HOME/.cache/pimate-devin-mac root dir owner pass auto=1
	root=$(git rev-parse --show-toplevel 2>/dev/null || pwd -P)
	local slots=("$base" "$base-2")
	if [[ -n ${DEVIN_MAC_STATE_DIR:-}${DEVIN_MAC_SSH_PORT:-}${DEVIN_MAC_VNC_PORT:-}${DEVIN_MAC_SESSION:-} ]]; then
		slots=("$STATE_DIR"); auto=0
	fi
	mkdir -p "${slots[@]}" "$HOME/.cache"
	exec 9>"$base.pool.lock"; flock -w 5 9 || die 'allocation lock busy'
	for pass in owned free; do
		for dir in "${slots[@]}"; do
			owner=$(cat "$dir/owner" 2>/dev/null || :)
			if [[ $pass == owned ]]; then [[ $owner == "$root" ]] || continue
			else
				[[ $owner != "$root" ]] || continue
				# A tunnel created by the old script has no owner record.
				local legacy
				legacy=$(cat "$dir/tunnel.pid" 2>/dev/null || :)
				if [[ -z $owner && $legacy =~ ^[0-9]+$ ]] && grep -qa 'devin forward' "/proc/$legacy/cmdline" 2>/dev/null; then continue; fi
				if [[ -n $owner ]] && (( $(date +%s) - $(stat -c %Y "$dir/owner") < 7200 )); then continue; fi
				if (( auto )); then
					[[ $cmd != down ]] || continue
					[[ -s $dir/session || $cmd == create || $cmd == use ]] || continue
				fi
			fi
			exec 8>"$dir/command.lock"
			if ! flock -n 8; then
				[[ $pass != owned ]] || die 'another command is running for this worktree'
				continue
			fi
			STATE_DIR=$dir
			if (( auto )) && [[ $dir == "$base-2" ]]; then SSH_PORT=2223; VNC_PORT=16081; fi
			printf '%s\n' "$root" >"$dir/owner"
			exec 9>&-
			trap '[[ ! -f $STATE_DIR/owner ]] || touch "$STATE_DIR/owner"' EXIT
			return
		done
	done
	die 'no available VM (busy, unconfigured, or no lease to release)'
}
