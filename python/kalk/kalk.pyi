import enum

class AngleUnit(enum.IntEnum):
    """Angle mode for trigonometric functions."""

    Radians = 0
    Degrees = 1

class ScientificNotationFormat(enum.IntEnum):
    """Formatting mode for scientific notation output."""

    Normal = 0
    Engineering = 1

class ValueType(enum.IntEnum):
    """Detected kalk result type."""

    Number = 0
    Boolean = 1
    Vector = 2
    Matrix = 3

class KalkError(Exception):
    """Base exception for kalk binding errors."""

class KalkParseError(KalkError):
    """Raised when an expression cannot be parsed."""

class KalkEvalError(KalkError):
    """Raised when an expression cannot be evaluated."""

class KalkTypeError(KalkError):
    """Raised when kalk encounters incompatible value types."""

class KalkValue:
    """Immutable wrapper around a kalk evaluation result."""

    @property
    def value_type(self) -> ValueType:
        """Return the detected result kind."""
        ...

    @property
    def text(self) -> str:
        """Return kalk's formatted text for the result."""
        ...

    @property
    def real(self) -> float:
        """Return the real component for number results."""
        ...

    @property
    def imaginary(self) -> float:
        """Return the imaginary component for number results."""
        ...

    @property
    def is_complex(self) -> bool:
        """Return whether a number result has an imaginary part."""
        ...

    @property
    def unit(self) -> str | None:
        """Return the unit for number results, if present."""
        ...

    @property
    def elements(self) -> list[KalkValue]:
        """Return vector elements."""
        ...

    @property
    def rows(self) -> list[list[KalkValue]]:
        """Return matrix rows."""
        ...

    def to_complex(self) -> complex:
        """Convert a number result to Python complex."""
        ...

    def to_bool(self) -> bool:
        """Convert a number or boolean result to bool."""
        ...

    def to_list(self) -> list[KalkValue]:
        """Return vector elements as a Python list."""
        ...

    def to_matrix(self) -> list[list[KalkValue]]:
        """Return matrix rows as nested Python lists."""
        ...

    def __repr__(self) -> str: ...
    def __str__(self) -> str: ...
    def __float__(self) -> float: ...
    def __complex__(self) -> complex: ...
    def __bool__(self) -> bool: ...
    def __int__(self) -> int: ...
    def __len__(self) -> int: ...
    def __getitem__(self, index: int) -> KalkValue | list[KalkValue]: ...

class Calculator:
    """Persistent kalk session with variables and functions."""

    def __init__(
        self,
        angle_unit: AngleUnit = ...,
        precision: int = ...,
        timeout: int | None = ...,
    ) -> None: ...
    def eval(self, expression: str) -> KalkValue | None:
        """Evaluate an expression in this calculator session."""
        ...

    @property
    def angle_unit(self) -> AngleUnit:
        """Current angle mode for trigonometric functions."""
        ...

    @angle_unit.setter
    def angle_unit(self, value: AngleUnit) -> None: ...
    @property
    def precision(self) -> int:
        """Current evaluation precision in bits."""
        ...

    @precision.setter
    def precision(self, value: int) -> None: ...
    @property
    def timeout(self) -> int | None:
        """Current evaluation timeout in milliseconds."""
        ...

    @timeout.setter
    def timeout(self, value: int | None) -> None: ...
    def __repr__(self) -> str: ...

def evaluate(
    expression: str,
    /,
    *,
    angle_unit: AngleUnit = ...,
    precision: int = ...,
) -> KalkValue | None:
    """Evaluate one expression with a temporary calculator."""
    ...
