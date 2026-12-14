#!/usr/bin/env bash
# Copyright Kani Contributors
# SPDX-License-Identifier: Apache-2.0 OR MIT

set -euo pipefail
cd "$(dirname "$0")"
work=$(mktemp -d)
echo "Logs and sources in $work"
cp reserve.rs transition.rs full.rs "$work/"
rustc --edition 2024 --test "$work/reserve.rs" -o "$work/native"
"$work/native"
../kani --output-format terse --harness initial_inventory --harness one_request "$work/transition.rs" | tee "$work/step.log"
grep -qF '5 of 5 cover properties satisfied' "$work/step.log"
../kani --output-format terse "$work/full.rs" | tee "$work/full.log"
test "$(grep -cF '2 of 2 cover properties satisfied' "$work/full.log")" -eq 4

for mutation in duplicate soldout stock; do
    dir="$work/$mutation"
    mkdir "$dir"
    cp transition.rs "$dir/"
    expected='assertion failed: agrees(&stock, &orders, owners)'
    case "$mutation" in
        duplicate)
            edit='s/if orders.contains(\&id) {/if false {/'
            expected='assertion failed: actual == Outcome::Duplicate'
            ;;
        soldout) edit='s/return Outcome::SoldOut;/orders.insert(id); return Outcome::SoldOut;/' ;;
        stock) edit='s/\*units -= 1;/\*units -= 0;/' ;;
    esac
    sed "$edit" reserve.rs > "$dir/reserve.rs"
    rustc --edition 2024 --test "$dir/reserve.rs" -o "$dir/native"
    if "$dir/native" > "$dir/native.log" 2>&1; then
        echo "Native test missed $mutation" >&2
        exit 1
    fi
    grep -F 'assertion `left == right` failed' "$dir/native.log"
    if ../kani --harness one_request --output-format terse "$dir/transition.rs" > "$dir/kani.log" 2>&1; then
        echo "Kani missed $mutation" >&2
        exit 1
    fi
    grep -F "Failed Checks: $expected" "$dir/kani.log"
done
