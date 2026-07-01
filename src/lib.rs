// strainforge: mechanics-of-materials basics for linear-elastic solids.
//
// Everything below is small-strain, uniaxial, isotropic and linear. Once you
// leave the proportional region of the stress-strain curve none of this holds,
// so treat yield strength as a hard ceiling and keep a factor of safety.
//
// Base SI units: stress and modulus in pascals, force in newtons, area in m²,
// length in m, temperature in kelvin (or °C — only differences appear).

/// A linear-elastic material described by the handful of properties we need.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Material {
    /// Young's modulus E, Pa.
    pub youngs_modulus: f64,
    /// Yield strength, Pa. The stress beyond which we stop trusting the model.
    pub yield_strength: f64,
    /// Linear coefficient of thermal expansion, 1/K.
    pub alpha: f64,
}

impl Material {
    /// A rough structural-steel stand-in: E = 200 GPa, σy = 250 MPa,
    /// α = 12e-6 /K. Convenient for examples and tests.
    pub fn mild_steel() -> Self {
        Material {
            youngs_modulus: 200e9,
            yield_strength: 250e6,
            alpha: 12e-6,
        }
    }
}

/// Normal (axial) stress: σ = F / A. Force in N, area in m² → pascals.
pub fn axial_stress(force: f64, area: f64) -> f64 {
    force / area
}

/// Engineering strain from a length change: ε = ΔL / L₀ (dimensionless).
pub fn strain(delta_length: f64, original_length: f64) -> f64 {
    delta_length / original_length
}

/// Hooke's law, stress from strain: σ = E ε.
pub fn hooke_stress(e: f64, strain: f64) -> f64 {
    e * strain
}

/// Hooke's law, strain from stress: ε = σ / E.
pub fn hooke_strain(e: f64, stress: f64) -> f64 {
    stress / e
}

/// Axial elongation of a bar under a static load.
///
///   ΔL = F L / (A E)
pub fn elongation(force: f64, length: f64, area: f64, e: f64) -> f64 {
    force * length / (area * e)
}

/// Free thermal expansion of a bar: ΔL = α L ΔT. Positive ΔT lengthens it.
pub fn thermal_expansion(alpha: f64, length: f64, delta_t: f64) -> f64 {
    alpha * length * delta_t
}

/// Thermal stress in a *fully restrained* bar (both ends fixed, so it cannot
/// expand): σ = −E α ΔT. Heating a restrained bar puts it in compression,
/// hence the sign.
pub fn thermal_stress(e: f64, alpha: f64, delta_t: f64) -> f64 {
    -e * alpha * delta_t
}

/// Factor of safety = yield strength / applied stress. A value below 1 means
/// the part is (predicted to be) past yield.
pub fn factor_of_safety(yield_strength: f64, applied_stress: f64) -> f64 {
    yield_strength / applied_stress
}

/// Peak bending stress in a straight beam from the flexure formula
///
///   σ = M c / I
///
/// where `moment` is the internal bending moment (N·m), `c` the distance from
/// the neutral axis to the outer fibre (m), and `i` the second moment of area
/// of the cross-section (m⁴).
pub fn bending_stress(moment: f64, c: f64, i: f64) -> f64 {
    moment * c / i
}

/// Second moment of area of a solid rectangular section about its centroidal
/// axis: I = b h³ / 12. `b` is the width, `h` the height (the dimension in the
/// bending direction).
pub fn rect_second_moment(b: f64, h: f64) -> f64 {
    b * h.powi(3) / 12.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stress_of_a_loaded_rod() {
        // 10 kN over 1 cm² (1e-4 m²) → 100 MPa.
        let s = axial_stress(10_000.0, 1e-4);
        assert!((s - 100e6).abs() < 1.0);
    }

    #[test]
    fn hooke_roundtrip() {
        let e = 70e9; // aluminium-ish
        let eps = 0.001;
        let sigma = hooke_stress(e, eps);
        assert!((hooke_strain(e, sigma) - eps).abs() < 1e-15);
    }

    #[test]
    fn elongation_matches_hooke() {
        // ΔL from formula must agree with ε·L where ε = σ/E.
        let (f, l, a, e) = (5000.0, 2.0, 2e-4, 200e9);
        let dl = elongation(f, l, a, e);
        let eps = hooke_strain(e, axial_stress(f, a));
        assert!((dl - eps * l).abs() < 1e-12);
    }

    #[test]
    fn restrained_bar_goes_into_compression() {
        // Heat a fully-restrained steel bar by 50 K: σ = −E α ΔT.
        let m = Material::mild_steel();
        let s = thermal_stress(m.youngs_modulus, m.alpha, 50.0);
        // 200e9 * 12e-6 * 50 = 120 MPa, compressive.
        assert!(s < 0.0);
        assert!((s + 120e6).abs() < 1.0);
    }

    #[test]
    fn free_expansion_positive_for_heating() {
        let m = Material::mild_steel();
        let dl = thermal_expansion(m.alpha, 10.0, 30.0);
        // 12e-6 * 10 * 30 = 3.6 mm.
        assert!((dl - 0.0036).abs() < 1e-9);
    }

    #[test]
    fn safety_factor_flags_yield() {
        let m = Material::mild_steel();
        // Below yield → FoS > 1; above yield → FoS < 1.
        assert!(factor_of_safety(m.yield_strength, 125e6) > 1.9);
        assert!(factor_of_safety(m.yield_strength, 300e6) < 1.0);
    }

    #[test]
    fn bending_stress_of_a_rectangular_beam() {
        // b=0.05 m, h=0.1 m → I = 0.05*0.001/12 = 4.16667e-6 m⁴.
        let i = rect_second_moment(0.05, 0.1);
        assert!((i - 4.166_666_666_7e-6).abs() < 1e-12);
        // M=1000 N·m, c=h/2=0.05 → σ = 1000*0.05/I = 12.0 MPa.
        let sigma = bending_stress(1000.0, 0.05, i);
        assert!((sigma - 12.0e6).abs() < 1e3);
    }
}
