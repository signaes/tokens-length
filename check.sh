#!/bin/sh
set -eu

cd "$(dirname "$0")"

cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo llvm-cov --workspace --all-targets --fail-under-lines 100 --fail-under-functions 100
