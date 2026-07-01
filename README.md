# strainforge

Mechanics-of-materials arithmetic for linear-elastic solids: the stuff you reach
for on the first day of a strength-of-materials course and keep using forever.

- Axial stress `σ = F/A` and engineering strain `ε = ΔL/L₀`
- Hooke's law both directions (`σ = Eε`, `ε = σ/E`)
- Elongation of a loaded bar
- Free thermal expansion and thermal stress in a restrained member
- Factor of safety against yield
- Beam bending stress (`σ = Mc/I`) with a rectangular-section `I` helper

A `Material` struct bundles Young's modulus, yield strength and the thermal
expansion coefficient; `Material::mild_steel()` gives you a sensible default to
play with.

```rust
use strainforge::*;

let m = Material::mild_steel();
let sigma = axial_stress(10_000.0, 1e-4);   // 100 MPa
let fos = factor_of_safety(m.yield_strength, sigma);
assert!(fos > 2.0);
```

## Caveats

Small-strain, uniaxial, isotropic, linear-elastic. This all breaks down past the
yield point — treat `yield_strength` as a wall, not a target.

## License

Apache-2.0. See `LICENSE`.
