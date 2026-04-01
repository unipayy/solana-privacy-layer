#!/bin/bash
set -e

echo "Running test suite..."

# Rust tests
echo "Running Rust tests..."
cargo test --all-features

# Rust benchmarks
echo "Running benchmarks..."
cargo bench --no-run

# TypeScript tests
if [ -d "client" ]; then
    echo "Running TypeScript tests..."
    cd client
    npm test
    cd ..
fi

echo "All tests passed!"
