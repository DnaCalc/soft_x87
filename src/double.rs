//! Logarithms and angles of ordinary numbers, as a program gets them that uses one x87 instruction
//! and stores the 80-bit result as an `f64`. It is rounded twice on the way, to nearest both times.
//!
//! There is no `exp`: it takes several instructions, and programs differ in which.
//! `examples/exponential.rs` shows one way.
use crate::{F80, Model, NotModelled, Rounding, fcos, fpatan, fptan, fsin, fyl2x};

const N: Rounding = Rounding::Nearest;

/// ln `x`: `FLDLN2`, `FYL2X`.
pub fn ln(x: f64, model: Model) -> f64 {
    logarithm(F80::LN_2, x, model)
}

/// log2 of `x`: `FLD1`, `FYL2X`.
pub fn log2(x: f64, model: Model) -> f64 {
    logarithm(F80::ONE, x, model)
}

/// log10 of `x`: `FLDLG2`, `FYL2X`.
pub fn log10(x: f64, model: Model) -> f64 {
    logarithm(F80::LOG10_2, x, model)
}

/// The arctangent of `x`: `FLD1`, `FPATAN`.
pub fn atan(x: f64, model: Model) -> f64 {
    angle(F80::from_f64(x), F80::ONE, model)
}

/// The angle of the point (`x`, `y`): `FPATAN`. The operands are in C's order.
pub fn atan2(y: f64, x: f64, model: Model) -> f64 {
    angle(F80::from_f64(y), F80::from_f64(x), model)
}

/// The tangent of `x` radians: `FPTAN`, for `x` below 2^63 in size.
pub fn tan(x: f64, model: Model) -> Result<f64, NotModelled> {
    fptan(F80::from_f64(x), model, N).map(F80::to_f64)
}

/// The sine of `x` radians: `FSIN`. The limits of [`fsin`] apply: there is no AMD model of it.
pub fn sin(x: f64, model: Model) -> Result<f64, NotModelled> {
    fsin(F80::from_f64(x), model, N).map(F80::to_f64)
}

/// The cosine of `x` radians: `FCOS`. The limits of [`fsin`] apply: there is no AMD model of it.
pub fn cos(x: f64, model: Model) -> Result<f64, NotModelled> {
    fcos(F80::from_f64(x), model, N).map(F80::to_f64)
}

fn logarithm(y: F80, x: f64, model: Model) -> f64 {
    fyl2x(y, F80::from_f64(x), model, N).expect("every model covers this instruction").to_f64()
}

fn angle(y: F80, x: F80, model: Model) -> f64 {
    fpatan(y, x, model, N).expect("every model covers this instruction").to_f64()
}
