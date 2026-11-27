//! Modified Simandoux water saturation and the Archie clean-sand limit.
//!
//! Companion for:
//! https://medium.com/@kyle-t-jones/simandoux-water-saturation-adding-shale-conductivity-with-rust-71b10868a6a5

/// Archie formation factor, `F = a / phi^m`.
#[must_use]
pub fn formation_factor(phi: f64, a: f64, m: f64) -> Option<f64> {
    if phi <= 0.0 || !phi.is_finite() {
        return None;
    }
    Some(a / phi.powf(m))
}

/// Archie water saturation for clean formations.
///
/// `S_w = ( a * R_w / (phi^m * R_t) )^(1/n)`
#[must_use]
pub fn archie(phi: f64, rt: f64, rw: f64, a: f64, m: f64, n: f64) -> Option<f64> {
    if phi <= 0.0 || rt <= 0.0 || rw <= 0.0 || n <= 0.0 {
        return None;
    }
    if !(phi.is_finite() && rt.is_finite() && rw.is_finite()) {
        return None;
    }
    Some((a * rw / (phi.powf(m) * rt)).powf(1.0 / n))
}

/// Modified Simandoux water saturation (`n = 2` closed form).
///
/// Conductivity model:
/// `1/R_t = (V_sh * S_w)/R_sh + (phi^m * S_w^2)/(a * R_w)`
///
/// The original 1963 form omits `S_w` on the shale term and can have no real
/// solution once that term exceeds total conductivity. This modified form is
/// the one used in the article series.
#[must_use]
pub fn simandoux_modified(
    phi: f64,
    rt: f64,
    vsh: f64,
    rsh: f64,
    rw: f64,
    a: f64,
    m: f64,
) -> Option<f64> {
    if phi <= 0.0 || rt <= 0.0 || rw <= 0.0 || rsh <= 0.0 {
        return None;
    }
    let big_a = phi.powf(m) / (a * rw);
    if big_a.abs() < f64::EPSILON {
        return None;
    }
    let big_b = vsh / rsh;
    let big_c = 1.0 / rt;
    let disc = big_b * big_b + 4.0 * big_a * big_c;
    if disc < 0.0 {
        return None;
    }
    Some((-big_b + disc.sqrt()) / (2.0 * big_a))
}
