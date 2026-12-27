"""The x87 in software, with the last bits of an Intel or an AMD processor.

>>> import soft_x87
>>> soft_x87.ln(121.78, "intel"), soft_x87.ln(121.78, "amd")
(4.802216138180428, 4.8022161381804285)

``ln``, ``log2``, ``log10``, ``atan``, ``atan2``, ``tan``, ``sin`` and ``cos`` take floats. ``f2xm1``, ``fyl2x``,
``fyl2xp1``, ``fpatan``, ``fptan``, ``fsin``, ``fcos`` and ``fsincos`` are the instructions themselves, on 80-bit
numbers (``F80``).

``model`` is ``"intel"``, ``"amd"`` or ``"rounded"``; ``rounding`` is ``"nearest"``, ``"down"``, ``"up"`` or
``"zero"``. ``NotModelled`` is raised where no answer is known.
"""
import ctypes as _c
import os as _os
import pathlib as _pathlib
import sys as _sys

__all__ = [
    "F80", "NotModelled",
    "ln", "log2", "log10", "atan", "atan2", "tan", "sin", "cos",
    "f2xm1", "fyl2x", "fyl2xp1", "fpatan", "fptan", "fsin", "fcos", "fsincos",
]

_MODELS = {"intel": 0, "amd": 1, "rounded": 2}
_ROUNDINGS = {"nearest": 0, "down": 1, "up": 2, "zero": 3}


def _load():
    name = {"win32": "soft_x87.dll", "darwin": "libsoft_x87.dylib"}.get(_sys.platform, "libsoft_x87.so")
    # SOFT_X87_LIBRARY names a library built from the source.
    return _c.CDLL(_os.environ.get("SOFT_X87_LIBRARY") or str(_pathlib.Path(__file__).with_name(name)))


_library = _load()
_Bytes = _c.c_ubyte * 10


class NotModelled(ArithmeticError):
    """No answer is known for this instruction, model and operand."""


def _choice(table, value, what):
    try:
        return table[value]
    except (KeyError, TypeError):
        raise ValueError(f"{what} must be one of {', '.join(map(repr, table))}, not {value!r}") from None


def _check(code, name):
    if code == 1:
        raise NotModelled(f"no answer is known for {name} with this model and operand")
    if code:
        raise ValueError(f"{name}: bad argument")


class F80:
    """An 80-bit number. Made from a float or an int that fits in one, from ten bytes (lowest first), or by
    ``F80.parse("3fff:8000000000000000")``, which is how it is printed: sign and exponent, and significand.

    ``+ - * /`` round to nearest; the methods ``add``, ``sub``, ``mul``, ``div``, ``sqrt``, ``round_to_integer``
    and ``scale`` take a rounding. ``==`` compares the bits.
    """

    __slots__ = ("_bytes",)

    def __init__(self, value):
        if isinstance(value, F80):
            self._bytes = value._bytes
        elif isinstance(value, (bytes, bytearray)):
            if len(value) != 10:
                raise ValueError("an 80-bit number has ten bytes")
            self._bytes = bytes(value)
        else:
            number = float(value)
            if isinstance(value, int) and number != value:
                raise ValueError(f"{value} does not fit in a float")
            out = _Bytes()
            _library.soft_x87_from_double(_c.c_double(number), out)
            self._bytes = bytes(out)

    @classmethod
    def parse(cls, text):
        word, significand = text.split(":")
        return cls(int(significand, 16).to_bytes(8, "little") + int(word, 16).to_bytes(2, "little"))

    def __bytes__(self):
        return self._bytes

    def __float__(self):
        return self.to_float()

    def to_float(self, rounding="nearest"):
        out = _c.c_double()
        _check(_library.soft_x87_to_double(self._bytes, _choice(_ROUNDINGS, rounding, "rounding"), _c.byref(out)), "to_float")
        return out.value

    def __str__(self):
        word, significand = self._bytes[8:], self._bytes[:8]
        return f"{int.from_bytes(word, 'little'):04x}:{int.from_bytes(significand, 'little'):016x}"

    def __repr__(self):
        return f"F80.parse('{self}')"

    def __eq__(self, other):
        return self._bytes == other._bytes if isinstance(other, F80) else NotImplemented

    def __hash__(self):
        return hash(self._bytes)

    def _arithmetic(self, name, *arguments, rounding):
        out = _Bytes()
        function = getattr(_library, "soft_x87_" + name)
        _check(function(self._bytes, *arguments, _choice(_ROUNDINGS, rounding, "rounding"), out), name)
        return F80(bytes(out))

    def add(self, other, rounding="nearest"):
        return self._arithmetic("add", F80(other)._bytes, rounding=rounding)

    def sub(self, other, rounding="nearest"):
        return self._arithmetic("sub", F80(other)._bytes, rounding=rounding)

    def mul(self, other, rounding="nearest"):
        return self._arithmetic("mul", F80(other)._bytes, rounding=rounding)

    def div(self, other, rounding="nearest"):
        return self._arithmetic("div", F80(other)._bytes, rounding=rounding)

    def sqrt(self, rounding="nearest"):
        return self._arithmetic("sqrt", rounding=rounding)

    def round_to_integer(self, rounding="nearest"):
        return self._arithmetic("round_to_integer", rounding=rounding)

    def scale(self, n, rounding="nearest"):
        """This number times 2**n."""
        return self._arithmetic("scale", _c.c_int32(max(-40000, min(40000, n))), rounding=rounding)

    def __add__(self, other):
        return self.add(other)

    def __sub__(self, other):
        return self.sub(other)

    def __mul__(self, other):
        return self.mul(other)

    def __truediv__(self, other):
        return self.div(other)

    def __radd__(self, other):
        return F80(other).add(self)

    def __rsub__(self, other):
        return F80(other).sub(self)

    def __rmul__(self, other):
        return F80(other).mul(self)

    def __rtruediv__(self, other):
        return F80(other).div(self)


# The constants that the x87 can load, rounded to nearest.
F80.ONE = F80(1.0)
F80.PI = F80.parse("4000:c90fdaa22168c235")
F80.LN_2 = F80.parse("3ffe:b17217f7d1cf79ac")
F80.LOG10_2 = F80.parse("3ffd:9a209a84fbcff799")
F80.LOG2_E = F80.parse("3fff:b8aa3b295c17f0bc")
F80.LOG2_10 = F80.parse("4000:d49a784bcd1b8afe")


def _of_floats(name, *operands, model):
    out = _c.c_double()
    function = getattr(_library, "soft_x87_" + name)
    _check(function(*(_c.c_double(x) for x in operands), _choice(_MODELS, model, "model"), _c.byref(out)), name)
    return out.value


def _instruction(name, *operands, model, rounding, results=1):
    outs = [_Bytes() for _ in range(results)]
    function = getattr(_library, "soft_x87_" + name)
    settings = _choice(_MODELS, model, "model"), _choice(_ROUNDINGS, rounding, "rounding")
    _check(function(*(F80(x)._bytes for x in operands), *settings, *outs), name)
    values = tuple(F80(bytes(out)) for out in outs)
    return values if results > 1 else values[0]


def ln(x, model):
    """The natural logarithm: FLDLN2, FYL2X."""
    return _of_floats("ln", x, model=model)


def log2(x, model):
    """The logarithm to base 2: FLD1, FYL2X."""
    return _of_floats("log2", x, model=model)


def log10(x, model):
    """The logarithm to base 10: FLDLG2, FYL2X."""
    return _of_floats("log10", x, model=model)


def atan(x, model):
    """The arctangent: FLD1, FPATAN."""
    return _of_floats("atan", x, model=model)


def atan2(y, x, model):
    """The angle of the point (x, y): FPATAN."""
    return _of_floats("atan2", y, x, model=model)


def tan(x, model):
    """The tangent of x radians: FPTAN, for x below 2**63 in size."""
    return _of_floats("tan", x, model=model)


def sin(x, model):
    """The sine of x radians: FSIN. Not modelled for AMD."""
    return _of_floats("sin", x, model=model)


def cos(x, model):
    """The cosine of x radians: FCOS. Not modelled for AMD."""
    return _of_floats("cos", x, model=model)


def f2xm1(x, model, rounding="nearest"):
    """2**x - 1, for x from -1 to 1."""
    return _instruction("f2xm1", x, model=model, rounding=rounding)


def fyl2x(y, x, model, rounding="nearest"):
    """y * log2(x)."""
    return _instruction("fyl2x", y, x, model=model, rounding=rounding)


def fyl2xp1(y, x, model, rounding="nearest"):
    """y * log2(x + 1), for x near 0. Not modelled for AMD."""
    return _instruction("fyl2xp1", y, x, model=model, rounding=rounding)


def fpatan(y, x, model, rounding="nearest"):
    """The angle of the point (x, y) in radians."""
    return _instruction("fpatan", y, x, model=model, rounding=rounding)


def fptan(x, model, rounding="nearest"):
    """The tangent of x radians."""
    return _instruction("fptan", x, model=model, rounding=rounding)


def fsin(x, model, rounding="nearest"):
    """The sine of x radians. Not modelled for AMD."""
    return _instruction("fsin", x, model=model, rounding=rounding)


def fcos(x, model, rounding="nearest"):
    """The cosine of x radians. Not modelled for AMD."""
    return _instruction("fcos", x, model=model, rounding=rounding)


def fsincos(x, model, rounding="nearest"):
    """The sine and the cosine of x radians. Not modelled for AMD."""
    return _instruction("fsincos", x, model=model, rounding=rounding, results=2)
