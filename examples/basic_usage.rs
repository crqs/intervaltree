// filepath: examples/basic_usage.rs

use intervaltree::{interval::Interval, intervaltree::IntervalTree};

fn main() {
    // Create a new empty tree
    let mut tree = IntervalTree::new();
    println!("Empty tree: {:?}", tree);
    
    // Add some intervals
    tree.addi(0, 10, None);
    tree.addi(5, 15, Some("overlap".to_string()));
    tree.addi(20, 30, Some("separate".to_string()));
    
    println!("\nTree with 3 intervals: {:?}", tree);
    println!("Tree size: {}", tree.len());
    
    // Query by point
    let at_7 = tree.at(7);
    println!("\nIntervals containing point 7: {:?}", at_7);
    
    // Query by range overlap
    let overlap = tree.overlap(8, 25);
    println!("\nIntervals overlapping range [8, 25): {:?}", overlap);
    
    // Check if tree overlaps a point
    println!("\nTree overlaps point 7? {}", tree.overlaps_point(7));
    println!("Tree overlaps point 100? {}", tree.overlaps_point(100));
    
    // Get tree boundaries
    println!("\nTree begins at: {}", tree.begin());
    println!("Tree ends at: {}", tree.end());
    println!("Tree span: {}", tree.span());
    
    // Remove an interval
    let iv_to_remove = Interval::new(0, 10);
    tree.remove(&iv_to_remove).ok();
    println!("\nAfter removing [0, 10): {:?}", tree);
    
    // Verify tree integrity
    match tree.verify() {
        Ok(_) => println!("\nTree verification passed!"),
        Err(e) => println!("\nTree verification failed: {}", e),
    }
}
