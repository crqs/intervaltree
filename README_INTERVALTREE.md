# IntervalTree - Rust Implementation

A mutable, self-balancing interval tree for Rust, ported from the Python `intervaltree` library.

## Features

- **Self-balancing AVL tree** - Automatically maintains balance for optimal query performance
- **Point queries** - Find all intervals containing a specific point in O(m + log n) time
- **Range overlap queries** - Find all intervals overlapping a range in O(m + k*log n) time
- **Range envelop queries** - Find all intervals fully contained in a range
- **Set operations** - Union, intersection, difference operations between trees
- **Automatic boundary tracking** - Efficient range queries using boundary table

## Structure

The implementation consists of three main modules:

### `interval.rs`
Contains the `Interval` struct representing a half-open interval `[begin, end)` with optional data.

**Key Methods:**
- `new(begin, end)` - Create interval without data
- `new_with_data(begin, end, data)` - Create interval with data
- `contains_point(point)` - Check if interval contains a point
- `overlaps(other)` - Check if intervals overlap
- `distance_to(other)` - Calculate distance between intervals
- `is_null()` - Check if interval is null (begin >= end)
- `length()` - Get interval length

### `node.rs`
Contains the `Node` struct representing internal tree nodes with AVL balancing.

**Key Methods:**
- `from_intervals(intervals)` - Build tree from interval list
- `insert(interval)` - Insert interval with auto-balancing
- `remove(interval)` - Remove interval with auto-balancing
- `search_point(point)` - Find all intervals containing a point
- `search_overlap(points)` - Find intervals overlapping any point in list

### `intervaltree.rs`
Contains the `IntervalTree` struct - the main user-facing API.

**Key Methods:**
- `new()` - Create empty tree
- `add(interval)` / `addi(begin, end, data)` - Add intervals
- `remove(interval)` / `removei(begin, end, data)` - Remove intervals
- `at(point)` - Query by point
- `overlap(begin, end)` - Query by range overlap
- `envelop(begin, end)` - Query by range envelopment
- `union(other)` / `intersection(other)` / `difference(other)` - Set operations

## Usage

```rust
use intervaltree::{interval::Interval, intervaltree::IntervalTree};

// Create a new tree
let mut tree = IntervalTree::new();

// Add intervals
tree.addi(0, 10, None);
tree.addi(5, 15, Some("overlap".to_string()));
tree.addi(20, 30, Some("data".to_string()));

// Query by point
let at_7 = tree.at(7);  // Returns intervals containing point 7

// Query by range
let overlap = tree.overlap(8, 25);  // Returns intervals overlapping [8, 25)

// Check overlaps
if tree.overlaps_point(7) {
    println!("Tree contains intervals overlapping point 7");
}

// Remove intervals
let iv = Interval::new(0, 10);
tree.remove(&iv).ok();

// Set operations
let tree2 = tree.copy();
let union_tree = tree.union(&tree2);
let intersection_tree = tree.intersection(&tree2);
```

## Complexity

| Operation | Time Complexity |
|-----------|----------------|
| `add()` | O(log n) |
| `remove()` | O(log n) |
| `at(point)` | O(m + log n) |
| `overlap(begin, end)` | O(m + k*log n) |
| `envelop(begin, end)` | O(m + k*log n) |
| `overlaps_point()` | O(log n) |
| `overlaps_range()` | O(r*log n) |

Where:
- n = size of the tree
- m = number of matches
- k = size of search range
- r = range length

## Differences from Python Implementation

1. **Data Type**: Rust implementation uses `Option<String>` for data field (Python uses `Any`)
2. **Numeric Types**: Currently uses `i32` for interval bounds (Python uses `Number`)
3. **Error Handling**: Uses `Result<T, String>` instead of exceptions
4. **Iterators**: Returns owned collections instead of iterators in some cases

## Testing

Run the example:
```bash
cargo run --example basic_usage
```

## Future Improvements

- [ ] Generic data types for interval data field
- [ ] Generic numeric types for interval bounds
- [ ] Additional merge operations (merge_overlaps, merge_equals, etc.)
- [ ] Slice/chop operations
- [ ] Iterator-based query methods
- [ ] Comprehensive test suite
- [ ] Python bindings via PyO3

## License

This is a Rust port of the Python `intervaltree` library.

Original Python implementation:
- Copyright 2013-2018 Chaim Leib Halbert
- Modifications Copyright 2014 Konstantin Tretyakov
- Licensed under the Apache License, Version 2.0
