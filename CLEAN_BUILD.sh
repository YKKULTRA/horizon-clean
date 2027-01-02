#!/usr/bin/env bash
# Build only in this checkout; no package installation or user-data migration.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"
state="${HORIZON_BUILD_STATE:-$(dirname "$PWD")/build-state}"
mkdir -p "$state/tmp"
export TMPDIR="$state/tmp" CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-8}"
export HORIZON_LAUNCHER_NO_SELF_UPDATE=1 HORIZON_NO_AUDIO=1
# Horizon's public OAuth app ID, encoded once as build configuration (not encryption or a secret).
# This does not change whose app registration sign-in uses or its usage restrictions (FORK.md).
# An explicitly configured app ID still wins; authentication goes directly to Microsoft.
if [[ -z "${HORIZON_MSA_CLIENT_ID:-}" ]]; then
    HORIZON_MSA_CLIENT_ID="$(printf '%s' 'MzMxZTA4ZjgtMTcyZC00M2I5LTgzNWEtMzEwOGMyZmNkYmYz' | base64 --decode)"
fi
export HORIZON_MSA_CLIENT_ID
# The launcher says what it is: the upstream launcher it is based on, "clean", and this commit
# (0.2.33-clean+abc1234). The commit also tells Update whether the launcher needs rebuilding.
commit="$(git rev-parse HEAD)"
upstream_launcher="$(sed -n 's/^upstream_launcher=//p' CLEAN_VERSION)"
label="${upstream_launcher:-0.0.0}-clean+${commit:0:7}"
export HORIZON_LAUNCHER_VERSION="$label" HORIZON_LAUNCHER_TAG="launcher@$label" HORIZON_CLEAN_COMMIT="$commit"
export CARGO_PROFILE_DEV_DEBUG=0
exec > >(tee "$state/build.log") 2>&1
# The tests get a short temporary folder of their own: some bind a Unix socket in theirs, and a
# socket's path may be 107 bytes, which the folder above passes in a long checkout path.
test_tmp="$(mktemp -d /tmp/hc-test-XXXXXX)"
trap 'rc=$?; rm -rf "$test_tmp"; printf "%s\n" "$rc" > "$state/exit-code"' EXIT
# Optional: a command that prints something while the build should wait (e.g. a game is running).
if [[ -n "${HORIZON_BUILD_WAIT_CMD:-}" ]]; then
    while [[ -n "$(bash -c "$HORIZON_BUILD_WAIT_CMD")" ]]; do
        printf 'Waiting before compiling (HORIZON_BUILD_WAIT_CMD).\n'
        sleep 30
    done
fi
printf '\n=== hardware probes and benchmark report ===\n'
TMPDIR="$test_tmp" cargo test --locked -p horizon-system -p horizon-bench
printf '\n=== launcher build and tests (the privacy tripwire is launcher/tests/clean_privacy.rs) ===\n'
(cd launcher && TMPDIR="$test_tmp" cargo test --locked --release --lib --bins --tests)
printf '\n=== lints ===\n'
cargo clippy --locked -p horizon-system -p horizon-bench --all-targets -- -D warnings
(cd launcher && cargo clippy --locked --release --lib --bins --tests -- -D warnings)
printf '\n=== game build ===\n'
# As upstream's releases: the game is horizon-official (the platform's game with this fork's in-game
# parts plugged in), which the launcher and players know as horizon-client.
cargo build --locked --profile fast -p horizon-official --bin horizon-official -p horizon-ctl --bin horizon-ctl -p horizon-prepare --bin horizon-prepare -p horizon-server --bin horizon-server
cp -f target/fast/horizon-official target/fast/horizon-client
# The standard library WebAssembly mods link, beside the game as in upstream's releases. It is built
# with the exact Rust in tools/ci/rust-version and its rust-src (rustup adds them when it is there);
# without it only those mods don't load.
if ! cargo run --locked --profile fast -p cargo-horizon-mod -- wasm-std "$PWD/target/fast/horizon-wasm-std.wasm"; then
    rm -f target/fast/horizon-wasm-std.wasm
    printf 'The wasm runtime was not built: WebAssembly mods will not load in this build.\n' >&2
fi
printf '\n=== no Horizon server in the programs ===\n'
# FORK-AGENTS.md: the finished programs name no host of Horizon's website, however the source
# spelled or assembled it (launcher/tests/clean_privacy.rs checks the source).
site="playhorizon"
site="$site.dev"
for bin in launcher/target/release/horizon-launcher target/fast/horizon-client target/fast/horizon-ctl target/fast/horizon-prepare target/fast/horizon-server; do
  if grep -a -q -F "$site" "$bin"; then
    echo "$bin names $site: not installing it (FORK-AGENTS.md)" >&2
    exit 1
  fi
done
echo "none named"
printf '\n=== executable smoke checks ===\n'
launcher/target/release/horizon-launcher --version
target/fast/horizon-client --help > "$state/client-help.txt"
target/fast/horizon-ctl --help > "$state/ctl-help.txt"
target/fast/horizon-prepare --version
target/fast/horizon-server --version
printf '\nBUILD AND TESTS PASSED\n'
