# Installation Guide for Rust IntervalTree Python Bindings

## Quick Start

### 1. Prerequisites

Make sure you have the following installed:

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install Python 3.8+
# (Use your system's package manager or download from python.org)

# Install maturin
pip install maturin
```

### 2. Build and Install

**Option A: Development Mode (for testing/development)**

```bash
# Build and install in development mode
maturin develop

# For optimized build
maturin develop --release
```

**Option B: Production Build**

```bash
# Build a wheel
maturin build --release

# Install the wheel
pip install target/wheels/intervaltree-*.whl
```

**Option C: Use the build script**

```bash
# Debug build
./build.sh

# Release build
./build.sh release
```

### 3. Verify Installation

```bash
python -c "import intervaltree; print('Success!')"
```

### 4. Run Tests

```bash
python test_bindings.py
```

## Troubleshooting

### Error: "maturin: command not found"

```bash
pip install --upgrade maturin
```

### Error: "cargo: not found"

Install Rust from https://rustup.rs/

### Error: "Python.h not found"

Install Python development headers:

```bash
# Ubuntu/Debian
sudo apt-get install python3-dev

# Fedora/RHEL
sudo dnf install python3-devel

# macOS
# Usually included with Python installation
```

### Error during compilation

1. Make sure you have the latest Rust toolchain:
   ```bash
   rustup update
   ```

2. Clean and rebuild:
   ```bash
   cargo clean
   maturin develop --release
   ```

## Using in Your Project

After installation, you can use the module just like the Python intervaltree:

```python
import intervaltree

# Create intervals
tree = intervaltree.IntervalTree()
tree.addi(0, 10)
tree.addi(5, 15, "data")

# Query
results = tree.at(7)
print(f"Found {len(results)} intervals containing point 7")
```

## Performance Tips

1. **Use release builds**: Always use `--release` flag for production
2. **Batch operations**: Use `update()` to add multiple intervals at once
3. **Avoid frequent tree copies**: The `copy()` operation is O(n log n)

## Uninstalling

```bash
pip uninstall intervaltree
```

## Building for Distribution

To create wheels for multiple Python versions:

```bash
# Install maturin with zig (for cross-compilation)
pip install maturin[zig]

# Build for multiple Python versions
maturin build --release --compatibility manylinux2014

# Wheels will be in target/wheels/
```

## Next Steps

- Read the [API documentation](README_BINDINGS.md)
- Check out [API comparison examples](api_comparison.py)
- Run the test suite: `python test_bindings.py`
