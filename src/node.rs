// filepath: src/node.rs

use crate::interval::Interval;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PySet;
use pyo3::PyErr;
use std::cmp::max;
use std::collections::HashSet;

use std::hash::{Hash, Hasher};

// Wrapper for f64 to implement Eq, Ord, and Hash for use in HashSet
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrderedFloat(f64);

impl Eq for OrderedFloat {}

impl PartialOrd for OrderedFloat {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for OrderedFloat {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0
            .partial_cmp(&other.0)
            .unwrap_or(std::cmp::Ordering::Equal)
    }
}

impl Hash for OrderedFloat {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.to_bits().hash(state);
    }
}

impl From<f64> for OrderedFloat {
    fn from(f: f64) -> Self {
        OrderedFloat(f)
    }
}

#[pyclass(name = "Node", module = "intervaltree")]
#[derive(Debug, Clone)]
pub struct Node {
    pub x_center: f64,
    pub s_center: HashSet<Interval>,
    pub left_node: Option<Box<Node>>,
    pub right_node: Option<Box<Node>>,
    pub depth: usize,
    pub balance: i64,
}

impl Node {
    pub fn new(x_center: f64, s_center: HashSet<Interval>) -> Self {
        let mut node = Node {
            x_center,
            s_center,
            left_node: None,
            right_node: None,
            depth: 0,
            balance: 0,
        };
        node.refresh_balance();
        node
    }

    pub fn from_interval(interval: Interval) -> Box<Node> {
        let center = interval.begin;
        let mut s_center = HashSet::new();
        s_center.insert(interval);
        Box::new(Node::new(center, s_center))
    }

    pub fn from_intervals(intervals: Vec<Interval>) -> Option<Box<Node>> {
        if intervals.is_empty() {
            return None;
        }

        // Sort intervals first (matching Python's from_intervals -> from_sorted_intervals)
        let mut sorted_intervals = intervals;
        sorted_intervals.sort();

        let mid = sorted_intervals.len() / 2;
        let center_iv = &sorted_intervals[mid];
        let x_center = center_iv.begin;

        let mut s_center = HashSet::new();
        let mut s_left = Vec::new();
        let mut s_right = Vec::new();

        for iv in sorted_intervals {
            if iv.end <= x_center {
                s_left.push(iv);
            } else if iv.begin > x_center {
                s_right.push(iv);
            } else {
                s_center.insert(iv);
            }
        }

        let mut node = Node {
            x_center,
            s_center,
            left_node: Node::from_intervals(s_left),
            right_node: Node::from_intervals(s_right),
            depth: 0,
            balance: 0,
        };
        node.refresh_balance();
        node.rotate();
        Some(Box::new(node))
    }

    pub fn insert(&mut self, interval: Interval) {
        if interval.contains_point(self.x_center) {
            self.s_center.insert(interval);
        } else if interval.begin > self.x_center {
            if let Some(ref mut right) = self.right_node {
                right.insert(interval);
            } else {
                self.right_node = Some(Node::from_interval(interval));
            }
        } else if let Some(ref mut left) = self.left_node {
            left.insert(interval);
        } else {
            self.left_node = Some(Node::from_interval(interval));
        }
        self.refresh_balance();
        self.rotate();
    }

    pub fn refresh_balance(&mut self) {
        let left_depth = self.left_node.as_ref().map_or(0, |node| node.depth);
        let right_depth = self.right_node.as_ref().map_or(0, |node| node.depth);
        self.depth = 1 + max(left_depth, right_depth);
        self.balance = right_depth as i64 - left_depth as i64;
    }

    pub fn rotate(&mut self) -> &mut Self {
        self.refresh_balance();
        if self.balance.abs() < 2 {
            return self;
        }

        let my_heavy = self.balance > 0;
        let child_heavy = if my_heavy {
            self.right_node.as_ref().is_some_and(|n| n.balance > 0)
        } else {
            self.left_node.as_ref().is_some_and(|n| n.balance > 0)
        };

        let child_balance = if my_heavy {
            self.right_node.as_ref().map_or(0, |n| n.balance)
        } else {
            self.left_node.as_ref().map_or(0, |n| n.balance)
        };

        if my_heavy == child_heavy || child_balance == 0 {
            self.srotate()
        } else {
            self.drotate()
        }
    }

    fn srotate(&mut self) -> &mut Self {
        let heavy = self.balance > 0;

        if heavy {
            if let Some(mut save) = self.right_node.take() {
                self.right_node = save.left_node.take();
                self.refresh_balance();
                save.left_node = Some(Box::new(self.clone()));
                save.refresh_balance();
                *self = *save;
            }
        } else if let Some(mut save) = self.left_node.take() {
            self.left_node = save.right_node.take();
            self.refresh_balance();
            save.right_node = Some(Box::new(self.clone()));
            save.refresh_balance();
            *self = *save;
        }

        self.pull_up_overlapping_intervals()
    }

    fn drotate(&mut self) -> &mut Self {
        let my_heavy = self.balance > 0;

        if my_heavy {
            if let Some(ref mut right) = self.right_node {
                right.srotate();
            }
        } else if let Some(ref mut left) = self.left_node {
            left.srotate();
        }

        self.refresh_balance();
        self.srotate().pull_up_overlapping_intervals()
    }

    fn pull_up_overlapping_intervals(&mut self) -> &mut Self {
        // Pull up intervals from children that overlap this node's x_center
        let mut to_add = Vec::new();

        // Check left child
        if let Some(ref mut left) = self.left_node {
            let mut to_remove = Vec::new();
            for iv in &left.s_center {
                if iv.contains_point(self.x_center) {
                    to_add.push(iv.clone());
                    to_remove.push(iv.clone());
                }
            }
            for iv in to_remove {
                left.s_center.remove(&iv);
            }
            // If left's s_center is now empty, prune it
            if left.s_center.is_empty() {
                self.left_node = left.prune();
            } else {
                // Recursively pull up from left's children
                left.pull_up_overlapping_intervals();
            }
        }

        // Check right child
        if let Some(ref mut right) = self.right_node {
            let mut to_remove = Vec::new();
            for iv in &right.s_center {
                if iv.contains_point(self.x_center) {
                    to_add.push(iv.clone());
                    to_remove.push(iv.clone());
                }
            }
            for iv in to_remove {
                right.s_center.remove(&iv);
            }
            // If right's s_center is now empty, prune it
            if right.s_center.is_empty() {
                self.right_node = right.prune();
            } else {
                // Recursively pull up from right's children
                right.pull_up_overlapping_intervals();
            }
        }

        // Add pulled up intervals to this node
        for iv in to_add {
            self.s_center.insert(iv);
        }

        // Refresh balance after potential pruning
        self.refresh_balance();

        self
    }

    pub fn search_point(&self, point: f64) -> HashSet<Interval> {
        let mut result = HashSet::new();
        self.search_point_helper(point, &mut result);
        result
    }

    fn search_point_helper(&self, point: f64, result: &mut HashSet<Interval>) {
        for interval in &self.s_center {
            if interval.contains_point(point) {
                result.insert(interval.clone());
            }
        }

        if point < self.x_center {
            if let Some(ref left) = self.left_node {
                left.search_point_helper(point, result);
            }
        } else if point > self.x_center {
            if let Some(ref right) = self.right_node {
                right.search_point_helper(point, result);
            }
        }
    }

    pub fn search_overlap(&self, points: Vec<f64>) -> HashSet<Interval> {
        let mut result = HashSet::new();
        for point in points {
            self.search_point_helper(point, &mut result);
        }
        result
    }

    pub fn remove(&mut self, interval: &Interval) -> Result<Option<Box<Node>>, PyErr> {
        let mut done = false;
        self.remove_interval_helper(interval, &mut done, true)
    }

    pub fn discard(&mut self, interval: &Interval) {
        let mut done = false;
        let _ = self.remove_interval_helper(interval, &mut done, false);
    }

    fn remove_interval_helper(
        &mut self,
        interval: &Interval,
        done: &mut bool,
        should_raise_error: bool,
    ) -> Result<Option<Box<Node>>, PyErr> {
        if interval.contains_point(self.x_center) {
            if !should_raise_error && !self.s_center.contains(interval) {
                *done = true;
                return Ok(Some(Box::new(self.clone())));
            }

            if !self.s_center.remove(interval) {
                return Err(PyValueError::new_err(format!(
                    "Interval not found: {:?}",
                    interval
                )));
            }

            if !self.s_center.is_empty() {
                *done = true;
                return Ok(Some(Box::new(self.clone())));
            }

            Ok(self.prune())
        } else {
            let direction = interval.begin > self.x_center;

            if direction {
                if self.right_node.is_none() {
                    if should_raise_error {
                        return Err(PyValueError::new_err("Interval not found"));
                    }
                    *done = true;
                    return Ok(Some(Box::new(self.clone())));
                }

                if let Some(ref mut right) = self.right_node {
                    self.right_node =
                        right.remove_interval_helper(interval, done, should_raise_error)?;
                }
            } else {
                if self.left_node.is_none() {
                    if should_raise_error {
                        return Err(PyValueError::new_err("Interval not found"));
                    }
                    *done = true;
                    return Ok(Some(Box::new(self.clone())));
                }

                if let Some(ref mut left) = self.left_node {
                    self.left_node =
                        left.remove_interval_helper(interval, done, should_raise_error)?;
                }
            }

            if !*done {
                self.refresh_balance();
                self.rotate();
            }

            Ok(Some(Box::new(self.clone())))
        }
    }

    fn prune(&mut self) -> Option<Box<Node>> {
        if self.left_node.is_none() || self.right_node.is_none() {
            let direction = self.left_node.is_none();
            return if direction {
                self.right_node.take()
            } else {
                self.left_node.take()
            };
        }

        let (heir, new_left) = self.left_node.as_mut().unwrap().pop_greatest_child();
        self.left_node = new_left;

        let mut heir_node = heir;
        heir_node.left_node = self.left_node.take();
        heir_node.right_node = self.right_node.take();
        heir_node.refresh_balance();
        heir_node.rotate();

        Some(heir_node)
    }

    fn pop_greatest_child(&mut self) -> (Box<Node>, Option<Box<Node>>) {
        if self.right_node.is_none() {
            let mut intervals: Vec<_> = self.s_center.iter().cloned().collect();
            intervals.sort_by(|a, b| {
                a.end
                    .partial_cmp(&b.end)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then(
                        a.begin
                            .partial_cmp(&b.begin)
                            .unwrap_or(std::cmp::Ordering::Equal),
                    )
            });

            let max_iv = intervals.pop().unwrap();
            let mut new_x_center = self.x_center;

            while let Some(next_max_iv) = intervals.pop() {
                if next_max_iv.end == max_iv.end {
                    continue;
                }
                new_x_center = f64::max(new_x_center, next_max_iv.end);
                break;
            }

            let new_s_center: HashSet<Interval> = self
                .s_center
                .iter()
                .filter(|iv| iv.contains_point(new_x_center))
                .cloned()
                .collect();

            let child = Box::new(Node::new(new_x_center, new_s_center.clone()));

            for iv in &new_s_center {
                self.s_center.remove(iv);
            }

            if !self.s_center.is_empty() {
                return (child, Some(Box::new(self.clone())));
            } else {
                return (child, self.left_node.take());
            }
        }

        let (greatest_child, new_right) = self.right_node.as_mut().unwrap().pop_greatest_child();
        self.right_node = new_right;

        let mut to_move: Vec<Interval> = Vec::new();
        for iv in &self.s_center {
            if iv.contains_point(greatest_child.x_center) {
                to_move.push(iv.clone());
            }
        }

        let mut greatest_child_mut = greatest_child;
        for iv in &to_move {
            self.s_center.remove(iv);
            greatest_child_mut.s_center.insert(iv.clone());
        }

        if !self.s_center.is_empty() {
            self.refresh_balance();
            self.rotate();
            (greatest_child_mut, Some(Box::new(self.clone())))
        } else {
            let new_self = self.prune();
            (greatest_child_mut, new_self)
        }
    }

    pub fn contains_point(&self, point: f64) -> bool {
        for interval in &self.s_center {
            if interval.contains_point(point) {
                return true;
            }
        }

        let branch = if point > self.x_center {
            &self.right_node
        } else {
            &self.left_node
        };

        branch
            .as_ref()
            .is_some_and(|node| node.contains_point(point))
    }

    pub fn all_intervals(&self) -> HashSet<Interval> {
        let mut result = HashSet::new();
        self.all_intervals_helper(&mut result);
        result
    }

    fn all_intervals_helper(&self, result: &mut HashSet<Interval>) {
        result.extend(self.s_center.iter().cloned());

        if let Some(ref left) = self.left_node {
            left.all_intervals_helper(result);
        }

        if let Some(ref right) = self.right_node {
            right.all_intervals_helper(result);
        }
    }

    pub fn count_nodes(&self) -> usize {
        let mut count = 1;
        if let Some(ref left) = self.left_node {
            count += left.count_nodes();
        }
        if let Some(ref right) = self.right_node {
            count += right.count_nodes();
        }
        count
    }

    pub fn depth_score(&self, n: usize, m: usize) -> f64 {
        if n == 0 {
            return 0.0;
        }

        // dopt is the optimal maximum depth of the tree
        let dopt = 1 + ((m as f64).log2().floor() as usize);
        let f = 1.0 / (1 + n - dopt) as f64;
        f * self.depth_score_helper(1, dopt)
    }

    fn depth_score_helper(&self, d: usize, dopt: usize) -> f64 {
        // di is how many levels deeper than optimal d is
        let count = if d > dopt {
            let di = d - dopt;
            (di * self.s_center.len()) as f64
        } else {
            0.0
        };

        let mut total = count;
        if let Some(ref right) = self.right_node {
            total += right.depth_score_helper(d + 1, dopt);
        }
        if let Some(ref left) = self.left_node {
            total += left.depth_score_helper(d + 1, dopt);
        }
        total
    }

    pub fn compute_depth(&self) -> usize {
        let left_depth = self
            .left_node
            .as_ref()
            .map_or(0, |node| node.compute_depth());
        let right_depth = self
            .right_node
            .as_ref()
            .map_or(0, |node| node.compute_depth());
        1 + max(left_depth, right_depth)
    }

    pub fn verify(&self, parents: &HashSet<OrderedFloat>) -> Result<(), PyErr> {
        if self.s_center.is_empty() {
            return Err(PyValueError::new_err("s_center is empty!"));
        }

        let bal = self.balance;
        if bal.abs() >= 2 {
            return Err(PyValueError::new_err(format!(
                "Rotation should have happened! Balance: {}",
                bal
            )));
        }

        for iv in &self.s_center {
            if iv.begin >= iv.end {
                return Err(PyValueError::new_err(
                    "Invalid interval: begin >= end".to_string(),
                ));
            }
            if !iv.overlaps(&Interval::new(self.x_center, self.x_center + 1.0)) {
                return Err(PyValueError::new_err(
                    "Interval doesn't overlap x_center".to_string(),
                ));
            }
            for &parent in parents {
                if iv.contains_point(parent.0) {
                    return Err(PyValueError::new_err(format!(
                        "Interval overlaps ancestor: {}",
                        parent.0
                    )));
                }
            }
        }

        if let Some(ref left) = self.left_node {
            if left.x_center >= self.x_center {
                return Err(PyValueError::new_err(format!(
                    "Out-of-order left child! {}",
                    self.x_center
                )));
            }
            let mut new_parents = parents.clone();
            new_parents.insert(OrderedFloat(self.x_center));
            left.verify(&new_parents)?;
        }

        if let Some(ref right) = self.right_node {
            if right.x_center <= self.x_center {
                return Err(PyValueError::new_err(format!(
                    "Out-of-order right child! {}",
                    self.x_center
                )));
            }
            let mut new_parents = parents.clone();
            new_parents.insert(OrderedFloat(self.x_center));
            right.verify(&new_parents)?;
        }

        Ok(())
    }

    pub(crate) fn print_structure_impl(&self, indent: usize) -> String {
        Python::with_gil(|py| self.print_structure_impl_py(py, indent))
    }

    fn print_structure_impl_py(&self, py: Python, indent: usize) -> String {
        let sp = "    ".repeat(indent);
        let mut result = format!(
            "Node<{}, depth={}, balance={}>\n",
            self.x_center, self.depth, self.balance
        );

        // Sort intervals for consistent output
        let mut sorted_ivs: Vec<_> = self.s_center.iter().collect();
        sorted_ivs.sort_by(|a, b| {
            // Sort by begin, then end, then by data representation
            let cmp = a
                .begin
                .partial_cmp(&b.begin)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(
                    a.end
                        .partial_cmp(&b.end)
                        .unwrap_or(std::cmp::Ordering::Equal),
                );

            if cmp != std::cmp::Ordering::Equal {
                return cmp;
            }

            // If begin and end are equal, sort by data
            let a_repr = a.__repr__(py);
            let b_repr = b.__repr__(py);
            a_repr.cmp(&b_repr)
        });

        for iv in sorted_ivs {
            let iv_repr = iv.__repr__(py);
            result.push_str(&format!("{} {}\n", sp, iv_repr));
        }

        if let Some(ref left) = self.left_node {
            result.push_str(&format!("{}<:  ", sp));
            result.push_str(&left.print_structure_impl_py(py, indent + 1));
        }

        if let Some(ref right) = self.right_node {
            result.push_str(&format!("{}>:  ", sp));
            result.push_str(&right.print_structure_impl_py(py, indent + 1));
        }

        result
    }
}

#[pymethods]
impl Node {
    #[new]
    fn py_new() -> Self {
        Node {
            x_center: 0.0,
            s_center: HashSet::new(),
            left_node: None,
            right_node: None,
            depth: 0,
            balance: 0,
        }
    }

    #[getter]
    fn x_center(&self) -> f64 {
        self.x_center
    }

    #[setter]
    fn set_x_center(&mut self, value: f64) {
        self.x_center = value;
    }

    #[getter]
    fn s_center(&self, py: Python) -> PyResult<PyObject> {
        let set = PySet::empty(py)?;
        for iv in &self.s_center {
            set.add(Py::new(py, iv.clone())?)?;
        }
        Ok(set.into())
    }

    #[setter]
    fn set_s_center(&mut self, py: Python, value: PyObject) -> PyResult<()> {
        self.s_center.clear();
        let iter = value.as_ref(py).iter()?;
        for item in iter {
            let iv = item?.extract::<Interval>()?;
            self.s_center.insert(iv);
        }
        Ok(())
    }

    #[getter]
    fn left_node(&self, py: Python) -> PyResult<Option<Py<Node>>> {
        if let Some(ref node) = self.left_node {
            Ok(Some(Py::new(py, node.as_ref().clone())?))
        } else {
            Ok(None)
        }
    }

    #[setter]
    fn set_left_node(&mut self, py: Python, value: PyObject) -> PyResult<()> {
        if value.is_none(py) {
            self.left_node = None;
        } else {
            let node: Node = value.extract(py)?;
            self.left_node = Some(Box::new(node));
        }
        Ok(())
    }

    #[getter]
    fn right_node(&self, py: Python) -> PyResult<Option<Py<Node>>> {
        if let Some(ref node) = self.right_node {
            Ok(Some(Py::new(py, node.as_ref().clone())?))
        } else {
            Ok(None)
        }
    }

    #[setter]
    fn set_right_node(&mut self, py: Python, value: PyObject) -> PyResult<()> {
        if value.is_none(py) {
            self.right_node = None;
        } else {
            let node: Node = value.extract(py)?;
            self.right_node = Some(Box::new(node));
        }
        Ok(())
    }

    #[getter]
    fn depth(&self) -> usize {
        self.depth
    }

    #[setter]
    fn set_depth(&mut self, value: usize) {
        self.depth = value;
    }

    #[getter]
    fn balance(&self) -> i64 {
        self.balance
    }

    #[setter]
    fn set_balance(&mut self, value: i64) {
        self.balance = value;
    }

    fn print_structure(&self, _py: Python, tostring: Option<bool>) -> PyResult<Option<String>> {
        let result = self.print_structure_impl(0);
        if tostring.unwrap_or(false) {
            Ok(Some(result))
        } else {
            println!("{}", result);
            Ok(None)
        }
    }

    fn __bool__(&self) -> bool {
        true
    }
}
