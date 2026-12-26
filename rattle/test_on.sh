#!/usr/bin/env bash
# Exercise on.sh with a local SSH stand-in and no remote build.
set -euo pipefail
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp"/{bin,remote,src/rattle}
cp "$(dirname "$0")/on.sh" "$tmp/src/rattle/"
cd "$tmp/src"
git init -q
echo /.tmp/ >.gitignore
echo same >keep
echo before >change
echo old >remove
git add -A

export PATH="$tmp/bin:$PATH" REMOTE="$tmp/remote"
cat >"$tmp/bin/ssh" <<'SH'
#!/usr/bin/env bash
set -eu
cd "$REMOTE"
[[ $1 == -S && $2 == none && $3 == test ]]
shift 3
exec bash -c "$*"
SH
cat >"$tmp/bin/nix" <<'SH'
#!/usr/bin/env bash
# The command runs in the synced checkout.
pwd >"$REMOTE/path"
SH
chmod +x "$tmp"/bin/*
rattle/on.sh test true
copy=$(cat "$REMOTE/path")
mkdir "$copy/.tmp"
touch "$copy/.tmp/cache"
# Equal sizes and mtimes must not conceal a change. Different mtimes alone must not force a rebuild.
echo edited >change
touch -t 200001010000 change "$copy/change" "$copy/keep" "$tmp/old"
rm remove
echo new >'untracked file'
rattle/on.sh test true
[[ $(cat "$copy/change") == edited && "$copy/change" -nt "$tmp/old" ]]
[[ $(cat "$copy/keep") == same && ! "$copy/keep" -nt "$tmp/old" && ! "$copy/keep" -ot "$tmp/old" ]]
[[ ! -e "$copy/remove" && -f "$copy/.tmp/cache" && -x "$copy/rattle/on.sh" ]]
[[ $(cat "$copy/untracked file") == new ]]
