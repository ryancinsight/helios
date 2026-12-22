# Example: IGRT Setup Correction via Translation Registration

<!-- generated-figure-start -->
![Figure 8.3 — Example: IGRT Setup Correction via Registration](../figures/ch08/fig03_example_igrt_setup_correction_via_registration.svg)
*Figure 8.3 — Example: IGRT Setup Correction via Registration*
<!-- generated-figure-end -->

**Crate**: `helios-imaging`  
**Run**: `cargo run -p helios-imaging --example mvct_registration`  
**Source**: [`crates/helios-imaging/examples/mvct_registration.rs`](../../../crates/helios-imaging/examples/mvct_registration.rs)

## What This Example Demonstrates

Integer-voxel translation registration for image-guided radiation therapy (IGRT)
on a 32×32×32 synthetic water/bone phantom with a known applied setup error.

| Stage | API | Outcome |
|---|---|---|
| Planning CT | `Volume::from_shape_fn` | 10×10×10 bone insert at centre |
| Shifted daily MVCT | Manual index offset | +3, −2, +1 voxel setup error |
| Registration | `register_translation(&reference, &daily, max_shift)` | Detected shift exact |
| Couch correction | Apply `−detected_shift` | RMSE < 1e-6 cm⁻¹ |

## Key Code Snippet

```text
use helios_imaging::register_translation;

// Max search radius ±5 voxels per axis (covers ≤15 mm at 3 mm resolution)
let detected_shift = register_translation(&reference, &daily, [5, 5, 5])
    .expect("shared grid, finite voxels");
// → [3, -2, 1] exactly matching the applied error

// Index-axis displacement in mm for this axis-aligned, isotropic example.
let displacement_mm: Vec<f64> = detected_shift.iter().map(|&s| s as f64 * voxel_mm).collect();
```

Both translation metrics check the dimensions, spacing, origin and orientation
of the two grids for exact equality. A mismatch returns
`RegistrationError::GridMismatch` before scoring. Resample onto a common
grid first if the two acquisitions differ. Equal voxel counts alone do not
establish alignment. `RegistrationError::Kernel(error)` carries the original
RITK error for an invalid search radius, a non-finite voxel or a search in
which no candidate had a defined metric.

The result is a displacement in fixed-grid index coordinates. For anisotropic
or oblique images the conversion to world coordinates requires each axis's
spacing and the grid rotation. The result is not a couch command.

## Physics Background

Before radiotherapy delivery the patient position is verified with a daily MVCT
and aligned to the planning CT. The whole-voxel translation registrar minimizes
the mean squared intensity difference over the overlap region:

```text
cost(s) = mean_v ( daily(v) − reference(v − s) )²
```

For this textured phantom the exact applied shift produces zero error.
A uniform phantom cannot distinguish shifts over a constant overlap.
Sub-voxel shifts require interpolation (helios H-044b); rotation and deformable
registration scale up through `ritk` mutual-information.

## Book Chapter

[← MVCT and Correction Workflows](../imaging_mvct.md)
