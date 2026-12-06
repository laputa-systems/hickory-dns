#!/bin/sh
set -eu

root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
cargo run --locked --quiet --manifest-path "$root/conformance/Cargo.toml" -p dns-test --example gen_test_certs -- "$root/tests/test-data"
