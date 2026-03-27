# kalk

Python bindings for the kalk expression evaluator.

## Install

```bash
pip install git+https://github.com/Hirasawa69/kalk-py
```

For development:

```bash
maturin develop
```

## Quick usage

```python
import kalk

value = kalk.evaluate("2^10")
print(value.real)  # 1024.0

calculator = kalk.Calculator()
calculator.eval("x = 42")
print(calculator.eval("x + 8").real)  # 50.0

degrees = kalk.Calculator(angle_unit=kalk.AngleUnit.Degrees)
print(degrees.eval("sin(90)").real)  # 1.0

complex_value = kalk.evaluate("1 + 2i")
print(complex(complex_value))  # (1+2j)

vector = kalk.evaluate("(1, 2, 3)")
print(vector[0].real)  # 1.0

matrix = kalk.evaluate("[1, 2; 3, 4]")
print(matrix[0][1].real)  # 2.0

try:
    kalk.evaluate("unknown_name + 1")
except kalk.KalkEvalError as error:
    print(error)
```

## API overview

| Name | Description |
|------|-------------|
| `Calculator` | Persistent session with variables, functions, precision, and timeout |
| `KalkValue` | Immutable wrapper for number, boolean, vector, and matrix results |
| `AngleUnit` | Angle mode enum for trigonometric evaluation |
| `ValueType` | Enum describing the result kind |
| `KalkError` and subclasses | Parse, evaluation, and type-related exceptions |

## Upstream

This project binds a fork of the kalk/kalker evaluator:

- Fork: https://github.com/Hirasawa69/kalker
- Original: https://github.com/PaddiM8/kalker
