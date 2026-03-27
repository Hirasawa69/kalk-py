use pyo3::prelude::*;

use crate::{enums::PyAngleUnit, errors::KalkErrorWrapper, value::PyKalkValue};

/// Persistent Python calculator session backed by ``kalk::parser::Context``.
///
/// Python type: ``kalk.Calculator``.
///
/// A calculator stores variables and function declarations between ``eval``
/// calls. The ``precision`` property controls the rug precision used by kalk.
///
/// Examples
/// --------
/// >>> import kalk
/// >>> calculator = kalk.Calculator()
/// >>> calculator.eval("x = 42") is None
/// True
/// >>> calculator.eval("x + 8").real
/// 50.0
#[pyclass(name = "Calculator", unsendable)]
pub struct PyCalculator {
    // kalk's builder methods consume `Context` by value, so setters temporarily
    // take ownership and then put the updated context back.
    context: Option<kalk::parser::Context>,
    angle_unit: PyAngleUnit,
    precision: u32,
    timeout: Option<u32>,
}

impl PyCalculator {
    pub(crate) fn new_rust(angle_unit: PyAngleUnit, precision: u32, timeout: Option<u32>) -> Self {
        let context = kalk::parser::Context::new().set_angle_unit(angle_unit.as_kalk_str()).set_timeout(timeout);

        Self { context: Some(context), angle_unit, precision, timeout }
    }

    pub(crate) fn eval_rust(&mut self, expression: &str) -> PyResult<Option<PyKalkValue>> {
        let precision = self.precision;
        let result = kalk::parser::eval(self.context_mut()?, expression, precision).map_err(KalkErrorWrapper)?;

        Ok(result.map(PyKalkValue::from_calculation_result))
    }

    fn context_mut(&mut self) -> PyResult<&mut kalk::parser::Context> {
        self.context
            .as_mut()
            .ok_or_else(|| pyo3::exceptions::PyRuntimeError::new_err("Calculator context is temporarily unavailable."))
    }

    fn update_context<F>(&mut self, update: F) -> PyResult<()>
    where
        F: FnOnce(kalk::parser::Context) -> kalk::parser::Context,
    {
        let context = self.context.take().ok_or_else(|| {
            pyo3::exceptions::PyRuntimeError::new_err("Calculator context is temporarily unavailable.")
        })?;
        self.context = Some(update(context));

        Ok(())
    }
}

/// Python methods and properties for ``kalk.Calculator``.
///
/// Python type: ``kalk.Calculator``.
///
/// Use this class when you want declarations such as variables or functions to
/// persist across multiple evaluations.
#[pymethods]
impl PyCalculator {
    /// Create a calculator session.
    ///
    /// Parameters
    /// ----------
    /// angle_unit:
    ///     ``kalk.AngleUnit`` used for trigonometric functions. Defaults to
    ///     ``kalk.AngleUnit.Radians``.
    /// precision:
    ///     Integer rug precision in bits. Defaults to ``64``.
    /// timeout:
    ///     Optional integer timeout in milliseconds. ``None`` disables the
    ///     timeout.
    #[new]
    #[pyo3(signature = (angle_unit = PyAngleUnit::Radians, precision = 64, timeout = None))]
    fn new(angle_unit: PyAngleUnit, precision: u32, timeout: Option<u32>) -> Self {
        Self::new_rust(angle_unit, precision, timeout)
    }

    /// Evaluate a Python ``str`` expression and return ``kalk.KalkValue`` or ``None``.
    ///
    /// Declarations such as ``x = 10`` return ``None``. Expressions such as
    /// ``2 + 3`` return a ``kalk.KalkValue`` instance.
    ///
    /// Examples
    /// --------
    /// >>> import kalk
    /// >>> calculator = kalk.Calculator()
    /// >>> calculator.eval("2 + 3").real
    /// 5.0
    /// >>> calculator.eval("x = 10") is None
    /// True
    fn eval(&mut self, expression: &str) -> PyResult<Option<PyKalkValue>> {
        self.eval_rust(expression)
    }

    /// Return or update the current Python ``kalk.AngleUnit``.
    #[getter]
    fn angle_unit(&self) -> PyAngleUnit {
        self.angle_unit
    }

    /// Set the current Python ``kalk.AngleUnit`` for future evaluations.
    #[setter]
    fn set_angle_unit(&mut self, angle_unit: PyAngleUnit) -> PyResult<()> {
        self.update_context(|context| context.set_angle_unit(angle_unit.as_kalk_str()))?;
        self.angle_unit = angle_unit;

        Ok(())
    }

    /// Return or update the rug precision in bits as a Python ``int``.
    #[getter]
    fn precision(&self) -> u32 {
        self.precision
    }

    /// Set the rug precision in bits for future evaluations.
    #[setter]
    fn set_precision(&mut self, precision: u32) {
        self.precision = precision;
    }

    /// Return or update the evaluation timeout in milliseconds.
    ///
    /// The Python value is either ``int`` or ``None``.
    #[getter]
    fn timeout(&self) -> Option<u32> {
        self.timeout
    }

    /// Set the evaluation timeout in milliseconds using ``int | None``.
    #[setter]
    fn set_timeout(&mut self, timeout: Option<u32>) -> PyResult<()> {
        self.update_context(|context| context.set_timeout(timeout))?;
        self.timeout = timeout;

        Ok(())
    }

    /// Return a developer-friendly Python representation of the calculator.
    fn __repr__(&self) -> String {
        let timeout = match self.timeout {
            Some(timeout) => timeout.to_string(),
            None => "None".to_owned(),
        };

        format!(
            "Calculator(angle_unit={}, precision={}, timeout={})",
            self.angle_unit.python_name(),
            self.precision,
            timeout,
        )
    }
}
