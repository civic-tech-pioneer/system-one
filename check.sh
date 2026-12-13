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
echo 'recorded-failures.json step 33: the 33rd model failure passes the 32 open-call limit because earlier failures were recorded and closed (F-JDG-5, F-JDG-6).'
watane-dev test --json --dir fake
watane-dev test --json --dir tests/fixtures/gateway
watane-dev test --json --dir tests/fixtures/consumer
python3 tests/live_consumer.py
python3 -m unittest discover -s tests -p test_preview_imports.py
python3 tests/preview_judge.py
(cd ui-src && npm ci && npm test && npm run typecheck && npm run build)
git diff --exit-code -- ui
