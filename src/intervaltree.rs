// filepath: src/intervaltree.rs

use crate::interval::Interval;
use crate::node::Node;
use pyo3::exceptions::{PyAssertionError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyList, PySet, PySlice, PyTuple};
use std::collections::{BTreeMap, HashSet};

// Wrapper for f64 to implement Ord for use in BTreeMap
#[derive(Debug, Clone, Copy, PartialEq)]
struct OrderedFloat(f64);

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

impl From<f64> for OrderedFloat {
    fn from(f: f64) -> Self {
        OrderedFloat(f)
    }
}

#[pyclass(name = "IntervalTree", module = "intervaltree")]
pub struct IntervalTree {
    all_intervals: HashSet<Interval>,
    top_node: Option<Box<Node>>,
    boundary_table: BTreeMap<OrderedFloat, usize>,
}

#[allow(non_local_definitions)]
#[pymethods]
impl IntervalTree {
    #[new]
    #[pyo3(signature = (intervals=None))]
    fn new(py: Python, intervals: Option<PyObject>) -> PyResult<Self> {
        let mut tree = IntervalTree {
            all_intervals: HashSet::new(),
            top_node: None,
            boundary_table: BTreeMap::new(),
        };

        if let Some(ivs) = intervals {
            // Try to iterate over the input (works for lists, sets, etc.)
            let iter = ivs.as_ref(py).iter()?;
            for item in iter {
                let iv = item?.extract::<Interval>()?;
                if iv.is_null() {
                    return Err(PyValueError::new_err(format!(
                        "IntervalTree: Null Interval objects not allowed in IntervalTree: {:?}",
                        iv
                    )));
                }
                tree.all_intervals.insert(iv.clone());
                tree.add_boundaries(&iv);
            }
            tree.top_node = Node::from_intervals(tree.all_intervals.iter().cloned().collect());
        }

        Ok(tree)
    }

    #[staticmethod]
    fn from_tuples(py: Python, tuples: PyObject) -> PyResult<Self> {
        let mut tree = IntervalTree {
            all_intervals: HashSet::new(),
            top_node: None,
            boundary_table: BTreeMap::new(),
        };

        let iter = tuples.as_ref(py).iter()?;
        for item in iter {
            let tuple = item?;
            let tuple_len = tuple.len()?;

            let (begin, end, data) = if tuple_len == 2 {
                let begin: f64 = tuple.get_item(0)?.extract()?;
                let end: f64 = tuple.get_item(1)?.extract()?;
                (begin, end, None)
            } else if tuple_len == 3 {
                let begin: f64 = tuple.get_item(0)?.extract()?;
                let end: f64 = tuple.get_item(1)?.extract()?;
                let data_obj: PyObject = tuple.get_item(2)?.extract()?;
                let data = if data_obj.is_none(py) {
                    None
                } else {
                    Some(data_obj)
                };
                (begin, end, data)
            } else {
                return Err(PyValueError::new_err(format!(
                    "expected tuple of length 2 or 3, but got tuple of length {}",
                    tuple_len
                )));
            };

            let iv = Interval {
                begin,
                end,
                begin_obj: None,
                end_obj: None,
                data,
            };

            if iv.is_null() {
                return Err(PyValueError::new_err(format!(
                    "Null Interval objects not allowed in IntervalTree: {:?}",
                    iv
                )));
            }
            tree.all_intervals.insert(iv.clone());
            tree.add_boundaries(&iv);
        }

        tree.top_node = Node::from_intervals(tree.all_intervals.iter().cloned().collect());
        Ok(tree)
    }

    fn copy(&self, _py: Python) -> PyResult<Self> {
        let intervals: Vec<Interval> = self.all_intervals.iter().map(|iv| iv.copy()).collect();
        let mut tree = IntervalTree {
            all_intervals: HashSet::new(),
            top_node: None,
            boundary_table: BTreeMap::new(),
        };

        for iv in intervals {
            tree.all_intervals.insert(iv.clone());
            tree.add_boundaries(&iv);
        }
        tree.top_node = Node::from_intervals(tree.all_intervals.iter().cloned().collect());
        Ok(tree)
    }

    fn add(&mut self, _py: Python, interval: PyRef<Interval>) {
        if self.all_intervals.contains(&*interval) {
            return;
        }

        if interval.is_null() {
            panic!(
                "Null Interval objects not allowed in IntervalTree: {:?}",
                interval
            );
        }

        if self.top_node.is_none() {
            self.top_node = Some(Node::from_interval((*interval).clone()));
        } else if let Some(ref mut node) = self.top_node {
            node.insert((*interval).clone());
        }
        self.add_boundaries(&interval);
        self.all_intervals.insert((*interval).clone());
    }

    #[pyo3(signature = (begin, end, data=None))]
    fn addi(&mut self, _py: Python, begin: f64, end: f64, data: Option<PyObject>) -> PyResult<()> {
        // If data is Some(None), convert to None
        let data = data.and_then(|d| if d.is_none(_py) { None } else { Some(d) });

        let iv = Interval {
            begin,
            end,
            begin_obj: None,
            end_obj: None,
            data,
        };

        if self.all_intervals.contains(&iv) {
            return Ok(());
        }

        if iv.is_null() {
            return Err(PyValueError::new_err(
                "Null Interval objects not allowed in IntervalTree",
            ));
        }

        if self.top_node.is_none() {
            self.top_node = Some(Node::from_interval(iv.clone()));
        } else if let Some(ref mut node) = self.top_node {
            node.insert(iv.clone());
        }
        self.add_boundaries(&iv);
        self.all_intervals.insert(iv);
        Ok(())
    }

    fn update(&mut self, py: Python, intervals: PyObject) -> PyResult<()> {
        // Convert to iterable
        let iter = intervals.as_ref(py).iter()?;
        for item in iter {
            let iv = item?.extract::<PyRef<Interval>>()?;

            if iv.is_null() {
                return Err(PyValueError::new_err(format!(
                    "Null Interval objects not allowed in IntervalTree: {:?}",
                    iv
                )));
            }

            if self.all_intervals.contains(&*iv) {
                continue;
            }

            if self.top_node.is_none() {
                self.top_node = Some(Node::from_interval((*iv).clone()));
            } else if let Some(ref mut node) = self.top_node {
                node.insert((*iv).clone());
            }
            self.add_boundaries(&iv);
            self.all_intervals.insert((*iv).clone());
        }
        Ok(())
    }

    fn remove(&mut self, _py: Python, interval: PyRef<Interval>) -> PyResult<()> {
        if !self.all_intervals.contains(&*interval) {
            return Err(PyValueError::new_err("Interval not found"));
        }

        if let Some(ref mut node) = self.top_node {
            self.top_node = node.remove(&interval)?;
        }
        self.all_intervals.remove(&*interval);
        self.remove_boundaries(&interval);
        Ok(())
    }

    #[pyo3(signature = (begin, end, data=None))]
    fn removei(
        &mut self,
        _py: Python,
        begin: f64,
        end: f64,
        data: Option<PyObject>,
    ) -> PyResult<()> {
        let iv = Interval {
            begin,
            end,
            begin_obj: None,
            end_obj: None,
            data,
        };

        if !self.all_intervals.contains(&iv) {
            return Err(PyValueError::new_err("Interval not found"));
        }

        if let Some(ref mut node) = self.top_node {
            self.top_node = node.remove(&iv)?;
        }
        self.all_intervals.remove(&iv);
        self.remove_boundaries(&iv);
        Ok(())
    }

    fn discard(&mut self, _py: Python, interval: PyRef<Interval>) {
        if !self.all_intervals.contains(&*interval) {
            return;
        }

        self.all_intervals.remove(&*interval);
        if let Some(ref mut node) = self.top_node {
            node.discard(&interval);
        }
        self.remove_boundaries(&interval);
    }

    #[pyo3(signature = (begin, end, data=None))]
    fn discardi(&mut self, _py: Python, begin: f64, end: f64, data: Option<PyObject>) {
        let iv = Interval {
            begin,
            end,
            begin_obj: None,
            end_obj: None,
            data,
        };

        if !self.all_intervals.contains(&iv) {
            return;
        }

        self.all_intervals.remove(&iv);
        if let Some(ref mut node) = self.top_node {
            node.discard(&iv);
        }
        self.remove_boundaries(&iv);
    }

    fn is_empty(&self) -> bool {
        self.all_intervals.is_empty()
    }

    fn __len__(&self) -> usize {
        self.all_intervals.len()
    }

    fn at(&self, py: Python, point: f64) -> PyResult<PyObject> {
        let result = if let Some(ref node) = self.top_node {
            node.search_point(point)
        } else {
            HashSet::new()
        };

        let py_set = PySet::empty(py)?;
        for iv in result {
            py_set.add(Py::new(py, iv)?)?;
        }
        Ok(py_set.into())
    }

    #[pyo3(signature = (begin, end=None))]
    fn overlap(&self, py: Python, begin: PyObject, end: Option<PyObject>) -> PyResult<PyObject> {
        // Try to extract Interval from begin first
        if end.is_none() {
            if let Ok(iv) = begin.extract::<PyRef<Interval>>(py) {
                return self.overlap_impl(py, iv.begin, Some(iv.end));
            }
        }

        let begin_val: f64 = begin.extract(py)?;
        let end_val = if let Some(e) = end {
            Some(e.extract::<f64>(py)?)
        } else {
            None
        };

        self.overlap_impl(py, begin_val, end_val)
    }

    fn overlap_impl(&self, py: Python, begin: f64, end: Option<f64>) -> PyResult<PyObject> {
        if self.top_node.is_none() {
            return Ok(PySet::empty(py)?.into());
        }

        let end_val = match end {
            Some(e) => e,
            None => return self.at(py, begin),
        };

        if begin >= end_val {
            return Ok(PySet::empty(py)?.into());
        }

        let mut result = if let Some(ref node) = self.top_node {
            node.search_point(begin)
        } else {
            HashSet::new()
        };

        let keys: Vec<f64> = self
            .boundary_table
            .range(OrderedFloat(begin)..OrderedFloat(end_val))
            .map(|(k, _)| k.0)
            .collect();

        if let Some(ref node) = self.top_node {
            result.extend(node.search_overlap(keys));
        }

        let py_set = PySet::empty(py)?;
        for iv in result {
            py_set.add(Py::new(py, iv)?)?;
        }
        Ok(py_set.into())
    }

    fn envelop(&self, py: Python, begin: f64, end: f64) -> PyResult<PyObject> {
        if self.top_node.is_none() || begin >= end {
            return Ok(PySet::empty(py)?.into());
        }

        let mut result = if let Some(ref node) = self.top_node {
            node.search_point(begin)
        } else {
            HashSet::new()
        };

        let keys: Vec<f64> = self
            .boundary_table
            .range(OrderedFloat(begin)..OrderedFloat(end))
            .map(|(k, _)| k.0)
            .collect();

        if let Some(ref node) = self.top_node {
            result.extend(node.search_overlap(keys));
        }

        let filtered: HashSet<_> = result
            .into_iter()
            .filter(|iv| iv.begin >= begin && iv.end <= end)
            .collect();

        let py_set = PySet::empty(py)?;
        for iv in filtered {
            py_set.add(Py::new(py, iv)?)?;
        }
        Ok(py_set.into())
    }

    fn overlaps_point(&self, point: f64) -> bool {
        if self.is_empty() {
            return false;
        }
        if let Some(ref node) = self.top_node {
            node.contains_point(point)
        } else {
            false
        }
    }

    fn overlaps_range(&self, begin: f64, end: f64) -> bool {
        if self.is_empty() || begin >= end {
            return false;
        }

        if self.overlaps_point(begin) {
            return true;
        }

        self.boundary_table
            .range(OrderedFloat(begin)..OrderedFloat(end))
            .any(|(bound, _)| self.overlaps_point(bound.0))
    }

    #[pyo3(signature = (begin, end=None))]
    fn overlaps(&self, py: Python, begin: PyObject, end: Option<f64>) -> PyResult<bool> {
        // Try to extract as Interval first
        if let Ok(iv) = begin.extract::<Interval>(py) {
            return Ok(self.overlaps_range(iv.begin, iv.end));
        }

        // Extract as float
        let begin_val = begin.extract::<f64>(py)?;

        if let Some(e) = end {
            Ok(self.overlaps_range(begin_val, e))
        } else {
            Ok(self.overlaps_point(begin_val))
        }
    }

    fn find_nested(&self, py: Python) -> PyResult<PyObject> {
        use pyo3::types::PyDict;

        let result = PyDict::new(py);

        if self.all_intervals.is_empty() {
            return Ok(result.into());
        }

        // Sort intervals by length in descending order
        let mut long_ivs: Vec<_> = self.all_intervals.iter().collect();
        long_ivs.sort_by(|a, b| {
            let len_a = a.end - a.begin;
            let len_b = b.end - b.begin;
            len_b
                .partial_cmp(&len_a)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        // Find nested intervals
        for (i, parent) in long_ivs.iter().enumerate() {
            for child in long_ivs.iter().skip(i + 1) {
                if parent.contains_interval(child) {
                    let parent_py = Py::new(py, (*parent).clone())?;
                    let child_py = Py::new(py, (*child).clone())?;

                    if let Some(set) = result.get_item(parent_py.as_ref(py))? {
                        let pyset = set.downcast::<PySet>()?;
                        pyset.add(child_py)?;
                    } else {
                        let new_set = PySet::empty(py)?;
                        new_set.add(child_py)?;
                        result.set_item(parent_py, new_set)?;
                    }
                }
            }
        }

        Ok(result.into())
    }

    fn begin(&self) -> f64 {
        self.boundary_table
            .keys()
            .next()
            .map(|k| k.0)
            .unwrap_or(0.0)
    }

    fn end(&self) -> f64 {
        self.boundary_table
            .keys()
            .next_back()
            .map(|k| k.0)
            .unwrap_or(0.0)
    }

    fn span(&self) -> f64 {
        if self.is_empty() {
            0.0
        } else {
            self.end() - self.begin()
        }
    }

    fn clear(&mut self) {
        self.all_intervals.clear();
        self.top_node = None;
        self.boundary_table.clear();
    }

    fn items(&self, py: Python) -> PyResult<PyObject> {
        let py_set = PySet::empty(py)?;
        for iv in &self.all_intervals {
            py_set.add(Py::new(py, iv.clone())?)?;
        }
        Ok(py_set.into())
    }

    fn __contains__(&self, _py: Python, interval: PyRef<Interval>) -> bool {
        self.all_intervals.contains(&*interval)
    }

    #[pyo3(signature = (begin, end, data=None))]
    fn containsi(&self, _py: Python, begin: f64, end: f64, data: Option<PyObject>) -> bool {
        let iv = Interval {
            begin,
            end,
            begin_obj: None,
            end_obj: None,
            data,
        };
        self.all_intervals.contains(&iv)
    }

    fn __repr__(&self, _py: Python) -> PyResult<String> {
        if self.is_empty() {
            return Ok("IntervalTree()".to_string());
        }

        let mut intervals: Vec<_> = self.all_intervals.iter().collect();
        intervals.sort();

        let interval_strs: Vec<String> = intervals
            .iter()
            .map(|iv| {
                // Manually format the interval to avoid GIL issues
                if iv.data.is_some() {
                    format!("Interval({}, {}, ...)", iv.begin, iv.end)
                } else {
                    format!("Interval({}, {})", iv.begin, iv.end)
                }
            })
            .collect();

        Ok(format!("IntervalTree([{}])", interval_strs.join(", ")))
    }

    fn __str__(&self, py: Python) -> PyResult<String> {
        self.__repr__(py)
    }

    fn __iter__(&self, py: Python) -> PyResult<PyObject> {
        let list = PyList::empty(py);
        for iv in &self.all_intervals {
            list.append(Py::new(py, iv.clone())?)?;
        }
        // Return an iterator over the list
        let iter_method = list.getattr("__iter__")?;
        Ok(iter_method.call0()?.into())
    }

    fn __eq__(&self, _py: Python, other: PyRef<IntervalTree>) -> bool {
        self.all_intervals == other.all_intervals
    }

    #[pyo3(signature = (tostring=false))]
    fn print_structure(&self, tostring: bool) -> Option<String> {
        let result = if let Some(ref node) = self.top_node {
            node.print_structure_impl(0)
        } else {
            "<empty IntervalTree>".to_string()
        };

        if tostring {
            Some(result)
        } else {
            println!("{}", result);
            None
        }
    }

    #[getter]
    fn all_intervals(&self, py: Python) -> PyResult<PyObject> {
        let set = PySet::empty(py)?;
        for iv in &self.all_intervals {
            set.add(Py::new(py, iv.clone())?)?;
        }
        Ok(set.into())
    }

    #[getter]
    fn top_node(&self, py: Python) -> PyResult<Option<Py<Node>>> {
        if let Some(ref node) = self.top_node {
            Ok(Some(Py::new(py, node.as_ref().clone())?))
        } else {
            Ok(None)
        }
    }

    #[setter]
    fn set_all_intervals(&mut self, py: Python, value: PyObject) -> PyResult<()> {
        self.all_intervals.clear();
        let iter = value.as_ref(py).iter()?;
        for item in iter {
            let iv = item?.extract::<Interval>()?;
            self.all_intervals.insert(iv);
        }
        Ok(())
    }

    fn verify(&self) -> PyResult<()> {
        if !self.all_intervals.is_empty() {
            if let Some(ref node) = self.top_node {
                let node_intervals = node.all_intervals();
                if node_intervals != self.all_intervals {
                    return Err(PyAssertionError::new_err(
                        "Tree and membership set are out of sync!",
                    ));
                }

                for iv in &self.all_intervals {
                    if iv.is_null() {
                        return Err(PyAssertionError::new_err(format!(
                            "Null Interval not allowed: {:?}",
                            iv
                        )));
                    }
                }

                let mut bound_check: BTreeMap<OrderedFloat, usize> = BTreeMap::new();
                for iv in &self.all_intervals {
                    *bound_check.entry(OrderedFloat(iv.begin)).or_insert(0) += 1;
                    *bound_check.entry(OrderedFloat(iv.end)).or_insert(0) += 1;
                }

                if bound_check != self.boundary_table {
                    return Err(PyValueError::new_err("Boundary table is out of sync!"));
                }

                node.verify(&HashSet::new())?;
            } else {
                return Err(PyValueError::new_err(
                    "top_node is None but all_intervals is not empty!",
                ));
            }
        } else {
            if !self.boundary_table.is_empty() {
                return Err(PyValueError::new_err("Boundary table should be empty!"));
            }
            if self.top_node.is_some() {
                return Err(PyValueError::new_err("top_node should be None!"));
            }
        }
        Ok(())
    }

    #[pyo3(signature = (full_report=false))]
    fn score(&self, py: Python, full_report: bool) -> PyResult<PyObject> {
        use pyo3::types::PyDict;

        let n = self.all_intervals.len();

        if n <= 2 {
            if full_report {
                let dict = PyDict::new(py);
                dict.set_item("depth", 0.0)?;
                dict.set_item("s_center", 0.0)?;
                dict.set_item("_cumulative", 0.0)?;
                return Ok(dict.into());
            } else {
                return Ok(0.0f64.into_py(py));
            }
        }

        let m = if let Some(ref node) = self.top_node {
            node.count_nodes()
        } else {
            0
        };

        let depth_score = if let Some(ref node) = self.top_node {
            node.depth_score(n, m)
        } else {
            0.0
        };

        let s_center_score = {
            let raw = (n - m) as f64;
            let maximum = (n - 1) as f64;
            raw / maximum
        };

        let cumulative = depth_score.max(s_center_score);

        if full_report {
            let dict = PyDict::new(py);
            dict.set_item("depth", depth_score)?;
            dict.set_item("s_center", s_center_score)?;
            dict.set_item("_cumulative", cumulative)?;
            Ok(dict.into())
        } else {
            Ok(cumulative.into_py(py))
        }
    }

    fn pop(&mut self, py: Python) -> PyResult<Py<Interval>> {
        if self.all_intervals.is_empty() {
            return Err(pyo3::exceptions::PyKeyError::new_err("pop from empty tree"));
        }

        let iv = self.all_intervals.iter().next().unwrap().clone();
        if let Some(ref mut node) = self.top_node {
            self.top_node = node.remove(&iv)?;
        }
        self.all_intervals.remove(&iv);
        self.remove_boundaries(&iv);

        Py::new(py, iv)
    }

    fn union(&self, py: Python, other: PyObject) -> PyResult<IntervalTree> {
        // Convert other to IntervalTree if needed
        let other_tree = if let Ok(tree) = other.extract::<PyRef<IntervalTree>>(py) {
            // Manually copy the tree data
            IntervalTree {
                all_intervals: tree.all_intervals.clone(),
                top_node: tree.top_node.clone(),
                boundary_table: tree.boundary_table.clone(),
            }
        } else {
            // Try to create from iterable
            let mut tree = IntervalTree {
                all_intervals: HashSet::new(),
                top_node: None,
                boundary_table: BTreeMap::new(),
            };
            let iter = other.as_ref(py).iter()?;
            for item in iter {
                let iv = item?.extract::<Interval>()?;
                if iv.is_null() {
                    return Err(PyValueError::new_err(format!(
                        "Null Interval objects not allowed: {:?}",
                        iv
                    )));
                }
                tree.all_intervals.insert(iv.clone());
                tree.add_boundaries(&iv);
            }
            tree.top_node = Node::from_intervals(tree.all_intervals.iter().cloned().collect());
            tree
        };

        let mut result = IntervalTree {
            all_intervals: self.all_intervals.clone(),
            top_node: None,
            boundary_table: self.boundary_table.clone(),
        };

        for iv in &other_tree.all_intervals {
            if !result.all_intervals.contains(iv) {
                result.all_intervals.insert(iv.clone());
                result.add_boundaries(iv);
            }
        }

        result.top_node = Node::from_intervals(result.all_intervals.iter().cloned().collect());
        Ok(result)
    }

    fn __or__(&self, py: Python, other: PyRef<IntervalTree>) -> PyResult<IntervalTree> {
        self.union(py, other.into_py(py))
    }

    fn __ior__(&mut self, _py: Python, other: PyRef<IntervalTree>) -> PyResult<()> {
        for iv in &other.all_intervals {
            if !self.all_intervals.contains(iv) {
                if self.top_node.is_none() {
                    self.top_node = Some(Node::from_interval(iv.clone()));
                } else if let Some(ref mut node) = self.top_node {
                    node.insert(iv.clone());
                }
                self.add_boundaries(iv);
                self.all_intervals.insert(iv.clone());
            }
        }
        Ok(())
    }

    fn difference(&self, other: PyRef<IntervalTree>) -> IntervalTree {
        let mut result = IntervalTree {
            all_intervals: HashSet::new(),
            top_node: None,
            boundary_table: BTreeMap::new(),
        };

        for iv in &self.all_intervals {
            if !other.all_intervals.contains(iv) {
                result.all_intervals.insert(iv.clone());
                result.add_boundaries(iv);
            }
        }

        result.top_node = Node::from_intervals(result.all_intervals.iter().cloned().collect());
        result
    }

    fn __sub__(&self, other: PyRef<IntervalTree>) -> IntervalTree {
        self.difference(other)
    }

    fn difference_update(&mut self, other: PyRef<IntervalTree>) -> PyResult<()> {
        let to_remove: Vec<Interval> = self
            .all_intervals
            .iter()
            .filter(|iv| other.all_intervals.contains(iv))
            .cloned()
            .collect();

        for iv in to_remove {
            if let Some(ref mut node) = self.top_node {
                self.top_node = node.remove(&iv)?;
            }
            self.all_intervals.remove(&iv);
            self.remove_boundaries(&iv);
        }

        // Rebuild tree from remaining intervals
        self.top_node = Node::from_intervals(self.all_intervals.iter().cloned().collect());

        Ok(())
    }

    fn intersection(&self, other: PyRef<IntervalTree>) -> IntervalTree {
        let mut result = IntervalTree {
            all_intervals: HashSet::new(),
            top_node: None,
            boundary_table: BTreeMap::new(),
        };

        // Choose the smaller set to iterate
        let (shorter, longer) = if self.all_intervals.len() <= other.all_intervals.len() {
            (&self.all_intervals, &other.all_intervals)
        } else {
            (&other.all_intervals, &self.all_intervals)
        };

        for iv in shorter {
            if longer.contains(iv) {
                result.all_intervals.insert(iv.clone());
                result.add_boundaries(iv);
            }
        }

        result.top_node = Node::from_intervals(result.all_intervals.iter().cloned().collect());
        result
    }

    fn intersection_update(&mut self, other: PyRef<IntervalTree>) -> PyResult<()> {
        let to_remove: Vec<Interval> = self
            .all_intervals
            .iter()
            .filter(|iv| !other.all_intervals.contains(iv))
            .cloned()
            .collect();

        for iv in to_remove {
            self.all_intervals.remove(&iv);
            self.remove_boundaries(&iv);
        }

        if self.all_intervals.is_empty() {
            self.top_node = None;
        } else {
            self.top_node = Node::from_intervals(self.all_intervals.iter().cloned().collect());
        }

        Ok(())
    }

    fn symmetric_difference(&self, py: Python, other: PyObject) -> PyResult<IntervalTree> {
        let other_set: HashSet<Interval> =
            if let Ok(tree) = other.extract::<PyRef<IntervalTree>>(py) {
                tree.all_intervals.clone()
            } else {
                let iter = other.as_ref(py).iter()?;
                let mut set = HashSet::new();
                for item in iter {
                    let iv = item?.extract::<Interval>()?;
                    set.insert(iv);
                }
                set
            };

        let mut result = IntervalTree {
            all_intervals: HashSet::new(),
            top_node: None,
            boundary_table: BTreeMap::new(),
        };

        // Elements in self but not in other
        for iv in &self.all_intervals {
            if !other_set.contains(iv) {
                result.all_intervals.insert(iv.clone());
                result.add_boundaries(iv);
            }
        }

        // Elements in other but not in self
        for iv in &other_set {
            if !self.all_intervals.contains(iv) {
                result.all_intervals.insert(iv.clone());
                result.add_boundaries(iv);
            }
        }

        result.top_node = Node::from_intervals(result.all_intervals.iter().cloned().collect());
        Ok(result)
    }

    fn symmetric_difference_update(&mut self, py: Python, other: PyObject) -> PyResult<()> {
        let mut other_set: HashSet<Interval> =
            if let Ok(tree) = other.extract::<PyRef<IntervalTree>>(py) {
                tree.all_intervals.clone()
            } else {
                let iter = other.as_ref(py).iter()?;
                let mut set = HashSet::new();
                for item in iter {
                    let iv = item?.extract::<Interval>()?;
                    set.insert(iv);
                }
                set
            };

        // Remove common elements
        let to_remove: Vec<Interval> = self
            .all_intervals
            .iter()
            .filter(|iv| other_set.contains(iv))
            .cloned()
            .collect();

        for iv in to_remove {
            self.all_intervals.remove(&iv);
            self.remove_boundaries(&iv);
            // Also remove from other_set so we don't add it back
            other_set.remove(&iv);
        }

        // Add elements from other that aren't in self
        for iv in other_set {
            if !self.all_intervals.contains(&iv) {
                self.add_boundaries(&iv);
                self.all_intervals.insert(iv);
            }
        }

        // Rebuild tree from all intervals
        if self.all_intervals.is_empty() {
            self.top_node = None;
        } else {
            self.top_node = Node::from_intervals(self.all_intervals.iter().cloned().collect());
        }

        Ok(())
    }

    fn __getitem__(&self, py: Python, index: PyObject) -> PyResult<PyObject> {
        // Try to extract as a slice first
        if let Ok(slice) = index.extract::<&PySlice>(py) {
            // Handle start value
            let start =
                if let Some(start_obj) = slice.getattr("start")?.extract::<Option<PyObject>>()? {
                    if let Ok(val) = start_obj.extract::<f64>(py) {
                        val
                    } else {
                        self.begin()
                    }
                } else {
                    self.begin()
                };

            // Handle stop value
            let stop =
                if let Some(stop_obj) = slice.getattr("stop")?.extract::<Option<PyObject>>()? {
                    if let Ok(val) = stop_obj.extract::<f64>(py) {
                        val
                    } else {
                        self.end()
                    }
                } else {
                    self.end()
                };

            return self.overlap_impl(py, start, Some(stop));
        }

        // Try to extract as a number (point query)
        if let Ok(point) = index.extract::<f64>(py) {
            return self.at(py, point);
        }

        Err(PyValueError::new_err("Index must be a number or slice"))
    }

    fn __setitem__(&mut self, py: Python, index: PyObject, value: PyObject) -> PyResult<()> {
        if let Ok(slice) = index.extract::<&PySlice>(py) {
            // Handle start value
            let start =
                if let Some(start_obj) = slice.getattr("start")?.extract::<Option<PyObject>>()? {
                    if let Ok(val) = start_obj.extract::<f64>(py) {
                        val
                    } else {
                        return Err(PyValueError::new_err("Slice start must be a number"));
                    }
                } else {
                    return Err(PyValueError::new_err("Slice start is required"));
                };

            // Handle stop value
            let stop =
                if let Some(stop_obj) = slice.getattr("stop")?.extract::<Option<PyObject>>()? {
                    if let Ok(val) = stop_obj.extract::<f64>(py) {
                        val
                    } else {
                        return Err(PyValueError::new_err("Slice stop must be a number"));
                    }
                } else {
                    return Err(PyValueError::new_err("Slice stop is required"));
                };

            self.addi(py, start, stop, Some(value))
        } else {
            Err(PyValueError::new_err("Index must be a slice"))
        }
    }

    fn __delitem__(&mut self, py: Python, point: f64) -> PyResult<()> {
        self.remove_overlap(py, point, None)
    }

    #[pyo3(signature = (begin, end=None))]
    fn remove_overlap(&mut self, py: Python, begin: f64, end: Option<f64>) -> PyResult<()> {
        let hitlist_obj = if let Some(e) = end {
            self.overlap_impl(py, begin, Some(e))?
        } else {
            self.at(py, begin)?
        };

        let hitlist = hitlist_obj.extract::<&PySet>(py)?;
        let intervals: Vec<Interval> = hitlist
            .iter()
            .map(|obj| obj.extract::<Interval>())
            .collect::<PyResult<Vec<_>>>()?;

        for iv in intervals {
            if self.all_intervals.contains(&iv) {
                if let Some(ref mut node) = self.top_node {
                    self.top_node = node.remove(&iv)?;
                }
                self.all_intervals.remove(&iv);
                self.remove_boundaries(&iv);
            }
        }
        Ok(())
    }

    fn remove_envelop(&mut self, py: Python, begin: f64, end: f64) -> PyResult<()> {
        let hitlist_obj = self.envelop(py, begin, end)?;
        let hitlist = hitlist_obj.extract::<&PySet>(py)?;
        let intervals: Vec<Interval> = hitlist
            .iter()
            .map(|obj| obj.extract::<Interval>())
            .collect::<PyResult<Vec<_>>>()?;

        for iv in intervals {
            if self.all_intervals.contains(&iv) {
                if let Some(ref mut node) = self.top_node {
                    self.top_node = node.remove(&iv)?;
                }
                self.all_intervals.remove(&iv);
                self.remove_boundaries(&iv);
            }
        }
        Ok(())
    }

    fn range(&self, py: Python) -> PyResult<Py<Interval>> {
        let iv = Interval {
            begin: self.begin(),
            end: self.end(),
            data: None,
            begin_obj: None,
            end_obj: None,
        };
        Py::new(py, iv)
    }

    #[pyo3(signature = (data_reducer=None, data_initializer=None, strict=true))]
    fn merge_overlaps(
        &mut self,
        py: Python,
        data_reducer: Option<PyObject>,
        data_initializer: Option<PyObject>,
        strict: bool,
    ) -> PyResult<()> {
        if self.is_empty() {
            return Ok(());
        }

        let mut sorted_intervals: Vec<_> = self.all_intervals.iter().cloned().collect();
        sorted_intervals.sort();

        let mut merged: Vec<Interval> = Vec::new();

        for higher in sorted_intervals {
            if let Some(lower) = merged.last_mut() {
                let should_merge = if strict {
                    higher.begin < lower.end
                } else {
                    higher.begin <= lower.end
                };

                if should_merge {
                    let upper_bound = lower.end.max(higher.end);
                    let new_data = if let Some(ref reducer) = data_reducer {
                        let current = lower.data.clone().unwrap_or_else(|| py.None());
                        Some(reducer.call1(
                            py,
                            (current, higher.data.clone().unwrap_or_else(|| py.None())),
                        )?)
                    } else {
                        None
                    };
                    *lower = Interval {
                        begin: lower.begin,
                        end: upper_bound,
                        data: new_data,
                        begin_obj: None,
                        end_obj: None,
                    };
                } else {
                    // Start new series
                    if let Some(ref initializer) = data_initializer {
                        let new_data = if let Some(ref reducer) = data_reducer {
                            Some(reducer.call1(
                                py,
                                (
                                    initializer.clone_ref(py),
                                    higher.data.clone().unwrap_or_else(|| py.None()),
                                ),
                            )?)
                        } else {
                            Some(initializer.clone_ref(py))
                        };
                        merged.push(Interval {
                            begin: higher.begin,
                            end: higher.end,
                            data: new_data,
                            begin_obj: None,
                            end_obj: None,
                        });
                    } else {
                        merged.push(higher.clone());
                    }
                }
            } else {
                // First interval
                if let Some(ref initializer) = data_initializer {
                    let new_data = if let Some(ref reducer) = data_reducer {
                        Some(reducer.call1(
                            py,
                            (
                                initializer.clone_ref(py),
                                higher.data.clone().unwrap_or_else(|| py.None()),
                            ),
                        )?)
                    } else {
                        Some(initializer.clone_ref(py))
                    };
                    merged.push(Interval {
                        begin: higher.begin,
                        end: higher.end,
                        data: new_data,
                        begin_obj: None,
                        end_obj: None,
                    });
                } else {
                    merged.push(higher.clone());
                }
            }
        }

        // Reinitialize tree with merged intervals
        self.all_intervals.clear();
        self.boundary_table.clear();
        self.top_node = None;

        for iv in merged {
            self.all_intervals.insert(iv.clone());
            self.add_boundaries(&iv);
        }
        self.top_node = Node::from_intervals(self.all_intervals.iter().cloned().collect());

        Ok(())
    }

    #[pyo3(signature = (data_reducer=None, data_initializer=None))]
    fn merge_equals(
        &mut self,
        py: Python,
        data_reducer: Option<PyObject>,
        data_initializer: Option<PyObject>,
    ) -> PyResult<()> {
        if self.is_empty() {
            return Ok(());
        }

        let mut sorted_intervals: Vec<_> = self.all_intervals.iter().cloned().collect();
        sorted_intervals.sort();

        let mut merged: Vec<Interval> = Vec::new();

        for higher in sorted_intervals {
            if let Some(lower) = merged.last_mut() {
                if higher.begin == lower.begin && higher.end == lower.end {
                    // Should merge
                    let new_data = if let Some(ref reducer) = data_reducer {
                        let current = lower.data.clone().unwrap_or_else(|| py.None());
                        Some(reducer.call1(
                            py,
                            (current, higher.data.clone().unwrap_or_else(|| py.None())),
                        )?)
                    } else {
                        None
                    };
                    *lower = Interval {
                        begin: lower.begin,
                        end: lower.end,
                        data: new_data,
                        begin_obj: None,
                        end_obj: None,
                    };
                } else {
                    // Start new series
                    if let Some(ref initializer) = data_initializer {
                        let new_data = if let Some(ref reducer) = data_reducer {
                            Some(reducer.call1(
                                py,
                                (
                                    initializer.clone_ref(py),
                                    higher.data.clone().unwrap_or_else(|| py.None()),
                                ),
                            )?)
                        } else {
                            Some(initializer.clone_ref(py))
                        };
                        merged.push(Interval {
                            begin: higher.begin,
                            end: higher.end,
                            data: new_data,
                            begin_obj: None,
                            end_obj: None,
                        });
                    } else {
                        merged.push(higher.clone());
                    }
                }
            } else {
                // First interval
                if let Some(ref initializer) = data_initializer {
                    let new_data = if let Some(ref reducer) = data_reducer {
                        Some(reducer.call1(
                            py,
                            (
                                initializer.clone_ref(py),
                                higher.data.clone().unwrap_or_else(|| py.None()),
                            ),
                        )?)
                    } else {
                        Some(initializer.clone_ref(py))
                    };
                    merged.push(Interval {
                        begin: higher.begin,
                        end: higher.end,
                        data: new_data,
                        begin_obj: None,
                        end_obj: None,
                    });
                } else {
                    merged.push(higher.clone());
                }
            }
        }

        // Reinitialize tree with merged intervals
        self.all_intervals.clear();
        self.boundary_table.clear();
        self.top_node = None;

        for iv in merged {
            self.all_intervals.insert(iv.clone());
            self.add_boundaries(&iv);
        }
        self.top_node = Node::from_intervals(self.all_intervals.iter().cloned().collect());

        Ok(())
    }

    #[pyo3(signature = (data_reducer=None, data_initializer=None, distance=1, strict=true))]
    fn merge_neighbors(
        &mut self,
        py: Python,
        data_reducer: Option<PyObject>,
        data_initializer: Option<PyObject>,
        distance: usize,
        strict: bool,
    ) -> PyResult<()> {
        if self.is_empty() {
            return Ok(());
        }

        let mut sorted_intervals: Vec<_> = self.all_intervals.iter().cloned().collect();
        sorted_intervals.sort();

        let mut merged: Vec<Interval> = Vec::new();

        for higher in sorted_intervals {
            if let Some(lower) = merged.last_mut() {
                let margin = higher.begin - lower.end;

                if margin <= distance as f64 {
                    if strict && margin < 0.0 {
                        // Overlapping in strict mode - start new series
                        if let Some(ref initializer) = data_initializer {
                            let new_data = if let Some(ref reducer) = data_reducer {
                                Some(reducer.call1(
                                    py,
                                    (
                                        initializer.clone_ref(py),
                                        higher.data.clone().unwrap_or_else(|| py.None()),
                                    ),
                                )?)
                            } else {
                                Some(initializer.clone_ref(py))
                            };
                            merged.push(Interval {
                                begin: higher.begin,
                                end: higher.end,
                                data: new_data,
                                begin_obj: None,
                                end_obj: None,
                            });
                        } else {
                            merged.push(higher.clone());
                        }
                    } else {
                        // Should merge
                        let upper_bound = lower.end.max(higher.end);
                        let new_data = if let Some(ref reducer) = data_reducer {
                            let current = lower.data.clone().unwrap_or_else(|| py.None());
                            Some(reducer.call1(
                                py,
                                (current, higher.data.clone().unwrap_or_else(|| py.None())),
                            )?)
                        } else {
                            None
                        };
                        *lower = Interval {
                            begin: lower.begin,
                            end: upper_bound,
                            data: new_data,
                            begin_obj: None,
                            end_obj: None,
                        };
                    }
                } else {
                    // Start new series
                    if let Some(ref initializer) = data_initializer {
                        let new_data = if let Some(ref reducer) = data_reducer {
                            Some(reducer.call1(
                                py,
                                (
                                    initializer.clone_ref(py),
                                    higher.data.clone().unwrap_or_else(|| py.None()),
                                ),
                            )?)
                        } else {
                            Some(initializer.clone_ref(py))
                        };
                        merged.push(Interval {
                            begin: higher.begin,
                            end: higher.end,
                            data: new_data,
                            begin_obj: None,
                            end_obj: None,
                        });
                    } else {
                        merged.push(higher.clone());
                    }
                }
            } else {
                // First interval
                if let Some(ref initializer) = data_initializer {
                    let new_data = if let Some(ref reducer) = data_reducer {
                        Some(reducer.call1(
                            py,
                            (
                                initializer.clone_ref(py),
                                higher.data.clone().unwrap_or_else(|| py.None()),
                            ),
                        )?)
                    } else {
                        Some(initializer.clone_ref(py))
                    };
                    merged.push(Interval {
                        begin: higher.begin,
                        end: higher.end,
                        data: new_data,
                        begin_obj: None,
                        end_obj: None,
                    });
                } else {
                    merged.push(higher.clone());
                }
            }
        }

        // Reinitialize tree with merged intervals
        self.all_intervals.clear();
        self.boundary_table.clear();
        self.top_node = None;

        for iv in merged {
            self.all_intervals.insert(iv.clone());
            self.add_boundaries(&iv);
        }
        self.top_node = Node::from_intervals(self.all_intervals.iter().cloned().collect());

        Ok(())
    }

    #[pyo3(signature = (begin, end, datafunc=None))]
    fn chop(
        &mut self,
        py: Python,
        begin: f64,
        end: f64,
        datafunc: Option<PyObject>,
    ) -> PyResult<()> {
        let mut insertions: Vec<Interval> = Vec::new();

        let begin_hits_obj = self.at(py, begin)?;
        let begin_hits_set = begin_hits_obj.extract::<&PySet>(py)?;
        let begin_hits: Vec<Interval> = begin_hits_set
            .iter()
            .map(|obj| obj.extract::<Interval>())
            .collect::<PyResult<Vec<_>>>()?
            .into_iter()
            .filter(|iv| iv.begin < begin)
            .collect();

        let end_hits_obj = self.at(py, end)?;
        let end_hits_set = end_hits_obj.extract::<&PySet>(py)?;
        let end_hits: Vec<Interval> = end_hits_set
            .iter()
            .map(|obj| obj.extract::<Interval>())
            .collect::<PyResult<Vec<_>>>()?
            .into_iter()
            .filter(|iv| iv.end > end)
            .collect();

        if let Some(ref func) = datafunc {
            for iv in &begin_hits {
                let new_data = func.call1(py, (Py::new(py, iv.clone())?, true))?;
                insertions.push(Interval {
                    begin: iv.begin,
                    end: begin,
                    data: Some(new_data),
                    begin_obj: None,
                    end_obj: None,
                });
            }
            for iv in &end_hits {
                let new_data = func.call1(py, (Py::new(py, iv.clone())?, false))?;
                insertions.push(Interval {
                    begin: end,
                    end: iv.end,
                    data: Some(new_data),
                    begin_obj: None,
                    end_obj: None,
                });
            }
        } else {
            for iv in &begin_hits {
                insertions.push(Interval {
                    begin: iv.begin,
                    end: begin,
                    data: iv.data.clone(),
                    begin_obj: None,
                    end_obj: None,
                });
            }
            for iv in &end_hits {
                insertions.push(Interval {
                    begin: end,
                    end: iv.end,
                    data: iv.data.clone(),
                    begin_obj: None,
                    end_obj: None,
                });
            }
        }

        self.remove_envelop(py, begin, end)?;

        for iv in begin_hits {
            if self.all_intervals.contains(&iv) {
                if let Some(ref mut node) = self.top_node {
                    self.top_node = node.remove(&iv)?;
                }
                self.all_intervals.remove(&iv);
                self.remove_boundaries(&iv);
            }
        }

        for iv in end_hits {
            if self.all_intervals.contains(&iv) {
                if let Some(ref mut node) = self.top_node {
                    self.top_node = node.remove(&iv)?;
                }
                self.all_intervals.remove(&iv);
                self.remove_boundaries(&iv);
            }
        }

        for iv in insertions {
            if self.top_node.is_none() {
                self.top_node = Some(Node::from_interval(iv.clone()));
            } else if let Some(ref mut node) = self.top_node {
                node.insert(iv.clone());
            }
            self.add_boundaries(&iv);
            self.all_intervals.insert(iv);
        }

        Ok(())
    }

    #[pyo3(signature = (point, datafunc=None))]
    fn slice(&mut self, py: Python, point: f64, datafunc: Option<PyObject>) -> PyResult<()> {
        let hitlist_obj = self.at(py, point)?;
        let hitlist_set = hitlist_obj.extract::<&PySet>(py)?;
        let hitlist: Vec<Interval> = hitlist_set
            .iter()
            .map(|obj| obj.extract::<Interval>())
            .collect::<PyResult<Vec<_>>>()?
            .into_iter()
            .filter(|iv| iv.begin < point)
            .collect();

        let mut insertions: Vec<Interval> = Vec::new();

        if let Some(ref func) = datafunc {
            for iv in &hitlist {
                let data_lower = func.call1(py, (Py::new(py, iv.clone())?, true))?;
                insertions.push(Interval {
                    begin: iv.begin,
                    end: point,
                    data: Some(data_lower),
                    begin_obj: None,
                    end_obj: None,
                });

                let data_upper = func.call1(py, (Py::new(py, iv.clone())?, false))?;
                insertions.push(Interval {
                    begin: point,
                    end: iv.end,
                    data: Some(data_upper),
                    begin_obj: None,
                    end_obj: None,
                });
            }
        } else {
            for iv in &hitlist {
                insertions.push(Interval {
                    begin: iv.begin,
                    end: point,
                    data: iv.data.clone(),
                    begin_obj: None,
                    end_obj: None,
                });
                insertions.push(Interval {
                    begin: point,
                    end: iv.end,
                    data: iv.data.clone(),
                    begin_obj: None,
                    end_obj: None,
                });
            }
        }

        // Remove old intervals
        for iv in hitlist {
            if self.all_intervals.contains(&iv) {
                if let Some(ref mut node) = self.top_node {
                    self.top_node = node.remove(&iv)?;
                }
                self.all_intervals.remove(&iv);
                self.remove_boundaries(&iv);
            }
        }

        // Insert new intervals
        for iv in insertions {
            if self.top_node.is_none() {
                self.top_node = Some(Node::from_interval(iv.clone()));
            } else if let Some(ref mut node) = self.top_node {
                node.insert(iv.clone());
            }
            self.add_boundaries(&iv);
            self.all_intervals.insert(iv);
        }

        Ok(())
    }

    fn split_overlaps(&mut self) -> PyResult<()> {
        if self.is_empty() {
            return Ok(());
        }

        if self.boundary_table.len() == 2 {
            return Ok(());
        }

        let bounds: Vec<f64> = self.boundary_table.keys().map(|k| k.0).collect();
        let mut new_ivs: HashSet<Interval> = HashSet::new();

        for i in 0..bounds.len() - 1 {
            let lbound = bounds[i];
            let ubound = bounds[i + 1];

            // Find all intervals that contain lbound
            if let Some(ref node) = self.top_node {
                let overlapping = node.search_point(lbound);
                for iv in overlapping {
                    new_ivs.insert(Interval {
                        begin: lbound,
                        end: ubound,
                        data: iv.data.clone(),
                        begin_obj: None,
                        end_obj: None,
                    });
                }
            }
        }

        // Reinitialize tree with new intervals
        self.all_intervals.clear();
        self.boundary_table.clear();
        self.top_node = None;

        for iv in new_ivs {
            self.all_intervals.insert(iv.clone());
            self.add_boundaries(&iv);
        }
        self.top_node = Node::from_intervals(self.all_intervals.iter().cloned().collect());

        Ok(())
    }

    fn __reduce__(&self, py: Python) -> PyResult<PyObject> {
        let mut sorted: Vec<_> = self.all_intervals.iter().collect();
        sorted.sort();

        let tuple_list = PyList::empty(py);
        for iv in sorted {
            tuple_list.append(Py::new(py, iv.clone())?)?;
        }

        let intervaltree_class: &PyAny = py.get_type::<IntervalTree>();
        let args: &PyAny = PyTuple::new(py, &[tuple_list]);

        Ok(PyTuple::new(py, &[intervaltree_class, args]).into())
    }
}

impl IntervalTree {
    fn add_boundaries(&mut self, interval: &Interval) {
        *self
            .boundary_table
            .entry(OrderedFloat(interval.begin))
            .or_insert(0) += 1;
        *self
            .boundary_table
            .entry(OrderedFloat(interval.end))
            .or_insert(0) += 1;
    }

    fn remove_boundaries(&mut self, interval: &Interval) {
        if let Some(count) = self.boundary_table.get_mut(&OrderedFloat(interval.begin)) {
            if *count == 1 {
                self.boundary_table.remove(&OrderedFloat(interval.begin));
            } else {
                *count -= 1;
            }
        }

        if let Some(count) = self.boundary_table.get_mut(&OrderedFloat(interval.end)) {
            if *count == 1 {
                self.boundary_table.remove(&OrderedFloat(interval.end));
            } else {
                *count -= 1;
            }
        }
    }
}
