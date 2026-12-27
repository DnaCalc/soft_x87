//! The x87 in software, with the last bits of an Intel or an AMD processor.
//!
//! The x87 is the part of a PC processor that calculates with 80-bit numbers. Its instructions for
//! logarithms, powers of 2, tangents and arctangents are not specified to the last bit, and Intel's
//! and AMD's processors sometimes give different ones. This library gives either maker's answer on
//! any machine, in ordinary integer arithmetic.
//!
//! ```
//! use soft_x87::{Model, double};
//!
//! assert_eq!(double::ln(121.78, Model::Intel), 4.802216138180428);
//! assert_eq!(double::ln(121.78, Model::Amd), 4.8022161381804285);
//! ```
//!
//! * [`double`] has the logarithms and angles of ordinary `f64` numbers, each from one instruction.
//! * [`fyl2x`], [`f2xm1`], [`fpatan`], [`fptan`], [`fsin`], [`fcos`], [`fsincos`] and [`fyl2xp1`] are the
//!   instructions themselves, on 80-bit numbers ([`F80`]).
//! * [`F80::add`] and its neighbours are the 80-bit arithmetic to combine them with. There the two
//!   makers agree.
//!
//! The README says how close the models are and how that was measured.

#![forbid(unsafe_op_in_unsafe_fn)]

mod arithmetic;
mod c_api;
pub mod double;
#[allow(dead_code)]
mod models;
mod special;

use models::{Exact128, Ext80};
use std::fmt;

/// An 80-bit number, as the x87's registers hold it: a sign, a 15-bit exponent and a 64-bit
/// significand whose top bit is written out.
///
/// `==` compares the bits, so a NaN equals itself and 0 differs from -0.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct F80([u8; 10]);

impl F80 {
    /// 1, as `FLD1` loads it.
    pub const ONE: F80 = F80::from_parts(0x3fff, 0x8000_0000_0000_0000);
    /// pi, as `FLDPI` loads it when rounding to nearest. The same holds for the next four.
    pub const PI: F80 = F80::from_parts(0x4000, 0xc90f_daa2_2168_c235);
    /// ln 2, as `FLDLN2` loads it.
    pub const LN_2: F80 = F80::from_parts(0x3ffe, 0xb172_17f7_d1cf_79ac);
    /// log10 of 2, as `FLDLG2` loads it.
    pub const LOG10_2: F80 = F80::from_parts(0x3ffd, 0x9a20_9a84_fbcf_f799);
    /// log2 of e, as `FLDL2E` loads it.
    pub const LOG2_E: F80 = F80::from_parts(0x3fff, 0xb8aa_3b29_5c17_f0bc);
    /// log2 of 10, as `FLDL2T` loads it.
    pub const LOG2_10: F80 = F80::from_parts(0x4000, 0xd49a_784b_cd1b_8afe);

    /// From the ten bytes that `FSTP tbyte` stores, lowest first.
    pub const fn from_bytes(bytes: [u8; 10]) -> F80 {
        F80(bytes)
    }

    /// The ten bytes that `FLD tbyte` loads, lowest first.
    pub const fn to_bytes(self) -> [u8; 10] {
        self.0
    }

    /// From the word with the sign and exponent, and the significand.
    pub const fn from_parts(sign_exponent: u16, significand: u64) -> F80 {
        let [a, b, c, d, e, f, g, h] = significand.to_le_bytes();
        let [i, j] = sign_exponent.to_le_bytes();
        F80([a, b, c, d, e, f, g, h, i, j])
    }

    /// The word with the sign (top bit) and the exponent.
    pub const fn sign_exponent(self) -> u16 {
        u16::from_le_bytes([self.0[8], self.0[9]])
    }

    /// The 64-bit significand.
    pub const fn significand(self) -> u64 {
        let [a, b, c, d, e, f, g, h, ..] = self.0;
        u64::from_le_bytes([a, b, c, d, e, f, g, h])
    }

    /// The same number: every `f64` fits.
    pub fn from_f64(x: f64) -> F80 {
        F80(models::ext_from_f64(x).0)
    }

    /// The nearest `f64`, as `FSTP qword` stores it when rounding to nearest.
    pub fn to_f64(self) -> f64 {
        self.to_f64_rounded(Rounding::Nearest)
    }

    /// The `f64` that `FSTP qword` stores under this rounding.
    pub fn to_f64_rounded(self, rounding: Rounding) -> f64 {
        models::ext_to_f64(&Ext80(self.0), rounding.control_word())
    }

    /// Whether the sign bit is set.
    pub const fn is_negative(self) -> bool {
        self.sign_exponent() >> 15 == 1
    }
}

/// Every `f64` fits.
impl From<f64> for F80 {
    fn from(x: f64) -> F80 {
        F80::from_f64(x)
    }
}

/// Sign and exponent, a colon, and the significand, all in hexadecimal: `3fff:8000000000000000` is 1.
impl fmt::Display for F80 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04x}:{:016x}", self.sign_exponent(), self.significand())
    }
}

impl fmt::Debug for F80 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "F80({self})")
    }
}

/// Whose answer to give.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Model {
    /// As Intel's processors answer. All eight instructions.
    Intel,
    /// As AMD's processors answer. [`f2xm1`], [`fyl2x`], [`fpatan`] and [`fptan`]; the other four
    /// return [`NotModelled`].
    Amd,
    /// The mathematical value rounded once, which no processor promises. It is formed to about
    /// 122 bits, so a value closer than that to a rounding boundary may fall on the wrong side.
    Rounded,
}

/// The x87's rounding control.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Rounding {
    /// To the nearest number, and to the even one from halfway.
    #[default]
    Nearest,
    /// Toward minus infinity.
    Down,
    /// Toward plus infinity.
    Up,
    /// Toward zero.
    TowardZero,
}

impl Rounding {
    /// The control word with this rounding, 64-bit precision and every exception masked.
    fn control_word(self) -> u16 {
        0x033f | (self as u16) << 10
    }
}

/// There is no answer to give: the processors have none, or this library doesn't know it. It never
/// gives an answer that it knows to be another one than the processor's.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NotModelled;

impl fmt::Display for NotModelled {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("not modelled: no answer is known for this instruction, model and operand")
    }
}

impl std::error::Error for NotModelled {}

/// `F2XM1`: 2^x - 1, for `x` from -1 to 1. The processors return a larger `x` unchanged, and minus
/// infinity gives -1. [`Model::Rounded`] declines those.
pub fn f2xm1(x: F80, model: Model, rounding: Rounding) -> Result<F80, NotModelled> {
    if let Some(answer) = special::nan(&[x]) {
        return Ok(answer);
    }
    if x.is_infinite() && x.is_negative() {
        return Ok(F80::from_f64(-1.0));
    }
    if x.is_zero() || x.is_infinite() {
        return Ok(x);
    }
    if x.power() > 0 || x.power() == 0 && !x.is_one() {
        return if model == Model::Rounded { Err(NotModelled) } else { Ok(x) };
    }
    if model == Model::Intel {
        return Ok(F80(models::intel::ext_f2xm1(&Ext80(x.0), rounding.control_word()).0));
    }
    // AMD's processors do form the 1, and fall just short of it if rounding down.
    if x.is_one() && (model != Model::Amd || x.is_negative()) {
        return Ok(if x.is_negative() { F80::from_f64(-0.5) } else { x });
    }
    // So far down the result is x ln 2, which can be scaled.
    let to = x.power().max(SMALL);
    let a = Ext80(x.moved_to(to).0);
    let call = answer(model, move |cw| models::amd::ext_f2xm1(&a, cw), models::exact_f2xm1(&a));
    Ok(special::scaled(call, to - x.power(), rounding))
}

/// `FYL2X`: y · log2(x). This is the x87's general logarithm: with `y` = [`F80::LN_2`] it gives ln x.
/// An `x` below 0 gives the NaN of an invalid operation.
pub fn fyl2x(y: F80, x: F80, model: Model, rounding: Rounding) -> Result<F80, NotModelled> {
    if let Some(answer) = special::nan(&[y, x]) {
        return Ok(answer);
    }
    let cw = rounding.control_word();
    if model == Model::Intel {
        return Ok(F80(models::intel::ext_fyl2x(&Ext80(y.0), &Ext80(x.0), cw).0));
    }
    if !y.is_ordinary() || !x.is_ordinary() || x.is_negative() || x.is_one() {
        return Ok(F80(models::ext_fyl2x(&Ext80(y.0), &Ext80(x.0), cw).0));
    }
    // The result can lie outside the range where the model's own does not.
    let to = y.power().clamp(-16000, 16000);
    let (a, b) = (Ext80(y.moved_to(to).0), Ext80(x.0));
    let call = answer(model, move |cw| models::amd::ext_fyl2x(&a, &b, cw), models::exact_fyl2x(&a, &b));
    Ok(special::scaled(call, to - y.power(), rounding))
}

/// `FYL2XP1`: y · log2(x + 1), for `x` near 0: the manuals allow up to 1 - √½, about 0.29, in size.
/// Not modelled for AMD. [`Model::Rounded`] declines zeros, infinities and larger `x`.
pub fn fyl2xp1(y: F80, x: F80, model: Model, rounding: Rounding) -> Result<F80, NotModelled> {
    if let Some(answer) = special::nan(&[y, x]) {
        return Ok(answer);
    }
    let (a, b) = (Ext80(y.0), Ext80(x.0));
    match model {
        Model::Intel => Ok(F80(models::intel::ext_fyl2xp1(&a, &b, rounding.control_word()).0)),
        Model::Amd => Err(NotModelled),
        Model::Rounded if !y.is_ordinary() || !x.is_ordinary() || x.power() >= -1 => Err(NotModelled),
        Model::Rounded => round(models::exact_fyl2xp1(&a, &b), rounding),
    }
}

/// `FPATAN`: the angle of the point (`x`, `y`) in radians, which is the arctangent of `y / x` in the
/// right quadrant.
pub fn fpatan(y: F80, x: F80, model: Model, rounding: Rounding) -> Result<F80, NotModelled> {
    if let Some(answer) = special::nan(&[y, x]) {
        return Ok(answer);
    }
    let cw = rounding.control_word();
    if model == Model::Intel {
        return Ok(F80(models::intel::ext_fpatan(&Ext80(y.0), &Ext80(x.0), cw).0));
    }
    if !y.is_ordinary() || !x.is_ordinary() {
        return Ok(F80(models::ext_fpatan(&Ext80(y.0), &Ext80(x.0), cw).0));
    }
    // Only y / x counts. If it is very small and x above 0, it is the result, and can be scaled.
    let ratio = y.power() - x.power();
    let to = if ratio < SMALL && !x.is_negative() { SMALL } else { ratio };
    let (y, x) = if to.abs() < 16000 { (y.moved_to(to), x.moved_to(0)) } else { (y, x) };
    let (a, b) = (Ext80(y.0), Ext80(x.0));
    let call = answer(model, move |cw| models::amd::ext_fpatan(&a, &b, cw), models::exact_fpatan(&a, &b));
    Ok(special::scaled(call, to - ratio, rounding))
}

/// `FPTAN`: the tangent of `x` radians, for `x` below 2^63 in size. From there on the processors
/// give no answer, and this declines. The 1 that the instruction puts on the stack as well is left out.
///
/// The processors reduce a large angle with a value of pi that has 66 bits, so their answers move
/// away from the true tangent as `x` grows. The Intel and AMD models do the same.
/// [`Model::Rounded`] uses enough of pi to stay with the true tangent.
pub fn fptan(x: F80, model: Model, rounding: Rounding) -> Result<F80, NotModelled> {
    if let Some(answer) = special::angle(x)? {
        return Ok(answer);
    }
    if x.is_zero() {
        return Ok(x);
    }
    if model == Model::Intel {
        return Ok(F80(models::intel::ext_tan(&Ext80(x.0), rounding.control_word()).0));
    }
    let to = x.power().max(SMALL);
    let a = Ext80(x.moved_to(to).0);
    let call = answer(model, move |cw| models::amd::ext_tan(&a, cw), models::exact_tan(&a));
    Ok(special::scaled(call, to - x.power(), rounding))
}

/// `FSIN`: the sine of `x` radians, for `x` below 2^63 in size, with the pi of [`fptan`].
/// Not modelled for AMD. [`Model::Rounded`] declines from 1 in size.
pub fn fsin(x: F80, model: Model, rounding: Rounding) -> Result<F80, NotModelled> {
    trigonometric(x, model, rounding, models::intel::ext_sin, models::exact_sin, x)
}

/// `FCOS`: the cosine of `x` radians. The limits of [`fsin`] apply.
pub fn fcos(x: F80, model: Model, rounding: Rounding) -> Result<F80, NotModelled> {
    trigonometric(x, model, rounding, models::intel::ext_cos, models::exact_cos, F80::ONE)
}

/// `FSINCOS`: the sine and the cosine of `x` radians, in this order. The limits of [`fsin`] apply.
/// On Intel's processors these are not always the results of [`fsin`] and [`fcos`].
pub fn fsincos(x: F80, model: Model, rounding: Rounding) -> Result<(F80, F80), NotModelled> {
    if model != Model::Intel {
        return Ok((fsin(x, model, rounding)?, fcos(x, model, rounding)?));
    }
    if let Some(answer) = special::angle(x)? {
        return Ok((answer, answer));
    }
    let (sine, cosine) = models::intel::ext_sincos(&Ext80(x.0), rounding.control_word());
    Ok((F80(sine.0), F80(cosine.0)))
}

/// The leading bit of numbers so small that 2^x - 1, the tangent and the arctangent can be
/// scaled by powers of 2.
const SMALL: i32 = -200;

fn trigonometric(
    x: F80,
    model: Model,
    rounding: Rounding,
    intel: fn(&Ext80, u16) -> Ext80,
    exact: fn(&Ext80) -> Option<Exact128>,
    at_zero: F80,
) -> Result<F80, NotModelled> {
    if let Some(answer) = special::angle(x)? {
        return if model == Model::Amd { Err(NotModelled) } else { Ok(answer) };
    }
    match model {
        Model::Intel => Ok(F80(intel(&Ext80(x.0), rounding.control_word()).0)),
        Model::Rounded if x.is_zero() => Ok(at_zero),
        Model::Rounded if (SMALL..0).contains(&x.power()) => round(exact(&Ext80(x.0)), rounding),
        _ => Err(NotModelled),
    }
}

fn round(value: Option<Exact128>, rounding: Rounding) -> Result<F80, NotModelled> {
    let value = value.ok_or(NotModelled)?;
    // The value has no form for results outside the normal range.
    if !(-16382..16383).contains(&value.exp) {
        return Err(NotModelled);
    }
    Ok(F80(value.round(rounding.control_word()).0))
}

/// AMD's answer or the rounded value, under any rounding.
fn answer(model: Model, amd: impl Fn(u16) -> Ext80, exact: Option<Exact128>) -> impl Fn(Rounding) -> F80 {
    move |rounding| {
        let cw = rounding.control_word();
        F80(match (model, exact) {
            (Model::Rounded, Some(value)) => value.round(cw).0,
            _ => amd(cw).0,
        })
    }
}

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
