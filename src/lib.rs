mod context;
mod enums;
mod errors;
mod value;

use pyo3::prelude::*;

use crate::{context::PyCalculator, enums::PyAngleUnit, value::PyKalkValue};

/// Evaluate a single kalk expression from Python.
///
/// Python signature:
/// ``evaluate(expression: str, /, *, angle_unit: AngleUnit = AngleUnit.Radians, precision: int = 64) -> KalkValue |
/// None``
///
/// This convenience function creates a temporary ``kalk.Calculator`` and uses
/// it for one evaluation.
///
/// Examples
/// --------
/// >>> import kalk
/// >>> kalk.evaluate("2^10").real
/// 1024.0
/// >>> kalk.evaluate("x = 10") is None
/// True
#[pyfunction]
#[pyo3(signature = (expression, /, *, angle_unit = PyAngleUnit::Radians, precision = 64))]
fn evaluate(expression: &str, angle_unit: PyAngleUnit, precision: u32) -> PyResult<Option<PyKalkValue>> {
    let mut calculator = PyCalculator::new_rust(angle_unit, precision, None);

    calculator.eval_rust(expression)
}

/// Python bindings for the ``kalk`` expression evaluator.
#[pymodule]
mod kalk {
    #[pymodule_export]
    use super::context::PyCalculator;
    #[pymodule_export]
    use super::enums::{PyAngleUnit, PyScientificNotationFormat, PyValueType};
    #[pymodule_export]
    use super::errors::{KalkError, KalkEvalError, KalkParseError, KalkTypeError};
    #[pymodule_export]
    use super::evaluate;
    #[pymodule_export]
    use super::value::PyKalkValue;
}
