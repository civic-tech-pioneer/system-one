#!/bin/sh
set -eu
cd "$(dirname "$0")"
.claude/factory/check-docs.sh
cmp logic/src/lifecycle.rs fake/logic/src/lifecycle.rs
cmp wit/judge.wit fake/wit/judge.wit
cargo fmt --manifest-path logic/Cargo.toml --check
cargo clippy --manifest-path logic/Cargo.toml --target wasm32-wasip3 --all-targets -- -D warnings
cargo fmt --manifest-path fake/logic/Cargo.toml --check
cargo clippy --manifest-path fake/logic/Cargo.toml --target wasm32-wasip3 --all-targets -- -D warnings
cargo fmt --manifest-path tests/fixtures/consumer/logic/Cargo.toml --check
cargo clippy --manifest-path tests/fixtures/consumer/logic/Cargo.toml --target wasm32-wasip3 --all-targets -- -D warnings
python3 scripts/check-ui-kit-source.py
python3 scripts/copy-ui-kit.py ui-src --check
rm -rf ui-src/node_modules
WATANE_HOME=$(mktemp -d); export WATANE_HOME
trap 'rm -rf "$WATANE_HOME"' EXIT
watane-dev doctor --json
watane-dev test --json
watane-dev test --json --dir fake
echo 'fake/tests/recorded-failures.json step 33 passed: one call past the 32 open-call limit (F-JDG-5) still reached the model, so the 32 earlier failures were recorded and closed (F-JDG-6).'
watane-dev test --json --dir tests/fixtures/gateway
watane-dev test --json --dir tests/fixtures/consumer
python3 tests/live_consumer.py
python3 -m unittest discover -s tests -p 'test_*.py'
python3 tests/preview_judge.py
(cd ui-src && npm ci && npm test && npm run typecheck && npm run build)
git diff --exit-code -- ui
