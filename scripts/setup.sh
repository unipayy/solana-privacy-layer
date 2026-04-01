#!/bin/bash
set -e

echo "Setting up Solana Privacy Layer development environment..."

# Check Rust installation
if ! command -v cargo &> /dev/null; then
    echo "Rust not found. Installing..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
fi

echo "Rust version: $(rustc --version)"

# Install Rust components
echo "Installing Rust components..."
rustup component add rustfmt clippy

# Build Rust project
echo "Building Rust project..."
cargo build

# Setup TypeScript client
if [ -d "client" ]; then
    echo "Setting up TypeScript client..."
    cd client
    
    if ! command -v npm &> /dev/null; then
        echo "npm not found. Please install Node.js first."
        exit 1
    fi
    
    npm install
    npm run build
    cd ..
fi

echo "Setup complete!"
echo ""
echo "Next steps:"
echo "  cargo test          # Run tests"
echo "  cargo run --bin privacy-router  # Run CLI"
echo "  cargo bench         # Run benchmarks"
