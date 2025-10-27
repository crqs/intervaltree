// filepath: src/interval.rs

use pyo3::prelude::*;
use pyo3::types::PyTuple;
use std::fmt;
use std::hash::{Hash, Hasher};

#[pyclass(name = "Interval", module = "intervaltree")]
#[derive(Clone)]
pub struct Interval {
    pub begin: f64,
    pub end: f64,
    pub begin_obj: Option<PyObject>,
    pub end_obj: Option<PyObject>,
    pub data: Option<PyObject>,
}

impl Interval {
    pub fn new(begin: f64, end: f64) -> Self {
        Interval {
            begin,
            end,
            begin_obj: None,
            end_obj: None,
            data: None,
        }
    }

    pub fn with_data(begin: f64, end: f64, data: Option<PyObject>) -> Self {
        Interval {
            begin,
            end,
            begin_obj: None,
            end_obj: None,
            data,
        }
    }

    fn f64_to_py_number(py: Python, val: f64) -> PyObject {
        // Return int if it's a whole number, float otherwise
        if val.fract() == 0.0 && val.is_finite() {
            (val as i64).into_py(py)
        } else {
            val.into_py(py)
        }
    }

    pub fn contains_point(&self, p: f64) -> bool {
        self.begin <= p && p < self.end
    }

    pub fn overlaps(&self, other: &Interval) -> bool {
        self.overlaps_range(other.begin, other.end)
    }

    pub fn overlaps_range(&self, begin: f64, end: f64) -> bool {
        self.begin < end && begin < self.end
    }

    pub fn is_null(&self) -> bool {
        self.begin >= self.end
    }

    fn raise_if_null(&self) -> PyResult<()> {
        if self.is_null() {
            Err(pyo3::exceptions::PyValueError::new_err("Null Interval"))
        } else {
            Ok(())
        }
    }

    fn data_eq(&self, py: Python, other_data: &Option<PyObject>) -> PyResult<bool> {
        match (&self.data, other_data) {
            (None, None) => Ok(true),
            (Some(a), Some(b)) => {
                let result = a.as_ref(py).eq(b.as_ref(py))?;
                Ok(result)
            }
            _ => Ok(false),
        }
    }

    fn cmp_interval(&self, other: &Interval) -> i32 {
        if self.begin < other.begin {
            -1
        } else if self.begin > other.begin {
            1
        } else if self.end < other.end {
            -1
        } else if self.end > other.end {
            1
        } else {
            0
        }
    }
}

#[allow(non_local_definitions)]
#[pymethods]
impl Interval {
    #[new]
    #[pyo3(signature = (begin, end, data=None))]
    fn py_new(
        py: Python,
        begin: PyObject,
        end: PyObject,
        data: Option<PyObject>,
    ) -> PyResult<Self> {
        // Try to extract as f64
        let begin_f64 = begin.extract::<f64>(py).unwrap_or(0.0);
        let end_f64 = end.extract::<f64>(py).unwrap_or(0.0);

        // If data is Some(None), convert to None
        let data = data.and_then(|d| if d.is_none(py) { None } else { Some(d) });

        Ok(Interval {
            begin: begin_f64,
            end: end_f64,
            begin_obj: Some(begin),
            end_obj: Some(end),
            data,
        })
    }

    #[pyo3(name = "contains_point")]
    fn py_contains_point(&self, p: f64) -> bool {
        self.begin <= p && p < self.end
    }

    #[getter]
    fn begin(&self, py: Python) -> PyObject {
        if let Some(ref obj) = self.begin_obj {
            obj.clone()
        } else {
            Self::f64_to_py_number(py, self.begin)
        }
    }

    #[getter]
    fn end(&self, py: Python) -> PyObject {
        if let Some(ref obj) = self.end_obj {
            obj.clone()
        } else {
            Self::f64_to_py_number(py, self.end)
        }
    }

    #[getter]
    fn data(&self) -> Option<PyObject> {
        self.data.clone()
    }

    #[pyo3(name = "is_null")]
    fn py_is_null(&self) -> bool {
        self.begin >= self.end
    }

    #[pyo3(name = "length")]
    fn py_length(&self) -> f64 {
        if self.begin >= self.end {
            return 0.0;
        }
        self.end - self.begin
    }

    pub fn copy(&self) -> Self {
        self.clone()
    }

    fn __len__(&self) -> usize {
        // Interval acts like a 3-tuple (begin, end, data)
        3
    }

    #[pyo3(name = "overlaps")]
    #[pyo3(signature = (begin, end=None))]
    fn py_overlaps_method(
        &self,
        py: Python,
        begin: PyObject,
        end: Option<PyObject>,
    ) -> PyResult<bool> {
        if let Some(end_val) = end {
            let begin_int: f64 = begin.extract(py)?;
            let end_int: f64 = end_val.extract(py)?;
            Ok(self.overlaps_range(begin_int, end_int))
        } else {
            // Try to extract as Interval
            if let Ok(interval) = begin.extract::<PyRef<Interval>>(py) {
                Ok(self.overlaps_range(interval.begin, interval.end))
            } else {
                // Try as point
                let point: f64 = begin.extract(py)?;
                Ok(self.begin <= point && point < self.end)
            }
        }
    }

    fn overlap_size(&self, py: Python, begin: PyObject, end: Option<PyObject>) -> PyResult<f64> {
        if let Some(end_val) = end {
            let begin_int: f64 = begin.extract(py)?;
            let end_int: f64 = end_val.extract(py)?;
            Ok(self.overlap_size_range(begin_int, end_int))
        } else if let Ok(interval) = begin.extract::<PyRef<Interval>>(py) {
            Ok(self.overlap_size_interval(&interval))
        } else {
            Ok(0.0)
        }
    }

    fn range_matches(&self, other: &Interval) -> bool {
        self.begin == other.begin && self.end == other.end
    }

    pub fn contains_interval(&self, other: &Interval) -> bool {
        self.begin <= other.begin && self.end >= other.end
    }

    fn distance_to(&self, py: Python, other: PyObject) -> PyResult<f64> {
        if let Ok(interval) = other.extract::<PyRef<Interval>>(py) {
            Ok(self.distance_to_interval(&interval))
        } else {
            let point: f64 = other.extract(py)?;
            Ok(self.distance_to_point(point))
        }
    }

    fn overlap_size_range(&self, begin: f64, end: f64) -> f64 {
        f64::max(0.0, f64::min(self.end, end) - f64::max(self.begin, begin))
    }

    fn overlap_size_interval(&self, other: &Interval) -> f64 {
        self.overlap_size_range(other.begin, other.end)
    }

    fn distance_to_interval(&self, other: &Interval) -> f64 {
        if self.end <= other.begin {
            other.begin - self.end
        } else if other.end <= self.begin {
            self.begin - other.end
        } else {
            0.0
        }
    }

    fn distance_to_point(&self, point: f64) -> f64 {
        if point < self.begin {
            self.begin - point
        } else if point >= self.end {
            point - self.end
        } else {
            0.0
        }
    }

    fn lt(&self, py: Python, other: PyObject) -> PyResult<bool> {
        if let Ok(other_iv) = other.extract::<PyRef<Interval>>(py) {
            self.raise_if_null()?;
            other_iv.raise_if_null()?;
            Ok(self.end <= other_iv.begin)
        } else if let Ok(point) = other.extract::<f64>(py) {
            self.raise_if_null()?;
            Ok(self.end <= point)
        } else {
            Ok(false)
        }
    }

    fn le(&self, py: Python, other: PyObject) -> PyResult<bool> {
        if let Ok(other_iv) = other.extract::<PyRef<Interval>>(py) {
            self.raise_if_null()?;
            other_iv.raise_if_null()?;
            Ok(self.end <= other_iv.end)
        } else if let Ok(point) = other.extract::<f64>(py) {
            self.raise_if_null()?;
            Ok(self.end <= point)
        } else {
            Ok(false)
        }
    }

    fn gt(&self, py: Python, other: PyObject) -> PyResult<bool> {
        if let Ok(other_iv) = other.extract::<PyRef<Interval>>(py) {
            self.raise_if_null()?;
            other_iv.raise_if_null()?;
            Ok(self.begin >= other_iv.end)
        } else if let Ok(point) = other.extract::<f64>(py) {
            self.raise_if_null()?;
            Ok(point < self.begin)
        } else {
            Ok(false)
        }
    }

    fn ge(&self, py: Python, other: PyObject) -> PyResult<bool> {
        if let Ok(other_iv) = other.extract::<PyRef<Interval>>(py) {
            self.raise_if_null()?;
            other_iv.raise_if_null()?;
            Ok(self.begin >= other_iv.begin)
        } else if let Ok(point) = other.extract::<f64>(py) {
            self.raise_if_null()?;
            Ok(self.begin >= point)
        } else {
            Ok(false)
        }
    }

    fn __hash__(&self) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        self.begin.to_bits().hash(&mut hasher);
        self.end.to_bits().hash(&mut hasher);
        hasher.finish()
    }

    fn __eq__(&self, py: Python, other: PyObject) -> PyResult<bool> {
        if let Ok(other_iv) = other.extract::<PyRef<Interval>>(py) {
            Ok(self.begin == other_iv.begin
                && self.end == other_iv.end
                && self.data_eq(py, &other_iv.data)?)
        } else {
            Ok(false)
        }
    }

    fn __lt__(&self, py: Python, other: PyObject) -> PyResult<bool> {
        if let Ok(other_iv) = other.extract::<PyRef<Interval>>(py) {
            Ok(self.cmp_interval(&other_iv) < 0)
        } else if let Ok(point) = other.extract::<f64>(py) {
            // For sorting: iv < point is True if point is inside or after the interval
            self.raise_if_null()?;
            Ok(self.begin < point)
        } else {
            Ok(false)
        }
    }

    fn __gt__(&self, py: Python, other: PyObject) -> PyResult<bool> {
        if let Ok(other_iv) = other.extract::<PyRef<Interval>>(py) {
            Ok(self.cmp_interval(&other_iv) > 0)
        } else if let Ok(point) = other.extract::<f64>(py) {
            // iv > point means point < iv.begin
            self.raise_if_null()?;
            // Special case for sorting: when point == self.begin, return true
            Ok(point <= self.begin)
        } else {
            Ok(false)
        }
    }

    pub fn __repr__(&self, py: Python) -> String {
        let begin_repr = if let Some(ref obj) = self.begin_obj {
            obj.as_ref(py).repr().unwrap().to_string()
        } else {
            Self::f64_to_py_number(py, self.begin)
                .as_ref(py)
                .repr()
                .unwrap()
                .to_string()
        };

        let end_repr = if let Some(ref obj) = self.end_obj {
            obj.as_ref(py).repr().unwrap().to_string()
        } else {
            Self::f64_to_py_number(py, self.end)
                .as_ref(py)
                .repr()
                .unwrap()
                .to_string()
        };

        if let Some(ref data) = self.data {
            let data_repr = data.as_ref(py).repr().unwrap().to_string();
            format!("Interval({}, {}, {})", begin_repr, end_repr, data_repr)
        } else {
            format!("Interval({}, {})", begin_repr, end_repr)
        }
    }

    fn __str__(&self, py: Python) -> String {
        self.__repr__(py)
    }

    fn __reduce__(&self, py: Python) -> PyResult<(PyObject, PyObject)> {
        let cls = py.get_type::<Interval>();
        let begin_val = if let Some(ref obj) = self.begin_obj {
            obj.clone()
        } else {
            Self::f64_to_py_number(py, self.begin)
        };
        let end_val = if let Some(ref obj) = self.end_obj {
            obj.clone()
        } else {
            Self::f64_to_py_number(py, self.end)
        };

        let args = if let Some(ref data) = self.data {
            PyTuple::new(py, &[begin_val.clone(), end_val.clone(), data.clone()])
        } else {
            PyTuple::new(py, &[begin_val, end_val])
        };
        Ok((cls.into(), args.into()))
    }

    fn _get_fields(&self, py: Python) -> PyObject {
        let begin_val = if let Some(ref obj) = self.begin_obj {
            obj.clone()
        } else {
            Self::f64_to_py_number(py, self.begin)
        };
        let end_val = if let Some(ref obj) = self.end_obj {
            obj.clone()
        } else {
            Self::f64_to_py_number(py, self.end)
        };

        if let Some(ref data) = self.data {
            PyTuple::new(py, &[begin_val, end_val, data.clone()]).into()
        } else {
            PyTuple::new(py, &[begin_val, end_val]).into()
        }
    }

    fn __getitem__(&self, py: Python, index: PyObject) -> PyResult<PyObject> {
        let begin_val = if let Some(ref obj) = self.begin_obj {
            obj.clone()
        } else {
            Self::f64_to_py_number(py, self.begin)
        };
        let end_val = if let Some(ref obj) = self.end_obj {
            obj.clone()
        } else {
            Self::f64_to_py_number(py, self.end)
        };

        // Check if it's a slice
        if let Ok(slice) = index.downcast::<pyo3::types::PySlice>(py) {
            let indices = slice.indices(3)?;
            let mut result = Vec::new();

            for i in indices.start..indices.stop {
                if (0..3).contains(&i) {
                    match i {
                        0 => result.push(begin_val.clone()),
                        1 => result.push(end_val.clone()),
                        2 => {
                            if let Some(ref data) = self.data {
                                result.push(data.clone());
                            } else {
                                result.push(py.None());
                            }
                        }
                        _ => {}
                    }
                }
            }

            Ok(pyo3::types::PyTuple::new(py, result).into())
        } else {
            // Regular integer index
            let idx: isize = index.extract(py)?;
            let normalized_idx = if idx < 0 {
                (3 + idx) as usize
            } else {
                idx as usize
            };

            match normalized_idx {
                0 => Ok(begin_val),
                1 => Ok(end_val),
                2 => {
                    if let Some(ref data) = self.data {
                        Ok(data.clone())
                    } else {
                        Ok(py.None())
                    }
                }
                _ => Err(pyo3::exceptions::PyIndexError::new_err(
                    "index out of range",
                )),
            }
        }
    }
}

impl Hash for Interval {
    fn hash<H: Hasher>(&self, state: &mut H) {
        // Hash depends on begin, end, and data (like Python namedtuple)
        self.begin.to_bits().hash(state);
        self.end.to_bits().hash(state);
        // For data, we need to hash it via Python
        // We use a simple approach: if data exists, get its Python hash
        if let Some(ref data) = self.data {
            // Get Python hash - this is a bit tricky in Rust without GIL
            // For now, we'll use the pointer address as a proxy
            // This isn't perfect but maintains set behavior
            Python::with_gil(|py| {
                if let Ok(hash) = data.as_ref(py).hash() {
                    hash.hash(state);
                }
            });
        }
    }
}

impl PartialEq for Interval {
    fn eq(&self, other: &Self) -> bool {
        // Equality must match Python namedtuple behavior - all fields matter
        if self.begin != other.begin || self.end != other.end {
            return false;
        }

        // Compare data fields
        match (&self.data, &other.data) {
            (None, None) => true,
            (Some(a), Some(b)) => {
                Python::with_gil(|py| a.as_ref(py).eq(b.as_ref(py)).unwrap_or(false))
            }
            _ => false,
        }
    }
}

impl Eq for Interval {}

impl fmt::Debug for Interval {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let data_str = if self.data.is_some() {
            "Some(...)"
        } else {
            "None"
        };

        write!(
            f,
            "Interval {{ begin: {}, end: {}, data: {} }}",
            self.begin, self.end, data_str
        )
    }
}

impl fmt::Display for Interval {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl PartialOrd for Interval {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        match self.begin.partial_cmp(&other.begin) {
            Some(std::cmp::Ordering::Equal) => {
                match self.end.partial_cmp(&other.end) {
                    Some(std::cmp::Ordering::Equal) => {
                        // For stable sorting, also compare data
                        // We need to compare via Python
                        Python::with_gil(|py| {
                            match (&self.data, &other.data) {
                                (None, None) => Some(std::cmp::Ordering::Equal),
                                (None, Some(_)) => Some(std::cmp::Ordering::Less),
                                (Some(_), None) => Some(std::cmp::Ordering::Greater),
                                (Some(a), Some(b)) => {
                                    // Try to compare via Python's __lt__
                                    let a_ref = a.as_ref(py);
                                    let b_ref = b.as_ref(py);

                                    if let Ok(is_lt) = a_ref.lt(b_ref) {
                                        if is_lt {
                                            return Some(std::cmp::Ordering::Less);
                                        }
                                    }

                                    if let Ok(is_gt) = a_ref.gt(b_ref) {
                                        if is_gt {
                                            return Some(std::cmp::Ordering::Greater);
                                        }
                                    }

                                    Some(std::cmp::Ordering::Equal)
                                }
                            }
                        })
                    }
                    other => other,
                }
            }
            other => other,
        }
    }
}

impl Ord for Interval {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match self.begin.partial_cmp(&other.begin) {
            Some(std::cmp::Ordering::Equal) => {
                match self.end.partial_cmp(&other.end) {
                    Some(std::cmp::Ordering::Equal) => {
                        // For stable sorting, also compare data
                        Python::with_gil(|py| match (&self.data, &other.data) {
                            (None, None) => std::cmp::Ordering::Equal,
                            (None, Some(_)) => std::cmp::Ordering::Less,
                            (Some(_), None) => std::cmp::Ordering::Greater,
                            (Some(a), Some(b)) => {
                                let a_ref = a.as_ref(py);
                                let b_ref = b.as_ref(py);

                                if let Ok(is_lt) = a_ref.lt(b_ref) {
                                    if is_lt {
                                        return std::cmp::Ordering::Less;
                                    }
                                }

                                if let Ok(is_gt) = a_ref.gt(b_ref) {
                                    if is_gt {
                                        return std::cmp::Ordering::Greater;
                                    }
                                }

                                std::cmp::Ordering::Equal
                            }
                        })
                    }
                    Some(ordering) => ordering,
                    None => std::cmp::Ordering::Equal,
                }
            }
            Some(ordering) => ordering,
            None => std::cmp::Ordering::Equal,
        }
    }
}
