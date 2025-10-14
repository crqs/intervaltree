# Quick Reference Card - Rust IntervalTree Python Bindings

## Installation

```bash
maturin develop --release
```

## Import

```python
import intervaltree
from intervaltree import Interval, IntervalTree
```

## Creating Intervals

```python
iv = Interval(0, 10)           # [0, 10)
iv = Interval(0, 10, "data")   # with data
```

## Creating Trees

```python
tree = IntervalTree()                          # empty
tree = IntervalTree([iv1, iv2, iv3])          # from list
tree = IntervalTree.from_tuples([             # from tuples
    (0, 10),
    (5, 15, "data")
])
```

## Adding to Tree

```python
tree.add(Interval(0, 10))      # add Interval object
tree.addi(0, 10)               # add by begin, end
tree.addi(0, 10, "data")       # add with data
tree.update([iv1, iv2])        # add multiple
```

## Removing from Tree

```python
tree.remove(iv)                # remove (error if not found)
tree.removei(0, 10)            # remove by begin, end
tree.discard(iv)               # remove (silent if not found)
tree.discardi(0, 10)           # discard by begin, end
tree.clear()                   # remove all
```

## Querying

```python
tree.at(7)                     # point query -> set of Intervals
tree.overlap(8, 25)            # range overlap -> set of Intervals
tree.envelop(8, 25)            # range envelop -> set of Intervals
```

## Boolean Queries

```python
tree.overlaps(7)               # point check -> bool
tree.overlaps(8, 25)           # range check -> bool
tree.overlaps_point(7)         # explicit point -> bool
tree.overlaps_range(8, 25)     # explicit range -> bool
```

## Tree Properties

```python
tree.is_empty()                # is empty? -> bool
len(tree)                      # count -> int
tree.begin()                   # leftmost point -> int
tree.end()                     # rightmost point -> int
tree.span()                    # total span -> int
tree.items()                   # all intervals -> set
```

## Membership

```python
iv in tree                     # contains? -> bool
tree.contains(iv)              # contains? -> bool
tree.containsi(0, 10)          # contains by begin, end -> bool
```

## Iteration

```python
for iv in tree:                # iterate intervals
    print(iv)

for iv in sorted(tree):        # iterate sorted
    print(iv)
```

## Interval Methods

```python
iv.contains_point(5)           # point inside? -> bool
iv.overlaps(8, 12)             # overlaps range? -> bool
iv.overlaps(other_iv)          # overlaps interval? -> bool
iv.overlap_size(8, 12)         # overlap size -> int
iv.range_matches(other_iv)     # same range? -> bool
iv.contains_interval(other)    # contains interval? -> bool
iv.distance_to(other)          # distance -> int
iv.is_null()                   # null interval? -> bool
iv.length()                    # length -> int
iv.copy()                      # shallow copy -> Interval
```

## Interval Properties

```python
iv.begin                       # start (inclusive)
iv.end                         # end (exclusive)
iv.data                        # associated data
```

## Utilities

```python
tree.copy()                    # copy tree -> IntervalTree
tree.print_structure()         # debug print -> str
tree.verify()                  # verify invariants -> None or raises
```

## Common Patterns

### Check if point is free
```python
if not tree.overlaps_point(point):
    print("Point is free!")
```

### Find gaps
```python
all_points = range(tree.begin(), tree.end())
free_points = [p for p in all_points if not tree.overlaps_point(p)]
```

### Get all data at point
```python
data_at_point = [iv.data for iv in tree.at(point) if iv.data]
```

### Remove all overlapping a range
```python
to_remove = tree.overlap(begin, end)
for iv in to_remove:
    tree.remove(iv)
```

### Merge touching intervals (manual)
```python
intervals = sorted(tree.items())
merged = []
current = intervals[0]

for next_iv in intervals[1:]:
    if current.end >= next_iv.begin:
        # Merge
        current = Interval(current.begin, max(current.end, next_iv.end))
    else:
        merged.append(current)
        current = next_iv
merged.append(current)
```

## Performance Tips

1. Use `tree.overlaps_point()` instead of `len(tree.at()) > 0`
2. Use `tree.overlaps_range()` instead of `len(tree.overlap()) > 0`
3. Build tree from list when possible (faster than repeated `add()`)
4. Use `discard()` if you're not sure interval exists
5. Always build with `--release` for production

## Complexity Reference

| Operation | Time Complexity |
|-----------|-----------------|
| Construction | O(n log n) |
| add/addi | O(log n) |
| remove/discard | O(log n) |
| at (point query) | O(m + log n) |
| overlap (range) | O(m + k log n) |
| envelop | O(m + k log n) |
| overlaps_point | O(log n) |
| contains | O(1) |
| len | O(1) |
| begin/end | O(1) |

Where:
- n = number of intervals
- m = number of matches
- k = size of search range

## Error Handling

```python
try:
    tree.remove(interval)
except ValueError:
    print("Interval not found")

# Or use discard for silent removal
tree.discard(interval)  # no error if not found
```
