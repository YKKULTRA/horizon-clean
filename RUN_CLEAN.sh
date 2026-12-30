#!/usr/bin/env bash
set -euo pipefail
base="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"
# This portable build has its own accounts, settings and saves. Never import Prism credentials.
export HORIZON_HOME="$base/userdata/game"
export HORIZON_LAUNCHER_HOME="$base/userdata/launcher"
export HORIZON_LAUNCHER_DESKTOP="$base/userdata/desktop"
export HORIZON_LAUNCHER_NO_SELF_UPDATE=1
mkdir -p "$HORIZON_HOME" "$HORIZON_LAUNCHER_HOME/versions"
# The packaged game is installed as the version named after its commit, clean-<7 hex> (Update's own
# builds are clean-<12 hex>): a folder of its own, hard links to game-build where the disk allows, as
# the game refuses to run from a linked folder.
commit="$(sed -n 's/.*"commit": *"\([0-9a-f]\{7\}\).*/\1/p' "$base/game-build/horizon-clean.json" 2>/dev/null || true)"
name="clean-${commit:-local}"
versions="$HORIZON_LAUNCHER_HOME/versions"
# Links packages up to cf51e18 left here go.
for link in "$versions"/clean-*; do
    if [[ -L "$link" ]]; then rm -f "$link"; fi
done
if [[ ! -e "$versions/$name/.installed" ]]; then
    rm -rf "$versions/$name" "$versions/.$name.partial"
    cp -al "$base/game-build" "$versions/.$name.partial" 2>/dev/null \
        || { rm -rf "$versions/.$name.partial"; cp -a "$base/game-build" "$versions/.$name.partial"; }
    mv "$versions/.$name.partial" "$versions/$name"
fi
if [[ ! -e "$HORIZON_LAUNCHER_HOME/settings.json" ]]; then
    printf '{"selected":"%s","desktop_entry":false}\n' "$name" > "$HORIZON_LAUNCHER_HOME/settings.json"
fi
# Follow this PC's graphics isolation when available; do not alter system configuration.
if command -v nvidia-run >/dev/null 2>&1; then
    exec nvidia-run "$base/horizon-launcher" "$@"
fi
exec "$base/horizon-launcher" "$@"
