#!/usr/bin/env bash
# changed.sh files | crates | packages [PACKAGE]...
#
# Prints what differs from where this branch left origin/main, committed or not: the files, deleted ones too, the crates of Rattle
# that have one, or Cargo's arguments for the packages that do. With PACKAGEs, those are the arguments for them. It leaves out what
# only uses something that changed.
set -euo pipefail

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
			basename "$folder"
		elif [[ $file = *.rt || $file = *.antt ]]; then
			echo "$file is in no crate that has a snek.toml, so this leaves it out" >&2
		fi
	done <<<"$all" | sort -u
}

packages() {
	local all changed file folder members name
	if [ $# != 0 ]; then
		printf -- '-p %s\n' "$@"
		return
	fi
	all=$(files)
	if grep -qE '^(Cargo\.(toml|lock)|rust-toolchain\.toml|\.?clippy\.toml|\.cargo/.*)$' <<<"$all"; then
		echo --workspace
		return
	fi
	members=$(cargo metadata --no-deps --format-version 1 |
		jq -r '.workspace_root as $root | .packages[] | [(.manifest_path | ltrimstr($root + "/") | rtrimstr("/Cargo.toml")), .name] | @tsv')
	local -A in_folder=() is_package=()
	while IFS=$'\t' read -r folder name; do in_folder[$folder]=$name is_package[$name]=1; done <<<"$members"
	changed=$(
		while read -r file; do
			folder=$(above "$file" Cargo.toml)
			if [ -n "$folder" ] && [ -n "${in_folder[$folder]:-}" ]; then
				echo "-p ${in_folder[$folder]}"
			elif [ -n "$folder" ]; then
				echo "$folder is no package of this workspace, so this leaves it out" >&2
			elif [[ $file = *.rs ]]; then
				# Such as generated/build.rs, which many packages share.
				echo --workspace
			fi
		done <<<"$all"
		# A package is generated from the MIR of the crate with its name.
		for name in $(crates 2>/dev/null); do
			[ -z "${is_package[$name]:-}" ] || echo "-p $name"
		done
	)
	if grep -qx -- --workspace <<<"$changed"; then
		echo --workspace
	else
		sort -u <<<"$changed"
	fi
}

case ${1:-} in
files | crates | packages) "$@" ;;
*)
	echo "usage: changed.sh files | crates | packages [PACKAGE]..." >&2
	exit 2
	;;
esac
