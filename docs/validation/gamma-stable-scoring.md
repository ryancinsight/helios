# Stable gamma numerical qualification

## Contract

Global uses the validated normalization dose; local uses the reference dose and
retains the inclusive low-dose cutoff (below cutoff returns zero). The search
continues to use the bounded index box, world-coordinate voxel centers, same-voxel
seed and borrowed rows. This does not introduce interpolation or change the
definition of the sampled grid. Nonfinite candidates cannot improve the score;
nonfinite reference samples not excluded by the cutoff return infinity.

The normalization uses a native reciprocal in the conservative interval
[epsilon, 1/epsilon]. Otherwise the product is represented by a reciprocal
significand and a separate binary exponent, using Eunomia 0.12.1's provider
methods. Finite opposite-sign dose subtraction that overflows uses half-scaled
operands. A max-scaled norm handles extreme spatial differences and combined
dimensionless residuals. The computed norm is at least its largest component,
so a dose lower bound greater than or equal to the incumbent cannot improve
the computed minimum. This proof concerns the computed candidate score, not
the exact-real argmin when scores differ by rounding error.

The index radius uses direct division before the checked ceiling conversion,
and clamps a positive quotient that rounds to zero to one before grid clipping.
Unrepresentable voxel counts still return the existing typed error.

## Executed independent evidence (2026-12-03)

Python NumPy binary32/binary64 arithmetic experiments, with mpmath at 100 decimal
digits on the represented inputs; no Helios Rust code was executed here.

* Nominal 1% error / 3% criterion: f32 reference scales 1, 1e21, 1e-30
  returned 0.33333302, 0.33333206, 0.33333257 with normalization first.
  The old arithmetic returned 0.33333302, zero, NaN respectively.
* f64 scales 1, 1e200, 1e-200: normalized results approximately 1/3;
  old arithmetic returned the ordinary result and two NaNs.
* Seed 246: 800 synthetic candidate searches per precision, 20 candidates
  each, global and local modes. Zero pruned versus exhaustive mismatches.
  Worst observed relative errors vs high precision: 1.6294261e-7 (f32),
  2.8030728e-16 (f64).
* Seed 2461: 800 further searches per precision, 24 candidates each.
  Scale exponents f32 [-100,-60,0,60,100], f64 [-700,-400,0,400,700].
  Dose and spatial displacement scale together; radius = 2.2*scale,
  DTA = 1.7*scale. Zero computed pruning mismatches, zero high-precision
  radius-membership mismatches across 38,400 comparisons, zero gamma<=1
  classification mismatches. Worst relative errors 1.6286495e-7 (f32),
  2.9625799e-16 (f64). This independent model operates on represented
  displacements, not the grid's transformation implementation.

These are synthetic arithmetic fixtures, not clinical cases, timing results,
or a proof of exact rounding. Sphere-boundary and gamma=1 rounding remain
finite precision decisions; cancellation in rounded world coordinates is
unchanged. Subnormal final values have absolute rather than uniform relative
accuracy; independent rounding of normalized components can affect the
last subnormal bit. Extreme world-coordinate transformation overflow is not
solved by the scoring arithmetic.

## Pending acceptance gates

- [ ] Locked offline all-feature workspace tests including gamma_search,
  both precisions, existing grid/radius tests and pass-rate regression.
- [ ] Formatting, warning-denied Clippy and rustdoc; no new dependencies.
- [ ] Explicit near-boundary sphere and gamma threshold fixtures, including
  neighboring floats and subnormal coordinate/residual cases.
- [ ] Same-host ABBA/BAAB benchmark against PR #248 head, all twelve
  gamma_search workloads, and benchmark smoke. Proposed ordinary-case
  acceptance: median regression no greater than 10% per distinct-volume
  case, report self comparisons separately; investigate any regression.
- [ ] Allocation instrumentation confirms output-only allocation and
  constant-size scalar state; no per-voxel or neighbor-table allocation.
- [ ] Review PR #246/#248 stack integration and rerun required checks on
  final base before merging.

The prior PR #246 speedups and CI results are baseline evidence only and
must not be attributed to this candidate.
