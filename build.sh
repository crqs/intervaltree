#!/bin/bash
# Build script for the Rust intervaltree with Python bindings

set -e

echo "Building intervaltree Rust extension..."

# Check if maturin is installed
if ! command -v maturin &> /dev/null; then
    echo "Error: maturin is not installed"
    echo "Please install it with: pip install maturin"
    exit 1
fi

# Check if cargo is installed
if ! command -v cargo &> /dev/null; then
    echo "Error: cargo is not installed"
    echo "Please install Rust from: https://rustup.rs/"
    exit 1
fi

# Build mode (default: debug)
MODE="${1:-debug}"

if [ "$MODE" = "release" ]; then
    echo "Building in release mode (optimized)..."
    maturin develop --release
else
    echo "Building in debug mode..."
    maturin develop
fi

echo ""
echo "Build complete! You can now run:"
echo "  python test_bindings.py"
