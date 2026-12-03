# shellcheck shell=bash
# Under the pool lock, compare actual endpoints (not just the state directory).
# Remember custom state directories as well so explicit reservations participate.
slot_ports() {
	if [[ $1 == "$base-2" ]]; then ssh_port=2223; vnc_port=16081; else ssh_port=2222; vnc_port=16080; fi
}
live_tunnel() {
	local pid
	pid=$(cat "$1/tunnel.pid" 2>/dev/null || :)
	[[ $pid =~ ^[0-9]+$ ]] && grep -qa 'devin forward' "/proc/$pid/cmdline" 2>/dev/null
}
reserved() {
	live_tunnel "$1" && return 0
	[[ -f $1/owner ]] || return 1
	(( $(date +%s) - $(stat -c %Y "$1/owner") < 7200 )) || ! flock -n "$1/command.lock" true
}
conflicts() {
	local other r ssh_port vnc_port other_id old
	for r in "$base" "$base-2" "$pool"/*; do
		[[ -d $r ]] || continue
		other=$(realpath "$r"); [[ $other != "$dir" ]] || continue
		reserved "$other" || continue
		if live_tunnel "$other" && [[ $(cat "$other/tunnel.session" 2>/dev/null) == "$id" ]]; then return 0; fi
		slot_ports "$other"; other_id=''; old=''
		if [[ -f $other/resources ]]; then read -r other_id ssh_port vnc_port old <"$other/resources"; fi
		[[ $SSH_PORT != "$ssh_port" && $SSH_PORT != "$vnc_port" && $VNC_PORT != "$ssh_port" && $VNC_PORT != "$vnc_port" ]] || return 0
		if [[ -z $other_id || $other_id == - ]]; then other_id=$(STATE_DIR=$other DEVIN_MAC_SESSION='' session 2>/dev/null || :); fi
		[[ $id == - || ( $id != "$other_id" && $id != "$old" ) ]] || return 0
	done
	return 1
}
select_vm() {
	local base=$HOME/.cache/pimate-devin-mac pool=$HOME/.cache/pimate-devin-mac.slots root dir owner pass auto=1
	local ssh_port vnc_port port id old prior_ssh prior_vnc
	if [[ $cmd == sync ]]; then root=$(git -C "${1:-.}" rev-parse --show-toplevel) || die 'sync: expected a git checkout'
	else root=$(git rev-parse --show-toplevel 2>/dev/null || pwd -P); fi
	local slots=("$base" "$base-2")
	if [[ -n ${DEVIN_MAC_STATE_DIR:-}${DEVIN_MAC_SSH_PORT:-}${DEVIN_MAC_VNC_PORT:-}${DEVIN_MAC_SESSION:-} ]]; then
		slots=("$STATE_DIR"); auto=0
	fi
	mkdir -p "${slots[@]}" "$pool"
	exec 9>"$base.pool.lock"; flock -w 5 9 || die 'allocation lock busy'
	for pass in owned free; do
		for dir in "${slots[@]}"; do
			dir=$(realpath "$dir"); STATE_DIR=$dir
			owner=$(cat "$dir/owner" 2>/dev/null || :)
			if [[ $pass == owned ]]; then [[ $owner == "$root" ]] || continue
			else
				[[ $owner != "$root" ]] || continue
				if [[ -z $owner ]] && live_tunnel "$dir"; then
					(( !auto )) && [[ $cmd == down && $(cat "$dir/tunnel.session") == "$(session)" ]] || continue
				elif [[ -n $owner ]] && (( $(date +%s) - $(stat -c %Y "$dir/owner") < 7200 )); then continue; fi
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
			slot_ports "$dir"; SSH_PORT=${DEVIN_MAC_SSH_PORT:-$ssh_port}; VNC_PORT=${DEVIN_MAC_VNC_PORT:-$vnc_port}
			for port in "$SSH_PORT" "$VNC_PORT"; do [[ $port =~ ^[1-9][0-9]{0,4}$ ]] && (( port <= 65535 )) || die 'invalid port'; done
			[[ $SSH_PORT != "$VNC_PORT" ]] || die 'ssh and VNC require different ports'
			case $cmd in
			use) [[ $# == 1 && -n $1 ]] || die 'expected use <session>'; id=$(DEVIN_MAC_SESSION=$1 session) ;;
			create) id=- ;;
			down) id=- ;; # cleanup uses only the recorded tunnel and wait origin
			*) id=$(session) ;;
			esac
			old=''
			if [[ -f $dir/resources && $owner == "$root" ]]; then
				read -r old prior_ssh prior_vnc _ <"$dir/resources"
				[[ $prior_ssh == "$SSH_PORT" && $prior_vnc == "$VNC_PORT" ]] || die 'release the current ports with down before changing them'
				[[ $old == - || $old == "$id" || $cmd == use || $cmd == create || $cmd == down ]] || die 'release the current session with down before changing it'
			fi
			if [[ $cmd != down ]] && conflicts; then [[ $pass != owned ]] || die 'session or port already reserved'; continue; fi
			if [[ -n $owner && $owner != "$root" ]] && live_tunnel "$dir"; then
				slot_ports "$dir"
				if [[ -f $dir/resources ]]; then read -r _ ssh_port _ <"$dir/resources"; fi
				timeout -k 1 2 ssh -S "$dir/cm-%C" -p "$ssh_port" -O exit devin@127.0.0.1 >/dev/null 2>&1 || :
				kill -- "-$(cat "$dir/tunnel.pid")" 2>/dev/null || :
				for _ in {1..20}; do live_tunnel "$dir" || break; sleep 0.1; done
				live_tunnel "$dir" && die 'old forward still running; cannot take over its lease'
				rm -f "$dir/tunnel.pid" "$dir/tunnel.session"
			fi
			if [[ $dir != "$base" && $dir != "$base-2" ]]; then ln -sfn "$dir" "$pool/$(printf %s "$dir" | sha256sum | cut -d' ' -f1)"; fi
			printf '%s %s %s %s\n' "$id" "$SSH_PORT" "$VNC_PORT" "$old" >"$dir/resources"
			printf '%s\n' "$root" >"$dir/owner"
			exec 9>&-
			trap '[[ ! -f $STATE_DIR/owner ]] || touch "$STATE_DIR/owner"' EXIT
			return
		done
	done
	die 'no available VM (session or port busy, unconfigured, or no lease to release)'
}
