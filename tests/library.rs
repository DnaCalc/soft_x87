//! What the library declines, the rounded value, and the functions on ordinary numbers.
use soft_x87::*;

const N: Rounding = Rounding::Nearest;

#[test]
fn an_answer_that_no_processor_gives_is_declined() {
    let far = F80::from_f64(1e19);
    for model in [Model::Intel, Model::Amd, Model::Rounded] {
        assert_eq!(fptan(far, model, N), Err(NotModelled));
        assert_eq!(fsin(far, model, N), Err(NotModelled));
        assert_eq!(fsincos(far, model, N), Err(NotModelled));
        assert_eq!(double::tan(1e19, model), Err(NotModelled));
    }
    assert_eq!(f2xm1(F80::from_f64(1.5), Model::Rounded, N), Err(NotModelled));
}

#[test]
fn amd_has_no_model_of_four_instructions() {
    let x = F80::from_f64(0.1);
    for x in [x, F80::from_f64(0.0), F80::from_f64(f64::INFINITY)] {
        assert_eq!(fsin(x, Model::Amd, N), Err(NotModelled));
        assert_eq!(fcos(x, Model::Amd, N), Err(NotModelled));
        assert_eq!(fsincos(x, Model::Amd, N), Err(NotModelled));
        assert_eq!(fyl2xp1(x, x, Model::Amd, N), Err(NotModelled));
    }
}

#[test]
fn the_rounded_value_of_small_and_special_numbers() {
    let (one, zero, least) = (F80::ONE, F80::from_f64(0.0), F80::from_parts(0, 1));
    let model = Model::Rounded;
    assert_eq!(f2xm1(one, model, N), Ok(one));
    assert_eq!(fyl2x(one, F80::from_f64(8.0), model, N), Ok(F80::from_f64(3.0)));
    assert_eq!(fyl2x(one, one, model, N), Ok(zero));
    assert_eq!(fpatan(least, F80::from_f64(3.0), model, N), Ok(zero));
    assert_eq!(fpatan(least, F80::from_f64(3.0), model, Rounding::Up), Ok(least));
    // ln 2 of the smallest number is more than half of it.
    assert_eq!(f2xm1(least, model, N), Ok(least));
    assert_eq!(fsincos(zero, model, N), Ok((zero, one)));
    assert_eq!(double::sin(0.5, model), Ok(0.479425538604203));
}

#[test]
fn the_rounded_value_follows_the_true_tangent() {
    let true_tangent = double::tan(1e15, Model::Rounded).unwrap();
    assert!((true_tangent - 1e15f64.tan()).abs() < 1e-12);
    assert_ne!(double::tan(1e15, Model::Amd).unwrap(), true_tangent);
}

#[test]
fn ordinary_functions_at_their_ends() {
    for model in [Model::Intel, Model::Amd, Model::Rounded] {
        assert_eq!(double::ln(0.0, model), f64::NEG_INFINITY);
        assert_eq!(double::ln(f64::INFINITY, model), f64::INFINITY);
        assert!(double::ln(-1.0, model).is_nan());
        assert!(double::ln(f64::NAN, model).is_nan());
        assert_eq!(double::log2(f64::from_bits(1), model), -1074.0);
        assert_eq!(double::log10(1000.0, model), 3.0);
        assert_eq!(double::atan(f64::INFINITY, model), std::f64::consts::FRAC_PI_2);
        assert_eq!(double::atan2(0.0, -1.0, model), std::f64::consts::PI);
        assert!(double::tan(f64::INFINITY, model).unwrap().is_nan());
        assert_eq!(double::tan(-0.0, model).unwrap().to_bits(), (-0.0f64).to_bits());
    }
}

#[test]
fn an_f64_survives_the_way_through_80_bits() {
    for x in [0.1, -3.5e300, f64::MIN_POSITIVE, f64::from_bits(1), f64::MAX, -0.0, f64::NEG_INFINITY] {
        assert_eq!(F80::from_f64(x).to_f64().to_bits(), x.to_bits());
    }
    assert_eq!(F80::ONE.to_string(), "3fff:8000000000000000");
    let third = F80::ONE.div(F80::from_f64(3.0), N);
    assert_eq!(third.to_f64_rounded(Rounding::Down), 0.3333333333333333);
    assert_eq!(third.to_f64_rounded(Rounding::Up), 0.33333333333333337);
}
