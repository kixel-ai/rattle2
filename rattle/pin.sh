# shellcheck shell=bash disable=SC2034
# The two Rattles that everything here is tested with, and where their checkouts and builds live. RATTLE_PIN picks one.
case ${RATTLE_PIN:=fork} in
fork)
	# Anthropic's commit below with performance fixes and no change to the language, the logic or AnTT:
	# https://github.com/kixel-ai/rattle/compare/main...perf
	RATTLE_REPOSITORY=kixel-ai/rattle
	RATTLE_COMMIT=41630c33c2b28adf099001b6e3e30a7d26869d70
	# The compiler that `just bootstrap` built from that commit, from nothing and with Anthropic's.
	RATTLE_SHA256=8965634b9fa08b247dc17de4dfe0498d8c7946c08bb0e860e5407d2288d98438
	# That compiler with its logic and standard library, checked and proven, which `just stdlib` built from the commit.
	STDLIB_REPOSITORY=kixel-ai/rattle
	STDLIB_RELEASE=perf-41630c33
	STDLIB_SHA256=09a9c0fa63ce599effb5778bce851011d509772dac86635d2c78aa0b53ba566f
	;;
upstream)
	RATTLE_REPOSITORY=anthropics/rattle
	RATTLE_COMMIT=3237c1496bb7566637d2bacf51c67d8c984d4e56
	# Others got the same file: https://github.com/anthropics/rattle/issues/13
	RATTLE_SHA256=f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0
	# This release needs a login.
	STDLIB_REPOSITORY=kixel-ai/rattle2
	STDLIB_RELEASE=stdlib-3237c149
	STDLIB_SHA256=ed0eff63bc4401008137d0b09a4d79fef21ee8188d606429ac89f46112bdb6aa
	;;
*)
	echo "error: RATTLE_PIN is $RATTLE_PIN, and has to be fork or upstream" >&2
	exit 1
	;;
esac
RATTLE_CACHE=${XDG_CACHE_HOME:-$HOME/.cache}/rattle2/$RATTLE_COMMIT
STDLIB=$RATTLE_CACHE/stdlib-$STDLIB_SHA256
