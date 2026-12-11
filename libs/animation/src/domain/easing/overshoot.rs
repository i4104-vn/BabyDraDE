use common::constants::visual::animation::{
    CURVE_BACK_C1, CURVE_BACK_C2, CURVE_BACK_C3, CURVE_BOUNCE_D1, CURVE_BOUNCE_N1,
    CURVE_SOFT_BACK_C1, CURVE_SOFT_BACK_C3,
};
use std::f64::consts::PI;

#[inline]
pub fn ease_out_back_soft(t: f64) -> f64 {
    1.0 + CURVE_SOFT_BACK_C3 * (t - 1.0).powi(3) + CURVE_SOFT_BACK_C1 * (t - 1.0).powi(2)
}

#[inline]
pub fn ease_in_back(t: f64) -> f64 {
    (CURVE_BACK_C3 * t * t * t) - (CURVE_BACK_C1 * t * t)
}

#[inline]
pub fn ease_out_back(t: f64) -> f64 {
    let p = 1.0 - t;
    1.0 - ((CURVE_BACK_C3 * p * p * p) - (CURVE_BACK_C1 * p * p))
}

#[inline]
pub fn ease_in_out_back(t: f64) -> f64 {
    if t < 0.5 {
        let t2 = 2.0 * t;
        (t2 * t2 * ((CURVE_BACK_C2 + 1.0) * t2 - CURVE_BACK_C2)) * 0.5
    } else {
        let p = 2.0 - 2.0 * t;
        1.0 - (p * p * ((CURVE_BACK_C2 + 1.0) * p - CURVE_BACK_C2)) * 0.5
    }
}

#[inline]
pub fn ease_in_elastic(t: f64) -> f64 {
    match true {
        _ if t == 0.0 => 0.0,
        _ if t == 1.0 => 1.0,
        _ => {
            let c4 = (2.0 * PI) / 3.0;
            -((2.0f64).powf(10.0 * t - 10.0)) * ((t * 10.0 - 10.75) * c4).sin()
        }
    }
}

#[inline]
pub fn ease_out_elastic(t: f64) -> f64 {
    match true {
        _ if t == 0.0 => 0.0,
        _ if t == 1.0 => 1.0,
        _ => {
            let c4 = (2.0 * PI) / 3.0;
            (2.0f64).powf(-10.0 * t) * ((t * 10.0 - 0.75) * c4).sin() + 1.0
        }
    }
}

#[inline]
pub fn ease_in_out_elastic(t: f64) -> f64 {
    match true {
        _ if t == 0.0 => 0.0,
        _ if t == 1.0 => 1.0,
        _ => {
            let c5 = (2.0 * PI) / 4.5;
            if t < 0.5 {
                -0.5 * ((2.0f64).powf(20.0 * t - 10.0)) * ((20.0 * t - 11.125) * c5).sin()
            } else {
                0.5 * ((2.0f64).powf(-20.0 * t + 10.0)) * ((20.0 * t - 11.125) * c5).sin() + 1.0
            }
        }
    }
}

#[inline]
pub fn ease_out_bounce(t: f64) -> f64 {
    match true {
        _ if t < 1.0 / CURVE_BOUNCE_D1 => CURVE_BOUNCE_N1 * t * t,
        _ if t < 2.0 / CURVE_BOUNCE_D1 => {
            let t = t - 1.5 / CURVE_BOUNCE_D1;
            CURVE_BOUNCE_N1 * t * t + 0.75
        }
        _ if t < 2.5 / CURVE_BOUNCE_D1 => {
            let t = t - 2.25 / CURVE_BOUNCE_D1;
            CURVE_BOUNCE_N1 * t * t + 0.9375
        }
        _ => {
            let t = t - 2.625 / CURVE_BOUNCE_D1;
            CURVE_BOUNCE_N1 * t * t + 0.984375
        }
    }
}

#[inline]
pub fn ease_in_bounce(t: f64) -> f64 {
    1.0 - ease_out_bounce(1.0 - t)
}

#[inline]
pub fn ease_in_out_bounce(t: f64) -> f64 {
    if t < 0.5 {
        (1.0 - ease_out_bounce(1.0 - 2.0 * t)) * 0.5
    } else {
        (1.0 + ease_out_bounce(2.0 * t - 1.0)) * 0.5
    }
}
