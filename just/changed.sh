#!/usr/bin/env bash
# changed.sh files | crates | packages [PACKAGE]...
#
# Prints what differs from where this branch left origin/main, committed or not: the files, deleted ones too, the folders of
# Rattle's crates that have one, or Cargo's arguments for the packages that do. With PACKAGEs, those are the arguments for them. It leaves out what
# only uses something that changed.
set -euo pipefail
# So that `$(files)` fails without an origin/main, as in the copy that rattle/on.sh makes, and doesn't say that nothing changed.
shopt -s inherit_errexit

cd "$(dirname "$0")/.."

files() {
	local base
	base=$(git merge-base origin/main HEAD)
	{
		git -c core.quotePath=false diff --name-only --no-renames "$base"
		git -c core.quotePath=false ls-files --others --exclude-standard
	} | sort -u
}

# The nearest folder above a file that has this other file, if any but the root does.
above() {
	local folder
	folder=$(dirname "$1")
	while [ "$folder" != . ]; do
		if [ -f "$folder/$2" ]; then
			echo "$folder"
			return
		fi
		folder=$(dirname "$folder")
	done
}

crates() {
	local all file folder
	all=$(files)
	while read -r file; do
		[[ $file = rattle/* ]] || continue
		folder=$(above "$file" snek.toml)
		if [ -n "$folder" ]; then
			echo "$folder"
		elif [[ $file = *.rt || $file = *.antt ]]; then
			echo "$file is in no crate that has a snek.toml, so this leaves it out" >&2
		fi
	done <<<"$all" | sort -u
}

packages() {
	local all changed crate file folder members name version
	# With versions, as Cargo.lock may have another package of that name.
	members=$(cargo metadata --no-deps --format-version 1 |
		jq -r '.workspace_root as $root | .packages[] | [(.manifest_path | ltrimstr($root + "/") | rtrimstr("/Cargo.toml")), .name, .version] | @tsv')
	local -A in_folder=() named=()
	while IFS=$'\t' read -r folder name version; do
		in_folder[$folder]="-p $name@$version"
		named[$name]="-p $name@$version"
	done <<<"$members"
	if [ $# != 0 ]; then
		for name in "$@"; do
			[ -n "${named[$name]:-}" ] || { echo "this workspace has no package $name" >&2 && return 1; }
			echo "${named[$name]}"
		done
		return
	fi
	all=$(files)
	if grep -qE '^(Cargo\.(toml|lock)|rust-toolchain\.toml|\.?clippy\.toml|\.cargo/.*)$' <<<"$all"; then
		echo --workspace
		return
	fi
	changed=$(
		while read -r file; do
			folder=$(above "$file" Cargo.toml)
			if [ -n "$folder" ] && [ -n "${in_folder[$folder]:-}" ]; then
				echo "${in_folder[$folder]}"
			elif [ -n "$folder" ]; then
				echo "$folder is no package of this workspace, so this leaves it out" >&2
			elif [[ $file = *.rs ]]; then
				# Such as generated/build.rs, which many packages share.
				echo --workspace
			fi
		done <<<"$all"
		# A package is generated from the MIR of the crate whose `[rs]` names it, or that has its name.
		for crate in $(crates 2>/dev/null); do
			name=$(sed -n '/^\[rs\]/,/^\[/s/^package = "\(.*\)"$/\1/p' "$crate/snek.toml")
			name=${name:-$(basename "$crate")}
			echo "${named[$name]:-}"
		done
	)
	if grep -qx -- --workspace <<<"$changed"; then
		echo --workspace
	else
		sort -u <<<"$changed" | sed '/^$/d'
	fi
}

case ${1:-} in
files | crates | packages) "$@" ;;
*)
	echo "usage: changed.sh files | crates | packages [PACKAGE]..." >&2
	exit 2
	;;
esac
