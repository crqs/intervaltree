# Rust IntervalTree with Python Bindings

A high-performance interval tree implementation in Rust with Python bindings, providing the same API as the Python `intervaltree` package.

## Building

### Prerequisites
- Rust toolchain (install from https://rustup.rs/)
- Python 3.8+
- maturin (install with `pip install maturin`)

### Development Build
To build and install the package in development mode:

```bash
maturin develop
```

### Release Build
For optimized release builds:

```bash
maturin develop --release
```

### Production Build
To build wheels for distribution:

```bash
maturin build --release
```

## Usage

The Python API matches the original `intervaltree` package:

```python
import intervaltree

# Create intervals
iv1 = intervaltree.Interval(0, 10)
iv2 = intervaltree.Interval(5, 15, "data")

# Create an interval tree
tree = intervaltree.IntervalTree()

# Add intervals
tree.addi(0, 10)
tree.addi(5, 15)
tree.add(intervaltree.Interval(20, 30, "my data"))

# Query by point
intervals_at_7 = tree.at(7)  # Returns all intervals containing point 7

# Query by range
intervals_overlapping = tree.overlap(8, 25)  # All intervals overlapping [8, 25)

# Check if point or range overlaps any interval
if tree.overlaps_point(7):
    print("Point 7 is contained in some interval")

if tree.overlaps_range(8, 25):
    print("Range [8, 25) overlaps with some interval")

# Get tree span
print(f"Tree covers range [{tree.begin()}, {tree.end()})")
print(f"Total span: {tree.span()}")

# Remove intervals
tree.remove(iv1)  # Raises error if not found
tree.discard(iv2)  # Silent if not found

# Clear the tree
tree.clear()
```

## API Reference

### Interval

#### Constructor
- `Interval(begin, end, data=None)` - Create a new interval [begin, end) with optional data

#### Methods
- `contains_point(p)` - Check if point p is in the interval
- `overlaps(begin, end=None)` - Check if overlaps another interval or point
- `overlap_size(begin, end=None)` - Return the size of overlap
- `range_matches(other)` - Check if begin and end match another interval
- `contains_interval(other)` - Check if this interval contains another
- `distance_to(other)` - Distance to another interval or point
- `is_null()` - Check if interval is null (begin >= end)
- `length()` - Return the length of the interval
- `copy()` - Create a shallow copy

#### Properties
- `begin` - Start of interval (inclusive)
- `end` - End of interval (exclusive)
- `data` - Optional data associated with the interval

### IntervalTree

#### Constructor
- `IntervalTree(intervals=None)` - Create a new tree, optionally from a list of intervals

#### Static Methods
- `from_tuples(tuples)` - Create from list of (begin, end, data) tuples

#### Methods

**Adding intervals:**
- `add(interval)` - Add an Interval object
- `addi(begin, end, data=None)` - Add interval by specifying begin, end, data
- `update(intervals)` - Add multiple intervals

**Removing intervals:**
- `remove(interval)` - Remove interval (raises ValueError if not found)
- `removei(begin, end, data=None)` - Remove by specifying begin, end, data
- `discard(interval)` - Remove interval (silent if not found)
- `discardi(begin, end, data=None)` - Discard by specifying begin, end, data
- `clear()` - Remove all intervals

**Querying:**
- `at(point)` - Get all intervals containing point
- `overlap(begin, end=None)` - Get all intervals overlapping range
- `envelop(begin, end)` - Get all intervals fully contained in range
- `overlaps(begin, end=None)` - Check if any interval overlaps point/range
- `overlaps_point(point)` - Check if any interval contains point
- `overlaps_range(begin, end)` - Check if any interval overlaps range

**Tree properties:**
- `is_empty()` - Check if tree is empty
- `len(tree)` - Number of intervals in tree
- `begin()` - Leftmost point of any interval
- `end()` - Rightmost point of any interval
- `span()` - Length from begin() to end()
- `items()` - Get set of all intervals

**Other:**
- `copy()` - Create a shallow copy of the tree
- `contains(interval)` - Check if exact interval exists in tree
- `containsi(begin, end, data=None)` - Check by specifying begin, end, data
- `print_structure()` - Print tree structure for debugging
- `verify()` - Verify tree invariants (for debugging)

## Performance

The Rust implementation provides significant performance improvements over the pure Python implementation:

- Queries: O(m + log n) where m = number of matches, n = tree size
- Insertions: O(log n)
- Deletions: O(log n)
- Tree construction: O(n log n)

## Testing

Run the test suite:

```bash
python test_bindings.py
```

## License

Same as the original intervaltree package: Apache License 2.0
