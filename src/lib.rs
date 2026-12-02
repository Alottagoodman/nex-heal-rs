//! PyO3 Native Module & C-ABI Exports for nex_heal_rs.
//! Provides zero-overhead Python extension bindings for sub-millisecond agent execution.

#![allow(dead_code)]

mod client;
mod morphism;
mod proxy;
mod storage;
mod topology;

use pyo3::exceptions::{PyKeyError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyString};
use serde_json::Value;
use std::path::PathBuf;

use crate::proxy::TolerantEntityProxy;
use crate::topology::compute_topology_fingerprint as rs_fingerprint;

#[pyclass(name = "TolerantEntityProxy")]
pub struct PyTolerantEntityProxy {
    inner: TolerantEntityProxy,
}

#[pymethods]
impl PyTolerantEntityProxy {
    pub fn __getitem__(&self, py: Python<'_>, key: String) -> PyResult<PyObject> {
        let result = py.allow_threads(|| self.inner.get(&key));
        match result {
            Ok(val) => pythonize_json_value(py, &val),
            Err(err) => Err(PyKeyError::new_err(err.to_string())),
        }
    }

    #[pyo3(signature = (key, default=None))]
    pub fn get(&self, py: Python<'_>, key: String, default: Option<PyObject>) -> PyResult<PyObject> {
        let result = py.allow_threads(|| self.inner.get(&key));
        match result {
            Ok(val) => pythonize_json_value(py, &val),
            Err(_) => Ok(default.unwrap_or_else(|| py.None())),
        }
    }

    pub fn __repr__(&self) -> String {
        "<TolerantEntityProxy (Rust Engine: Active)>".to_string()
    }
}

fn pythonize_json_value(py: Python<'_>, val: &Value) -> PyResult<PyObject> {
    match val {
        Value::Null => Ok(py.None()),
        Value::Bool(b) => Ok(b.to_object(py)),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Ok(i.to_object(py))
            } else if let Some(f) = n.as_f64() {
                Ok(f.to_object(py))
            } else {
                Err(PyValueError::new_err("Invalid numeric scalar"))
            }
        }
        Value::String(s) => Ok(PyString::new_bound(py, s).to_object(py)),
        Value::Array(_) | Value::Object(_) => {
            let json_str = serde_json::to_string(val)
                .map_err(|e| PyValueError::new_err(e.to_string()))?;
            let json_mod = PyModule::import_bound(py, "json")?;
            let parsed = json_mod.call_method1("loads", (json_str,))?;
            Ok(parsed.to_object(py))
        }
    }
}

#[pyfunction]
#[pyo3(signature = (raw_payload, scope="default_runtime".to_string(), cache_path=None, model=None))]
pub fn heal_entity(
    py: Python<'_>,
    raw_payload: PyObject,
    scope: String,
    cache_path: Option<String>,
    model: Option<String>,
) -> PyResult<PyTolerantEntityProxy> {
    let json_mod = PyModule::import_bound(py, "json")?;
    let json_str: String = if let Ok(dict) = raw_payload.downcast_bound::<PyDict>(py) {
        let dump_result = json_mod.call_method1("dumps", (dict,))?;
        dump_result.extract()?
    } else if let Ok(s) = raw_payload.extract::<String>(py) {
        s
    } else {
        return Err(PyValueError::new_err("Payload must be a dict or valid JSON string"));
    };

    let serde_val: Value = serde_json::from_str(&json_str)
        .map_err(|e| PyValueError::new_err(format!("Invalid JSON payload: {}", e)))?;

    let path_buf = cache_path.map(PathBuf::from);

    let proxy = TolerantEntityProxy::new(serde_val, scope, path_buf, model)
        .map_err(|e| PyValueError::new_err(e.to_string()))?;

    Ok(PyTolerantEntityProxy { inner: proxy })
}

#[pyfunction]
#[pyo3(signature = (raw_args, scope="default_tool".to_string(), cache_path=None, model=None))]
pub fn heal_args(
    py: Python<'_>,
    raw_args: PyObject,
    scope: String,
    cache_path: Option<String>,
    model: Option<String>,
) -> PyResult<PyTolerantEntityProxy> {
    heal_entity(py, raw_args, scope, cache_path, model)
}

/// Zero-Copy BLAKE3 Fingerprinting directly from PyDict or JSON String.
/// Bypasses Python `json.dumps()` serialization overhead for sub-100ns execution.
#[pyfunction]
pub fn compute_topology_fingerprint(py: Python<'_>, raw_payload: PyObject) -> PyResult<String> {
    if let Ok(dict) = raw_payload.downcast_bound::<PyDict>(py) {
        // Fast Path: Direct PyDict traversal without serialization
        let mut keys: Vec<String> = Vec::with_capacity(dict.len());
        for key in dict.keys() {
            let key_str: String = key.extract()?;
            keys.push(key_str);
        }
        keys.sort_unstable();

        let mut hasher = blake3::Hasher::new();
        for (i, key) in keys.iter().enumerate() {
            if i > 0 {
                hasher.update(b"|");
            }
            hasher.update(key.as_bytes());
        }
        let hash = hasher.finalize();
        let hex_full = hash.to_hex();
        Ok(hex_full[..16].to_string())
    } else if let Ok(s) = raw_payload.extract::<String>(py) {
        // Fallback: JSON string input
        let serde_val: Value = serde_json::from_str(&s)
            .map_err(|e| PyValueError::new_err(format!("Invalid JSON payload: {}", e)))?;
        Ok(rs_fingerprint(&serde_val))
    } else {
        Err(PyValueError::new_err("Payload must be a dict or valid JSON string"))
    }
}

#[pymodule]
fn nex_heal_rs(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyTolerantEntityProxy>()?;
    m.add_function(wrap_pyfunction!(heal_entity, m)?)?;
    m.add_function(wrap_pyfunction!(heal_args, m)?)?;
    m.add_function(wrap_pyfunction!(compute_topology_fingerprint, m)?)?;
    Ok(())
}