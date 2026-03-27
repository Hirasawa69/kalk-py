use std::fmt;

use kalk::{
    calculation_result::CalculationResult,
    kalk_value::{KalkValue, ScientificNotationFormat},
};
use pyo3::{
    conversion::IntoPyObjectExt,
    exceptions::{PyIndexError, PyTypeError},
    prelude::*,
    types::{PyAny, PyComplex},
};

use crate::enums::PyValueType;

/// Extracted kalk result data, destructured from [`KalkValue`].
#[derive(Debug, Clone)]
enum ValueData {
    Number { real: f64, imaginary: f64, unit: Option<String> },
    Boolean(bool),
    Vector(Vec<PyKalkValue>),
    Matrix(Vec<Vec<PyKalkValue>>),
}

/// Return type for ``kalk.KalkValue.__getitem__``.
enum ItemResult {
    Value(PyKalkValue),
    Row(Vec<PyKalkValue>),
}

impl<'py> IntoPyObject<'py> for ItemResult {
    type Target = PyAny;
    type Output = Bound<'py, Self::Target>;
    type Error = PyErr;

    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        match self {
            Self::Value(value) => value.into_bound_py_any(py),
            Self::Row(row) => row.into_bound_py_any(py),
        }
    }
}

impl fmt::Debug for ItemResult {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Value(value) => formatter.debug_tuple("Value").field(value).finish(),
            Self::Row(row) => formatter.debug_tuple("Row").field(row).finish(),
        }
    }
}

/// Immutable Python wrapper around a single kalk evaluation result.
///
/// Python type: ``kalk.KalkValue``.
///
/// Instances preserve kalk's formatted text for every result type and expose
/// type-aware conversions for numbers, booleans, vectors, and matrices.
/// Numeric-only accessors raise ``TypeError`` for non-number results.
///
/// Examples
/// --------
/// >>> import kalk
/// >>> value = kalk.evaluate("1 + 2i")
/// >>> value.value_type
/// <ValueType.Number: 0>
/// >>> complex(value)
/// (1+2j)
#[pyclass(frozen, skip_from_py_object, name = "KalkValue")]
#[derive(Debug, Clone)]
pub struct PyKalkValue {
    data: ValueData,
    text: String,
}

impl PyKalkValue {
    pub(crate) fn from_calculation_result(result: CalculationResult) -> Self {
        let text = normalize_result_text(result.to_string_pretty());
        let data = Self::extract_value_data(result.value());

        Self { data, text }
    }

    fn from_kalk_value(value: &KalkValue) -> Self {
        let text = value.to_string_pretty(ScientificNotationFormat::Normal);
        let data = Self::extract_value_data(value);

        Self { data, text }
    }

    fn extract_value_data(value: &KalkValue) -> ValueData {
        match value {
            KalkValue::Number(_, _, unit) => ValueData::Number {
                real: value.to_f64(),
                imaginary: value.imaginary_to_f64(),
                unit: unit.clone(),
            },
            KalkValue::Boolean(boolean) => ValueData::Boolean(*boolean),
            KalkValue::Vector(elements) => {
                ValueData::Vector(elements.iter().map(Self::from_kalk_value).collect::<Vec<Self>>())
            }
            KalkValue::Matrix(rows) => ValueData::Matrix(
                rows.iter()
                    .map(|row| row.iter().map(Self::from_kalk_value).collect::<Vec<Self>>())
                    .collect::<Vec<Vec<Self>>>(),
            ),
        }
    }

    fn as_number(&self) -> PyResult<(f64, f64)> {
        match &self.data {
            ValueData::Number { real, imaginary, unit: _ } => Ok((*real, *imaginary)),
            ValueData::Boolean(_) => Err(type_error(
                "boolean",
                "number components",
                "use .to_bool() for boolean conversion",
            )),
            ValueData::Vector(_) => Err(type_error(
                "vector",
                "number components",
                "use .elements or .to_list() for vector access",
            )),
            ValueData::Matrix(_) => Err(type_error(
                "matrix",
                "number components",
                "use .rows or .to_matrix() for matrix access",
            )),
        }
    }

    fn kind_name(&self) -> &'static str {
        match self.data {
            ValueData::Number { real: _, imaginary: _, unit: _ } => "number",
            ValueData::Boolean(_) => "boolean",
            ValueData::Vector(_) => "vector",
            ValueData::Matrix(_) => "matrix",
        }
    }

    fn normalize_index(index: isize, length: usize) -> PyResult<usize> {
        let adjusted_index = if index < 0 { length as isize + index } else { index };

        if adjusted_index < 0 || adjusted_index >= length as isize {
            return Err(PyIndexError::new_err(format!(
                "index {index} out of range for length {length}"
            )));
        }

        Ok(adjusted_index as usize)
    }
}

fn normalize_result_text(text: String) -> String {
    match text.strip_prefix("= ").or_else(|| text.strip_prefix("≈ ")) {
        Some(stripped_text) => stripped_text.to_owned(),
        None => text,
    }
}

fn type_error(kind: &str, target: &str, hint: &str) -> PyErr {
    PyTypeError::new_err(format!(
        "cannot convert {kind} result to {target}, {hint}"
    ))
}

/// Python methods and properties for ``kalk.KalkValue``.
///
/// Python type: ``kalk.KalkValue``.
///
/// The object exposes type-aware properties and Python protocols. Number
/// results support numeric conversions. Boolean results support ``to_bool()``
/// and ``bool()``. Vector and matrix results expose recursive ``KalkValue``
/// wrappers for their nested elements.
#[pymethods]
impl PyKalkValue {
    /// Return the detected result type as ``kalk.ValueType``.
    #[getter]
    fn value_type(&self) -> PyValueType {
        match self.data {
            ValueData::Number { real: _, imaginary: _, unit: _ } => PyValueType::Number,
            ValueData::Boolean(_) => PyValueType::Boolean,
            ValueData::Vector(_) => PyValueType::Vector,
            ValueData::Matrix(_) => PyValueType::Matrix,
        }
    }

    /// Return the real component as a Python ``float``.
    ///
    /// This property is only available for number results.
    #[getter]
    fn real(&self) -> PyResult<f64> {
        let (real, _) = self.as_number()?;

        Ok(real)
    }

    /// Return the imaginary component as a Python ``float``.
    ///
    /// This property is only available for number results.
    #[getter]
    fn imaginary(&self) -> PyResult<f64> {
        let (_, imaginary) = self.as_number()?;

        Ok(imaginary)
    }

    /// Return ``True`` when the number result has a non-zero imaginary component.
    ///
    /// This property is only available for number results.
    #[getter]
    fn is_complex(&self) -> PyResult<bool> {
        let (_, imaginary) = self.as_number()?;

        Ok(imaginary != 0.0)
    }

    /// Return the number unit as ``str | None``.
    ///
    /// This property is only available for number results.
    #[getter]
    fn unit(&self) -> PyResult<Option<String>> {
        match &self.data {
            ValueData::Number { real: _, imaginary: _, unit } => Ok(unit.clone()),
            ValueData::Boolean(_) => Err(type_error(
                "boolean",
                "unit",
                "boolean results do not carry units",
            )),
            ValueData::Vector(_) => Err(type_error(
                "vector",
                "unit",
                "use .elements or .to_list() for vector access",
            )),
            ValueData::Matrix(_) => Err(type_error(
                "matrix",
                "unit",
                "use .rows or .to_matrix() for matrix access",
            )),
        }
    }

    /// Return kalk's formatted text for the result as a Python ``str``.
    #[getter]
    fn text(&self) -> &str {
        &self.text
    }

    /// Return vector elements as ``list[KalkValue]``.
    ///
    /// This property is only available for vector results.
    #[getter]
    fn elements(&self) -> PyResult<Vec<PyKalkValue>> {
        match &self.data {
            ValueData::Number { real: _, imaginary: _, unit: _ } => Err(type_error(
                "number",
                "list[KalkValue]",
                "number results do not contain elements",
            )),
            ValueData::Boolean(_) => Err(type_error(
                "boolean",
                "list[KalkValue]",
                "boolean results do not contain elements",
            )),
            ValueData::Vector(elements) => Ok(elements.clone()),
            ValueData::Matrix(_) => Err(type_error(
                "matrix",
                "list[KalkValue]",
                "use .rows or .to_matrix() for matrix access",
            )),
        }
    }

    /// Return matrix rows as ``list[list[KalkValue]]``.
    ///
    /// This property is only available for matrix results.
    #[getter]
    fn rows(&self) -> PyResult<Vec<Vec<PyKalkValue>>> {
        match &self.data {
            ValueData::Number { real: _, imaginary: _, unit: _ } => Err(type_error(
                "number",
                "list[list[KalkValue]]",
                "number results do not contain rows",
            )),
            ValueData::Boolean(_) => Err(type_error(
                "boolean",
                "list[list[KalkValue]]",
                "boolean results do not contain rows",
            )),
            ValueData::Vector(_) => Err(type_error(
                "vector",
                "list[list[KalkValue]]",
                "use .elements or .to_list() for vector access",
            )),
            ValueData::Matrix(rows) => Ok(rows.clone()),
        }
    }

    /// Convert a number result into a Python ``complex`` value.
    ///
    /// Raises ``TypeError`` for boolean, vector, and matrix results.
    fn to_complex<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyComplex>> {
        let (real, imaginary) = self.as_number().map_err(|_| {
            type_error(
                self.kind_name(),
                "complex",
                "use .text for string representation",
            )
        })?;

        Ok(PyComplex::from_doubles(py, real, imaginary))
    }

    /// Convert the result into a Python ``bool``.
    ///
    /// Boolean results return their exact value. Number results return ``True``
    /// when either component is non-zero. Vector and matrix results raise
    /// ``TypeError``.
    fn to_bool(&self) -> PyResult<bool> {
        match self.data {
            ValueData::Number { real, imaginary, unit: _ } => Ok(real != 0.0 || imaginary != 0.0),
            ValueData::Boolean(value) => Ok(value),
            ValueData::Vector(_) => Err(type_error(
                "vector",
                "bool",
                "vector truthiness is only available through bool(value)",
            )),
            ValueData::Matrix(_) => Err(type_error(
                "matrix",
                "bool",
                "matrix truthiness is only available through bool(value)",
            )),
        }
    }

    /// Return vector elements as ``list[KalkValue]``.
    ///
    /// This method is only available for vector results.
    fn to_list(&self) -> PyResult<Vec<PyKalkValue>> {
        self.elements()
    }

    /// Return matrix rows as ``list[list[KalkValue]]``.
    ///
    /// This method is only available for matrix results.
    fn to_matrix(&self) -> PyResult<Vec<Vec<PyKalkValue>>> {
        self.rows()
    }

    /// Return a developer-friendly representation for Python debugging.
    fn __repr__(&self) -> String {
        match &self.data {
            ValueData::Number { real: _, imaginary: _, unit: _ } => format!("KalkValue(number, text={:?})", self.text),
            ValueData::Boolean(value) => format!("KalkValue(boolean, {})", value),
            ValueData::Vector(elements) => format!("KalkValue(vector, len={})", elements.len()),
            ValueData::Matrix(rows) => {
                let column_count = rows.first().map_or(0, Vec::len);
                format!(
                    "KalkValue(matrix, {}x{})",
                    rows.len(),
                    column_count
                )
            }
        }
    }

    /// Return kalk's formatted text as ``str(value)``.
    fn __str__(&self) -> &str {
        &self.text
    }

    /// Return the real component for Python's ``float(value)`` protocol.
    ///
    /// Raises ``TypeError`` for non-number results.
    fn __float__(&self) -> PyResult<f64> {
        let (real, _) = self.as_number().map_err(|_| {
            type_error(
                self.kind_name(),
                "float",
                "use .text for string representation",
            )
        })?;

        Ok(real)
    }

    /// Return a Python ``complex`` value for ``complex(value)``.
    ///
    /// Raises ``TypeError`` for non-number results.
    fn __complex__<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyComplex>> {
        self.to_complex(py)
    }

    /// Return the Python truth value for the kalk result.
    fn __bool__(&self) -> bool {
        match &self.data {
            ValueData::Number { real, imaginary, unit: _ } => *real != 0.0 || *imaginary != 0.0,
            ValueData::Boolean(value) => *value,
            ValueData::Vector(_) => true,
            ValueData::Matrix(_) => true,
        }
    }

    /// Return the truncated real component for Python's ``int(value)`` protocol.
    ///
    /// Raises ``TypeError`` for non-number results.
    fn __int__(&self) -> PyResult<i64> {
        let (real, _) = self.as_number().map_err(|_| {
            type_error(
                self.kind_name(),
                "int",
                "use .text for string representation",
            )
        })?;

        Ok(real.trunc() as i64)
    }

    /// Return the number of top-level items for vectors and matrices.
    ///
    /// Python return type: ``int``.
    fn __len__(&self) -> PyResult<usize> {
        match &self.data {
            ValueData::Number { real: _, imaginary: _, unit: _ } => Err(type_error(
                "number",
                "len()",
                "number results do not have a length",
            )),
            ValueData::Boolean(_) => Err(type_error(
                "boolean",
                "len()",
                "boolean results do not have a length",
            )),
            ValueData::Vector(elements) => Ok(elements.len()),
            ValueData::Matrix(rows) => Ok(rows.len()),
        }
    }

    /// Return a vector element or matrix row by index.
    ///
    /// Python signature: ``__getitem__(index: int, /) -> KalkValue | list[KalkValue]``.
    fn __getitem__(&self, index: isize) -> PyResult<ItemResult> {
        match &self.data {
            ValueData::Number { real: _, imaginary: _, unit: _ } => Err(type_error(
                "number",
                "indexing",
                "number results do not support indexing",
            )),
            ValueData::Boolean(_) => Err(type_error(
                "boolean",
                "indexing",
                "boolean results do not support indexing",
            )),
            ValueData::Vector(elements) => {
                let normalized_index = Self::normalize_index(index, elements.len())?;
                let value =
                    elements.get(normalized_index).cloned().ok_or_else(|| PyIndexError::new_err(index.to_string()))?;

                Ok(ItemResult::Value(value))
            }
            ValueData::Matrix(rows) => {
                let normalized_index = Self::normalize_index(index, rows.len())?;
                let row =
                    rows.get(normalized_index).cloned().ok_or_else(|| PyIndexError::new_err(index.to_string()))?;

                Ok(ItemResult::Row(row))
            }
        }
    }
}
