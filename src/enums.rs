use pyo3::{
    exceptions::PyTypeError,
    prelude::{Borrowed, FromPyObject, PyErr},
    types::PyAny,
};

/// Python enum describing how trigonometric functions interpret angles.
///
/// Python type: ``kalk.AngleUnit``.
///
/// Examples
/// --------
/// >>> import kalk
/// >>> kalk.AngleUnit.Radians
/// <AngleUnit.Radians: 0>
/// >>> kalk.AngleUnit.Degrees
/// <AngleUnit.Degrees: 1>
#[pyo3::pyclass(eq, eq_int, skip_from_py_object, name = "AngleUnit")]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PyAngleUnit {
    Radians = 0,
    Degrees = 1,
}

impl PyAngleUnit {
    pub(crate) fn as_kalk_str(self) -> &'static str {
        match self {
            Self::Radians => "rad",
            Self::Degrees => "deg",
        }
    }

    pub(crate) fn python_name(self) -> &'static str {
        match self {
            Self::Radians => "AngleUnit.Radians",
            Self::Degrees => "AngleUnit.Degrees",
        }
    }
}

impl<'py> FromPyObject<'_, 'py> for PyAngleUnit {
    type Error = PyErr;

    fn extract(object: Borrowed<'_, 'py, PyAny>) -> Result<Self, Self::Error> {
        match object.cast::<Self>() {
            Ok(enum_object) => Ok(*enum_object.borrow()),
            Err(_) => Err(PyTypeError::new_err(
                "angle_unit must be an instance of kalk.AngleUnit",
            )),
        }
    }
}

/// Python enum describing how scientific notation strings should be formatted.
///
/// Python type: ``kalk.ScientificNotationFormat``.
///
/// Examples
/// --------
/// >>> import kalk
/// >>> kalk.ScientificNotationFormat.Normal
/// <ScientificNotationFormat.Normal: 0>
/// >>> kalk.ScientificNotationFormat.Engineering
/// <ScientificNotationFormat.Engineering: 1>
#[pyo3::pyclass(eq, eq_int, skip_from_py_object, name = "ScientificNotationFormat")]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PyScientificNotationFormat {
    Normal = 0,
    Engineering = 1,
}

impl PyScientificNotationFormat {
    #[allow(dead_code)]
    pub(crate) fn as_kalk_format(self) -> kalk::kalk_value::ScientificNotationFormat {
        match self {
            Self::Normal => kalk::kalk_value::ScientificNotationFormat::Normal,
            Self::Engineering => kalk::kalk_value::ScientificNotationFormat::Engineering,
        }
    }
}

impl<'py> FromPyObject<'_, 'py> for PyScientificNotationFormat {
    type Error = PyErr;

    fn extract(object: Borrowed<'_, 'py, PyAny>) -> Result<Self, Self::Error> {
        match object.cast::<Self>() {
            Ok(enum_object) => Ok(*enum_object.borrow()),
            Err(_) => Err(PyTypeError::new_err(
                "format must be an instance of kalk.ScientificNotationFormat",
            )),
        }
    }
}

/// Python enum describing the detected kalk result type.
///
/// Python type: ``kalk.ValueType``.
///
/// Examples
/// --------
/// >>> import kalk
/// >>> kalk.ValueType.Number
/// <ValueType.Number: 0>
/// >>> kalk.ValueType.Boolean
/// <ValueType.Boolean: 1>
#[pyo3::pyclass(eq, eq_int, skip_from_py_object, name = "ValueType")]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PyValueType {
    Number = 0,
    Boolean = 1,
    Vector = 2,
    Matrix = 3,
}
