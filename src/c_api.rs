//! The same functions for C and for WebAssembly. `include/soft_x87.h` describes them.
use crate::{F80, Model, NotModelled, Rounding, double};

const OK: i32 = 0;
const NOT_MODELLED: i32 = 1;
const BAD_ARGUMENT: i32 = 2;

fn model(number: i32) -> Option<Model> {
    [Model::Intel, Model::Amd, Model::Rounded].get(usize::try_from(number).ok()?).copied()
}

fn rounding(number: i32) -> Option<Rounding> {
    let all = [Rounding::Nearest, Rounding::Down, Rounding::Up, Rounding::TowardZero];
    all.get(usize::try_from(number).ok()?).copied()
}

/// # Safety
/// Each operand must be null or point to ten bytes, and each result must be null or point to room for them.
unsafe fn call<const N: usize, const M: usize>(
    operands: [*const [u8; 10]; N],
    results: [*mut [u8; 10]; M],
    function: impl FnOnce([F80; N]) -> Option<Result<[F80; M], NotModelled>>,
) -> i32 {
    if operands.iter().any(|x| x.is_null()) || results.iter().any(|x| x.is_null()) {
        return BAD_ARGUMENT;
    }
    // SAFETY: none is null, and the caller vouches for ten bytes behind each.
    let operands = operands.map(|x| F80::from_bytes(unsafe { x.read() }));
    match function(operands) {
        None => BAD_ARGUMENT,
        Some(Err(NotModelled)) => NOT_MODELLED,
        Some(Ok(values)) => {
            for (place, value) in results.into_iter().zip(values) {
                // SAFETY: as above.
                unsafe { place.write(value.to_bytes()) };
            }
            OK
        }
    }
}

macro_rules! instructions {
    ($($name:ident = $function:path, ($($operand:ident),+);)+) => {$(
        /// # Safety
        /// Each pointer must be null or point to ten bytes.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($operand: *const [u8; 10],)+ model: i32, rounding: i32, result: *mut [u8; 10]) -> i32 {
            // SAFETY: the caller's promise is the same.
            unsafe { call([$($operand),+], [result], |[$($operand),+]| Some($function($($operand,)+ self::model(model)?, self::rounding(rounding)?).map(|x| [x]))) }
        }
    )+};
}

macro_rules! arithmetic {
    ($($name:ident = $function:path, ($($operand:ident),+);)+) => {$(
        /// # Safety
        /// Each pointer must be null or point to ten bytes.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($operand: *const [u8; 10],)+ rounding: i32, result: *mut [u8; 10]) -> i32 {
            // SAFETY: the caller's promise is the same.
            unsafe { call([$($operand),+], [result], |[$($operand),+]| Some(Ok([$function($($operand,)+ self::rounding(rounding)?)]))) }
        }
    )+};
}

macro_rules! doubles {
    ($($name:ident = $function:expr, ($($operand:ident),+);)+) => {$(
        /// # Safety
        /// `result` must be null or point to a double.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($operand: f64,)+ model: i32, result: *mut f64) -> i32 {
            let Some(model) = self::model(model) else { return BAD_ARGUMENT };
            if result.is_null() {
                return BAD_ARGUMENT;
            }
            match $function($($operand,)+ model) {
                // SAFETY: not null, and the caller vouches for it.
                Ok(value) => unsafe { result.write(value) },
                Err(NotModelled) => return NOT_MODELLED,
            }
            OK
        }
    )+};
}

instructions! {
    soft_x87_f2xm1 = crate::f2xm1, (x);
    soft_x87_fyl2x = crate::fyl2x, (y, x);
    soft_x87_fyl2xp1 = crate::fyl2xp1, (y, x);
    soft_x87_fpatan = crate::fpatan, (y, x);
    soft_x87_fptan = crate::fptan, (x);
    soft_x87_fsin = crate::fsin, (x);
    soft_x87_fcos = crate::fcos, (x);
}

/// # Safety
/// Each pointer must be null or point to ten bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn soft_x87_fsincos(x: *const [u8; 10], model: i32, rounding: i32, sine: *mut [u8; 10], cosine: *mut [u8; 10]) -> i32 {
    let answer = |[x]: [F80; 1]| Some(crate::fsincos(x, self::model(model)?, self::rounding(rounding)?).map(|(s, c)| [s, c]));
    // SAFETY: the caller's promise is the same.
    unsafe { call([x], [sine, cosine], answer) }
}

arithmetic! {
    soft_x87_add = F80::add, (a, b);
    soft_x87_sub = F80::sub, (a, b);
    soft_x87_mul = F80::mul, (a, b);
    soft_x87_div = F80::div, (a, b);
    soft_x87_sqrt = F80::sqrt, (x);
    soft_x87_round_to_integer = F80::round_to_integer, (x);
}

/// # Safety
/// Each pointer must be null or point to ten bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn soft_x87_scale(x: *const [u8; 10], n: i32, rounding: i32, result: *mut [u8; 10]) -> i32 {
    // SAFETY: the caller's promise is the same.
    unsafe { call([x], [result], |[x]| Some(Ok([x.scale(n, self::rounding(rounding)?)]))) }
}

doubles! {
    soft_x87_ln = |x, m| Ok(double::ln(x, m)), (x);
    soft_x87_log2 = |x, m| Ok(double::log2(x, m)), (x);
    soft_x87_log10 = |x, m| Ok(double::log10(x, m)), (x);
    soft_x87_atan = |x, m| Ok(double::atan(x, m)), (x);
    soft_x87_atan2 = |y, x, m| Ok(double::atan2(y, x, m)), (y, x);
    soft_x87_tan = double::tan, (x);
    soft_x87_sin = double::sin, (x);
    soft_x87_cos = double::cos, (x);
}

/// # Safety
/// `result` must be null or point to ten bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn soft_x87_from_double(x: f64, result: *mut [u8; 10]) -> i32 {
    // SAFETY: the caller's promise is the same.
    unsafe { call([], [result], |[]| Some(Ok([F80::from_f64(x)]))) }
}

/// # Safety
/// `x` must be null or point to ten bytes, and `result` must be null or point to a double.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn soft_x87_to_double(x: *const [u8; 10], rounding: i32, result: *mut f64) -> i32 {
    let Some(rounding) = self::rounding(rounding) else { return BAD_ARGUMENT };
    if x.is_null() || result.is_null() {
        return BAD_ARGUMENT;
    }
    // SAFETY: neither is null, and the caller vouches for them.
    unsafe { result.write(F80::from_bytes(x.read()).to_f64_rounded(rounding)) };
    OK
}

/// Sixty-four bytes for JavaScript to put operands and results in.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn soft_x87_scratch() -> *mut u8 {
    #[repr(align(8))]
    struct Scratch(#[allow(dead_code)] [u8; 64]);
    static mut SCRATCH: Scratch = Scratch([0; 64]);
    &raw mut SCRATCH as *mut u8
}
