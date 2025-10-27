use pyo3::prelude::*;

pub mod interval;
pub mod intervaltree;
pub mod node;

/// A Python module implemented in Rust.
#[pymodule]
#[pyo3(name = "intervaltree")]
fn intervaltree_rust(_py: Python, m: &PyModule) -> PyResult<()> {
    m.add_class::<interval::Interval>()?;
    m.add_class::<intervaltree::IntervalTree>()?;
    m.add_class::<node::Node>()?;
    Ok(())
}
