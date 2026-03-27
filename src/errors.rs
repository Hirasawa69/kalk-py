use pyo3::{create_exception, exceptions::PyException, prelude::PyErr};

create_exception!(
    kalk,
    KalkError,
    PyException,
    "Base exception for all Python errors raised by the kalk bindings.\n\nThis exception is raised when a calculation \
     fails but the error does not fit a more specific subclass."
);
create_exception!(
    kalk,
    KalkParseError,
    KalkError,
    "Raised when a Python expression string cannot be parsed by kalk.\n\nExamples\n--------\n>>> import kalk\n>>> \
     kalk.evaluate(\"2 +\")\nTraceback (most recent call last):\n...\nkalk.KalkParseError: ..."
);
create_exception!(
    kalk,
    KalkEvalError,
    KalkError,
    "Raised when kalk parses an expression but cannot evaluate it.\n\nExamples\n--------\n>>> import kalk\n>>> \
     kalk.evaluate(\"unknown_name + 1\")\nTraceback (most recent call last):\n...\nkalk.KalkEvalError: ..."
);
create_exception!(
    kalk,
    KalkTypeError,
    KalkError,
    "Raised when kalk receives values of incompatible types for an operation.\n\nExamples\n--------\n>>> import \
     kalk\n>>> kalk.evaluate(\"[1, 2] + 3\")\nTraceback (most recent call last):\n...\nkalk.KalkTypeError: ..."
);

pub(crate) struct KalkErrorWrapper(pub kalk::errors::KalkError);

impl From<KalkErrorWrapper> for PyErr {
    fn from(error: KalkErrorWrapper) -> Self {
        let message = error.0.to_string();

        match error.0 {
            kalk::errors::KalkError::Expected(_)
            | kalk::errors::KalkError::ExpectedDx
            | kalk::errors::KalkError::ExpectedIf
            | kalk::errors::KalkError::InvalidBase
            | kalk::errors::KalkError::InvalidNumberLiteral(_)
            | kalk::errors::KalkError::UnableToParseExpression
            | kalk::errors::KalkError::UnexpectedToken(_, _)
            | kalk::errors::KalkError::UnrecognizedBase => KalkParseError::new_err(message),
            kalk::errors::KalkError::CanOnlyIndexX
            | kalk::errors::KalkError::CannotIndexByImaginary
            | kalk::errors::KalkError::ExpectedReal
            | kalk::errors::KalkError::IncompatibleTypesForOperation(_, _, _)
            | kalk::errors::KalkError::IncompatibleVectorsMatrixes
            | kalk::errors::KalkError::InconsistentColumnWidths
            | kalk::errors::KalkError::IncorrectAmountOfArguments(_, _, _)
            | kalk::errors::KalkError::IncorrectAmountOfIndexes(_, _)
            | kalk::errors::KalkError::ItemOfIndexDoesNotExist(_)
            | kalk::errors::KalkError::UnexpectedType(_, _) => KalkTypeError::new_err(message),
            kalk::errors::KalkError::EvaluationError(_)
            | kalk::errors::KalkError::InvalidComprehension(_)
            | kalk::errors::KalkError::InvalidUnit
            | kalk::errors::KalkError::PiecewiseConditionsAreFalse
            | kalk::errors::KalkError::StackOverflow
            | kalk::errors::KalkError::TimedOut
            | kalk::errors::KalkError::UnableToInvert(_)
            | kalk::errors::KalkError::UnableToOverrideConstant(_)
            | kalk::errors::KalkError::UnableToSolveEquation
            | kalk::errors::KalkError::UndefinedFn(_)
            | kalk::errors::KalkError::UndefinedVar(_)
            | kalk::errors::KalkError::VariableReferencesItself => KalkEvalError::new_err(message),
            kalk::errors::KalkError::InvalidOperator
            | kalk::errors::KalkError::Unknown
            | kalk::errors::KalkError::WasStmt(_) => KalkError::new_err(message),
        }
    }
}
