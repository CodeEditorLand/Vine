#!/usr/bin/env bash
# Vine gate chain: every Vine gate target, the library tests and the build.
#
# Runs from the Land workspace root (three levels above this script) so the
# cargo workspace resolves; set LAND_WORKSPACE to override. Prints one receipt
# line per gate and exits non-zero on the first failing gate.
set -euo pipefail

Here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
Workspace="${LAND_WORKSPACE:-$(cd "$Here/../../.." && pwd)}"

cd "$Workspace"

echo "[Gate] Workspace: $Workspace"

cargo test -p Vine --offline --no-fail-fast --features Water_Generated \
	--test Assembly \
	--test Boundary \
	--test Gate \
	--test Integration \
	--test Route \
	--test RpcSync \
	--test Security \
	--test WaterService

echo "[Gate] Gate targets (--features Water_Generated): EXIT=0"

cargo test -p Vine --offline --no-default-features --features multiplexer --lib

echo "[Gate] Multiplexer library tests: EXIT=0"

cargo test -p Vine --offline --lib

echo "[Gate] Library tests: EXIT=0"

cargo check -p Vine --offline

echo "[Gate] Default-feature build: EXIT=0"

cargo check -p Vine --offline --all-features

echo "[Gate] All-features build: EXIT=0"
echo "[Gate] All Vine gates passed."
