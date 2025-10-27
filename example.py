#!/usr/bin/env python3
"""
Simple example demonstrating the Rust IntervalTree Python bindings.
Run this after building with: maturin develop
"""

import intervaltree

def main():
    print("="*60)
    print("Rust IntervalTree Python Bindings - Example")
    print("="*60)
    print()
    
    # Create a new interval tree
    print("Creating an interval tree...")
    tree = intervaltree.IntervalTree()
    print(f"  Empty tree: {tree}")
    print()
    
    # Add some intervals
    print("Adding intervals...")
    tree.addi(0, 10, "First interval")
    tree.addi(5, 15, "Second interval")
    tree.addi(20, 30, "Third interval")
    tree.addi(25, 35, "Fourth interval")
    print(f"  Tree with {len(tree)} intervals")
    print()
    
    # Query by point
    print("Querying intervals at point 7:")
    results = tree.at(7)
    for iv in sorted(results):
        print(f"  {iv}")
    print()
    
    # Query by range
    print("Querying intervals overlapping range [8, 28):")
    results = tree.overlap(8, 28)
    for iv in sorted(results):
        print(f"  {iv}")
    print()
    
    # Check if point is covered
    print("Checking point coverage:")
    for point in [7, 17, 27]:
        covered = tree.overlaps_point(point)
        print(f"  Point {point}: {'covered' if covered else 'not covered'}")
    print()
    
    # Get tree span
    print("Tree span information:")
    print(f"  Begin: {tree.begin()}")
    print(f"  End: {tree.end()}")
    print(f"  Span: {tree.span()}")
    print()
    
    # Create intervals and test relationships
    print("Testing interval relationships:")
    iv1 = intervaltree.Interval(10, 20)
    iv2 = intervaltree.Interval(15, 25)
    iv3 = intervaltree.Interval(30, 40)
    
    print(f"  iv1: {iv1}")
    print(f"  iv2: {iv2}")
    print(f"  iv3: {iv3}")
    print(f"  iv1 overlaps iv2: {iv1.overlaps(iv2.begin, iv2.end)}")
    print(f"  iv1 overlaps iv3: {iv1.overlaps(iv3.begin, iv3.end)}")
    print(f"  Distance iv1 to iv3: {iv1.distance_to(iv3)}")
    print()
    
    # Remove an interval
    print("Removing an interval...")
    to_remove = intervaltree.Interval(0, 10, "First interval")
    tree.remove(to_remove)
    print(f"  Tree now has {len(tree)} intervals")
    print()
    
    # Iterate over all intervals
    print("All intervals in tree:")
    for iv in sorted(tree):
        print(f"  {iv}")
    print()
    
    # Create tree from intervals
    print("Creating tree from list of intervals:")
    intervals = [
        intervaltree.Interval(0, 5, "A"),
        intervaltree.Interval(3, 8, "B"),
        intervaltree.Interval(6, 11, "C"),
        intervaltree.Interval(10, 15, "D"),
    ]
    tree2 = intervaltree.IntervalTree(intervals)
    print(f"  Created tree with {len(tree2)} intervals")
    print()
    
    # Find all intervals containing a specific point
    print("Finding all intervals containing point 7:")
    for iv in sorted(tree2.at(7)):
        print(f"  {iv}")
    print()
    
    # Copy tree
    print("Copying tree:")
    tree3 = tree2.copy()
    print(f"  Original tree: {len(tree2)} intervals")
    print(f"  Copied tree: {len(tree3)} intervals")
    tree2.clear()
    print(f"  After clearing original: {len(tree2)} intervals")
    print(f"  Copied tree unchanged: {len(tree3)} intervals")
    print()
    
    print("="*60)
    print("Example complete!")
    print("="*60)


if __name__ == "__main__":
    try:
        main()
    except ImportError as e:
        print("Error: Could not import intervaltree module")
        print("Please build the module first with: maturin develop")
        print(f"Error details: {e}")
        exit(1)
    except Exception as e:
        print(f"Error: {e}")
        import traceback
        traceback.print_exc()
        exit(1)
