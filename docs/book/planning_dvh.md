# Chapter 15 — Dose-Volume Histograms

<!-- generated-figure-start -->
![Figure 15.1 — Dose-Volume Histograms](figures/ch15/fig01_15_dose_volume_histograms.svg)
*Figure 15.1 — Dose-Volume Histograms*
<!-- generated-figure-end -->

The DVH summarises the volumetric dose distribution of a target or organ:

```text
use aequitas::systems::si::{quantities::AbsorbedDose, units::Gray};
use helios_analysis::Dvh;

let dvh = Dvh::from_volume(&dose);
let d95 = dvh.d95(); // typed dose
let v20 = dvh.volume_fraction_at_dose(AbsorbedDose::from_unit::<Gray>(20.0));
```

## Cumulative DVH

The cumulative DVH V(d) gives the fraction of voxels receiving dose ≥ d:

```text
V(d) = |{r : D(r) ≥ d}| / |Volume|
```

## Coverage and sampling

Each sample represents the same physical volume. For an aligned ROI mask,
use `Dvh::from_volume_masked`. When a caller has already selected the voxels,
`Dvh::from_samples` takes ownership of the Aequitas dose vector and returns
`None` for empty or nonfinite input. Callers must handle missing coverage
before interpreting the resulting DVH.

D95 is the largest threshold met by at least 95% of observations. For
nineteen samples at 60 Gy and one at 10 Gy, D95 is 60 Gy. Tyche computes
the upper-tail rank using exact integers. Whole percentages represent
decimal ratios. Other input fractions use their binary value. Vx and the
homogeneity index return Aequitas `Dimensionless` values. Use
`into_base()` for display as a fraction.

## Clinical Metrics

| Metric | Meaning | Typical constraint |
|---|---|---|
| D95 | Dose to 95% of volume | ≥ 95% prescription dose (target) |
| D2 | Dose to hottest 2% | ≤ 107% prescription dose |
| V20 | Volume receiving 20 Gy | ≤ 35% (lung SBRT) |

## Further Reading

- [Example: Tomotherapy Workflow](examples/tomotherapy_workflow.md)
- [Gamma Index and Plan Verification](planning_gamma.md)
