// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Expose a Rust angular interval to Python with PyO3. Rust fields keep their
//! degree type. Python reads and writes plain floats in the field's declared unit.
//!
//! Requires `pyo3` (Rust 1.83 or newer), a Python interpreter and its linkable library.
//!
//! ```sh
//! cargo run -p qtty --example 18_python_integration --features pyo3
//! ```

use pyo3::prelude::*;
use qtty::Degree;

#[pyclass]
pub struct DegreeRange {
    #[pyo3(get, set)]
    pub min: Degree,
    #[pyo3(get, set)]
    pub max: Degree,
}

#[pymethods]
impl DegreeRange {
    #[new]
    fn new(min: f64, max: f64) -> Self {
        Self {
            min: Degree::new(min),
            max: Degree::new(max),
        }
    }

    fn span(&self) -> f64 {
        (self.max - self.min).value()
    }
}

/// A minimal pyo3 module initializer to export `DegreeRange` when building as a Python extension.
#[pymodule]
fn qtty_examples(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<DegreeRange>()?;
    Ok(())
}

fn main() -> PyResult<()> {
    Python::attach(|py| {
        let obj = Py::new(py, DegreeRange::new(0.0, 180.0))?;
        let range = obj.bind(py);
        range.setattr("min", 30.0)?;
        let span: f64 = range.call_method0("span")?.extract()?;

        assert!((span - 150.0).abs() < 1e-12);
        assert!(range.setattr("min", "30 degrees").is_err());
        let minimum: f64 = range.getattr("min")?.extract()?;
        assert!((minimum - 30.0).abs() < 1e-12);
        println!("Span reported by Python: {span}°");
        Ok(())
    })
}
