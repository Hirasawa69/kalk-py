import math

import pytest

import kalk


def test_basic_arithmetic():
    calculator = kalk.Calculator()

    result = calculator.eval("2 + 3")

    assert result.value_type == kalk.ValueType.Number
    assert result.real == 5.0
    assert str(result) == "5"


def test_trig_radians():
    calculator = kalk.Calculator()

    result = calculator.eval("sin(pi/2)")

    assert math.isclose(result.real, 1.0, rel_tol=0.0, abs_tol=1e-10)


def test_trig_degrees():
    calculator = kalk.Calculator(angle_unit=kalk.AngleUnit.Degrees)

    result = calculator.eval("sin(90)")

    assert math.isclose(result.real, 1.0, rel_tol=0.0, abs_tol=1e-10)


def test_complex():
    calculator = kalk.Calculator()

    result = calculator.eval("sqrt(-1)")

    assert result.value_type == kalk.ValueType.Number
    assert result.is_complex is True
    assert math.isclose(result.imaginary, 1.0, rel_tol=0.0, abs_tol=1e-10)


def test_variable_persistence():
    calculator = kalk.Calculator()

    assert calculator.eval("x = 42") is None

    result = calculator.eval("x + 8")

    assert result.real == 50.0


def test_declaration_returns_none():
    calculator = kalk.Calculator()

    result = calculator.eval("x = 10")

    assert result is None


def test_undefined_variable():
    calculator = kalk.Calculator()

    with pytest.raises(kalk.KalkEvalError):
        calculator.eval("undefined_var + 1")


def test_evaluate():
    result = kalk.evaluate("2^10")

    assert result.value_type == kalk.ValueType.Number
    assert result.real == 1024.0


def test_float_protocol():
    result = kalk.evaluate("pi")

    assert math.isclose(float(result), 3.14159265, rel_tol=0.0, abs_tol=1e-6)


def test_complex_protocol():
    result = kalk.evaluate("1 + 2i")

    assert complex(result) == complex(1, 2)


def test_repr():
    assert "KalkValue" in repr(kalk.evaluate("42"))


def test_number_repr_with_and_without_unit():
    plain_result = kalk.evaluate("5")
    unit_result = kalk.evaluate("5rad")

    assert repr(plain_result) == 'KalkValue(number, text="5")'
    assert repr(unit_result) == 'KalkValue(number, text="5 rad")'


def test_bool_true():
    assert bool(kalk.evaluate("1")) is True


def test_bool_false():
    assert bool(kalk.evaluate("0")) is False


def test_boolean_true_result():
    result = kalk.evaluate("1 > 0")

    assert result.value_type == kalk.ValueType.Boolean
    assert result.text == "true"
    assert str(result) == "true"
    assert bool(result) is True
    assert result.to_bool() is True
    assert repr(result) == "KalkValue(boolean, true)"


def test_boolean_false_result():
    result = kalk.evaluate("1 > 2")

    assert result.value_type == kalk.ValueType.Boolean
    assert result.text == "false"
    assert bool(result) is False
    assert result.to_bool() is False
    assert repr(result) == "KalkValue(boolean, false)"


def test_boolean_numeric_properties_raise_type_error():
    result = kalk.evaluate("1 > 2")

    with pytest.raises(TypeError, match="boolean result"):
        _ = result.real

    with pytest.raises(TypeError, match="boolean result"):
        _ = result.imaginary

    with pytest.raises(TypeError, match="boolean result"):
        _ = result.is_complex

    with pytest.raises(TypeError, match="boolean result"):
        float(result)

    with pytest.raises(TypeError, match="boolean result"):
        complex(result)

    with pytest.raises(TypeError, match="boolean result"):
        int(result)


def test_vector_result_behaviour():
    result = kalk.evaluate("(1, 2, 3)")

    assert result.value_type == kalk.ValueType.Vector
    assert result.text == "(1, 2, 3)"
    assert str(result) == "(1, 2, 3)"
    assert bool(result) is True
    assert repr(result) == "KalkValue(vector, len=3)"
    assert [element.real for element in result.elements] == [1.0, 2.0, 3.0]
    assert [element.real for element in result.to_list()] == [1.0, 2.0, 3.0]
    assert len(result) == 3
    assert result[0].real == 1.0
    assert result[-1].real == 3.0


def test_matrix_result_behaviour():
    result = kalk.evaluate("[1, 2; 3, 4]")

    assert result.value_type == kalk.ValueType.Matrix
    assert result.text.startswith("[")
    assert str(result).startswith("[")
    assert bool(result) is True
    assert repr(result) == "KalkValue(matrix, 2x2)"
    assert [[value.real for value in row] for row in result.rows] == [[1.0, 2.0], [3.0, 4.0]]
    assert [[value.real for value in row] for row in result.to_matrix()] == [[1.0, 2.0], [3.0, 4.0]]
    assert len(result) == 2
    assert [value.real for value in result[0]] == [1.0, 2.0]
    assert [value.real for value in result[-1]] == [3.0, 4.0]
    assert result[0][0].real == 1.0


def test_number_unit_property():
    with_unit = kalk.evaluate("5rad")
    without_unit = kalk.evaluate("5")

    assert with_unit.unit == "rad"
    assert without_unit.unit is None


@pytest.mark.parametrize(
    ("expression", "kind"),
    [
        pytest.param("5", "number", id="number"),
        pytest.param("1 > 0", "boolean", id="boolean"),
        pytest.param("(1, 2, 3)", "vector", id="vector"),
        pytest.param("[1, 2; 3, 4]", "matrix", id="matrix"),
    ],
)
def test_unit_property_type_errors(expression, kind):
    result = kalk.evaluate(expression)

    if kind == "number":
        assert result.unit is None
        return

    with pytest.raises(TypeError, match=rf"{kind} result"):
        _ = result.unit


def test_vector_and_matrix_index_errors():
    vector_result = kalk.evaluate("(1, 2, 3)")
    matrix_result = kalk.evaluate("[1, 2; 3, 4]")

    with pytest.raises(IndexError):
        _ = vector_result[3]

    with pytest.raises(IndexError):
        _ = matrix_result[2]


@pytest.mark.parametrize(
    ("expression", "kind"),
    [
        pytest.param("(1, 2, 3)", "vector", id="vector"),
        pytest.param("[1, 2; 3, 4]", "matrix", id="matrix"),
    ],
)
def test_vector_and_matrix_numeric_conversions_raise_type_error(expression, kind):
    result = kalk.evaluate(expression)

    with pytest.raises(TypeError, match=rf"{kind} result"):
        _ = result.real

    with pytest.raises(TypeError, match=rf"{kind} result"):
        _ = result.imaginary

    with pytest.raises(TypeError, match=rf"{kind} result"):
        _ = result.is_complex

    with pytest.raises(TypeError, match=rf"{kind} result"):
        result.to_bool()

    with pytest.raises(TypeError, match=rf"{kind} result"):
        float(result)

    with pytest.raises(TypeError, match=rf"{kind} result"):
        complex(result)

    with pytest.raises(TypeError, match=rf"{kind} result"):
        int(result)

    with pytest.raises(TypeError, match=rf"{kind} result"):
        _ = result.unit


def test_number_to_bool_and_int():
    complex_result = kalk.evaluate("1 + 2i")
    integer_result = kalk.evaluate("3.9")

    assert complex_result.to_bool() is True
    assert kalk.evaluate("0").to_bool() is False
    assert int(integer_result) == 3


@pytest.mark.parametrize(
    ("expression", "attribute_name"),
    [
        pytest.param("5", "elements", id="number-elements"),
        pytest.param("5", "rows", id="number-rows"),
        pytest.param("1 > 0", "elements", id="boolean-elements"),
        pytest.param("1 > 0", "rows", id="boolean-rows"),
        pytest.param("(1, 2)", "rows", id="vector-rows"),
        pytest.param("[1, 2; 3, 4]", "elements", id="matrix-elements"),
    ],
)
def test_collection_accessors_raise_type_error(expression, attribute_name):
    result = kalk.evaluate(expression)

    with pytest.raises(TypeError):
        getattr(result, attribute_name)


@pytest.mark.parametrize(
    "expression",
    [
        pytest.param("5", id="number"),
        pytest.param("1 > 0", id="boolean"),
    ],
)
def test_non_collection_protocols_raise_type_error(expression):
    result = kalk.evaluate(expression)

    with pytest.raises(TypeError):
        len(result)

    with pytest.raises(TypeError):
        _ = result[0]


def test_value_type_property_for_all_variants():
    assert kalk.evaluate("2").value_type == kalk.ValueType.Number
    assert kalk.evaluate("1 > 0").value_type == kalk.ValueType.Boolean
    assert kalk.evaluate("(1, 2)").value_type == kalk.ValueType.Vector
    assert kalk.evaluate("[1, 2; 3, 4]").value_type == kalk.ValueType.Matrix
