# Changelog

All notable changes to Helios are documented here. Format follows
[Keep a Changelog](https://keepachangelog.com/); versioning is
[SemVer 2.0.0](https://semver.org/). Pre-1.0: minor bumps may break, documented
under a Breaking subsection.

## Unreleased

## helios-planning 0.7.0 and helios-allocator 0.3.0 (unreleased)

### Breaking

The public allocator re-export and planning scratch bounds now use the
provider types selected by Memory 0.18.0-alpha.6. A directly imported
allocator from Memory 0.16 or scratch trait from Arena 0.13 has a different
Rust type identity. Upgrade both Helios crates together. Import the allocator
from `helios_allocator` and the scratch trait from the matching Memory
dependency. Remove direct pins to the prior types. ADR 0018 still assigns
global allocator installation to the application.

### Changed

- [minor] Use Memory's allocator-bound aligned storage for packed influence
  matrices and the temporary dose and gradient buffers (#316, #317).
  The input vector is consumed once. Returned vectors keep their caller-visible
  ownership. The program allocator selects the same Memory version.


## [0.4.0] - 2026-12-27

`helios-analysis` and `helios-imaging` are 0.5.0, `helios-quantities` is 0.3.1, and the
other libraries are 0.4.0. Upgrade direct dependencies on them together.

### Breaking

- [major] Geometry comes from Gaia 0.14 and Leto 0.56. `helios_math::{Point3, Vector3,
  Isometry3, Aabb, Ray}` and the array of `helios_domain::Volume` are those types, so a
  caller that names Gaia or Leto itself needs the same versions. Quantities stay on
  Aequitas 0.12 until Hephaestus, Apollo and Coeus move, and `helios-gpu` still takes
  its layouts from Leto 0.55. Voxel positions are unchanged, to the bit.
- [major] The lengths of `HelicalDelivery` lose their `_mm` suffix, because they are typed
  lengths: `field_width`, `couch_travel_per_rotation`, `couch_position` and
  `couch_position_at_time` (#299). The field named in its errors is now
  `HelicalDelivery::field_width`.
- [major] **Behaviour change:** DICOM input uses ritk-dicom 0.10. `load_ct_slice` and
  `load_ct_series` refuse a file that states the Frame of Reference UID (0020,0052) twice.
- [major] `helios-imaging` uses ritk-registration 0.61, whose
  `TranslationRegistrationError` it re-exports. Registration results do not change.

### Added

- [minor] `HounsfieldUnit` is backed by the `StandardHu` coordinate of Aequitas:
  `coordinate()` returns it and `TryFrom<StandardHu<f64>>` accepts it (#252).

## [0.3.0]

Also `helios-analysis` 0.4.0 and `helios-imaging` 0.4.0.

### Breaking

- [major] Public quantities now use Aequitas 0.12 and layouts use Leto 0.55.
  Update callers passing typed quantities or GPU operands across crate boundaries.
  The projector still accepts millimetres and inverse centimetres. It converts
  geometry, ray origins and step lengths to metres for Hephaestus and scales
  the integral back to dimensionless optical depth.

- [major] `helios-imaging` translation searches return `RegistrationError`.
  Match `GridMismatch` for incompatible grids and `Kernel(error)` for the
  original `TranslationRegistrationError`. Successful shifts remain in voxels
  of the fixed grid (#266, related to #264).

- [major] `deposit_ray_terma` and `deposit_ray_terma_diverging` now return
  `Result<EnergyPerArea<T>, TransportError<T>>` instead of
  `Result<AbsorbedDose<T>, TransportError<T>>`, honestly labeling the
  conserved areal-energy loss `w · (1 − e^{−τ})` (J/m²) until an explicit
  `μ_en/ρ` or mass-thickness calibration converts it to absorbed dose (#260).
- [major] `helios-physics` cross-sections (`thomson_cross_section`,
  `klein_nishina_cross_section`, `klein_nishina_differential`,
  `compton_energy_transfer_cross_section`) now return `Area<T>`,
  `electrons_per_gram` returns `ElectronsPerMass<T>` (accepted by
  `compton_mass_attenuation` and `compton_mass_energy_transfer`), and
  `mass_density_from_hu` takes and returns `MassDensity<T>` (#261). Python
  binding signatures are unchanged.
- [major] `helios-quantities::constants` now re-exports or derives universal
  constants from `aequitas::systems::si::constants` (CODATA 2022) and derives
  `MM_PER_CM`, `CM_PER_M`, `MM_PER_M`, and `MEV_TO_JOULE` from Aequitas
  `LinearUnit::SCALE`. The legacy raw CODATA 2018 `f64` names (`*_M_PER_S`,
  `*_C`, `*_PER_MOL`, `*_F_PER_M`, `*_KG`, `*_MEV`, `*_M`,
  `WATER_DENSITY_G_PER_CM3`, `WATER_MEAN_EXCITATION_ENERGY_EV`) are replaced by
  typed Aequitas quantities (#261, Refs `ryancinsight/aequitas#249`).
- [major] `DoseInfluence::apply`, `DoseInfluence::transpose_apply`,
  `objective_value`, and `optimize_beam_weights` now return
  `Result<_, HeliosError>`, rejecting length mismatches, non-finite matrix or
  slice entries, `voxels · beamlets` overflow, non-finite or non-positive
  `step`, non-finite `‖AᵀA‖₂` estimates, and steps `≥ 2 / ‖AᵀA‖₂` (#273,
  #283). The Python binding maps all failures to `ValueError`.
- [major] Use Horae 0.7 for helical delivery and align public Aequitas 0.11,
  Eunomia 0.13, Leto 0.53 and Coeus 0.16 types. Callers passing quantities
  or tensors must use the same provider versions. RITK Registration 0.59
  uses a Git revision pending registry qualification.

### Changed

- [patch] Take `asclepius` and `asclepius-coeus` 0.6.0 from crates.io in
  place of the Git revision, now that both are published.

### Fixed

- [patch] Interpret `DeliveryFrame::couch` relative to `grid.origin().z`
  (`z = grid.origin().z + couch_mm`) in helical beam geometry so volumes with
  non-zero `z` origins produce the same dose, sinogram, and portal readings as
  origin-zero volumes (#275). Parity at `origin.z == 0` is exact.
- [patch] Accept and clamp continuous index coordinates within `64 · ε` of the
  node box in `Volume::sample_trilinear` so near-axis floating-point rounding
  (e.g. `cos(π/2) ≈ 6.1e-17`) no longer drops face taps in
  `directional_convolve` and `accumulate_delivered_dose_anisotropic` (#276).
- [patch] Form the projected-gradient residual `A x − d` in place inside the
  `dose` buffer and reuse the three work buffers for power-iteration Lipschitz
  estimation, cutting voxel-space scratch memory in `optimize_beam_weights` in
  half (3 work allocations instead of 4) (#283).

## [helios-solver 0.2.1]

- [patch] Decode attenuation-volume samples through one validated cm⁻¹ adapter for parallel primary fluence and ray TERMA. Both paths pass physical lengths from millimetre geometry to Hyperion.

## [helios-analysis 0.3.0]

### Breaking

- [major] `helios-analysis` now takes a `Dimensionless<T>` coverage fraction
  for Dx and returns that quantity for Vx and the homogeneity index. Use
  `dvh.d95()` for 95% coverage. See ADR 0006 and #274.

### Fixed

- [patch] Tyche supplies exact upper-tail ranks and a checked mean for
  masked and unmasked dose samples (#270, #287). `Dvh::from_samples`
  consumes an existing vector of equal-volume Aequitas dose observations.
- [patch] Preserve ROI noise under a common intensity or dose offset. A NaN
  or infinite sample now gives a NaN standard deviation, not zero.
- [patch] Return a finite ROI standard deviation when the squared deviations
  or the sample range overflow the scalar. In `f32`, the samples `1e20` and
  `-1e20` give `1e20`, and `-f32::MAX`, `f32::MAX`, `0` give `2.7783938e38`; the
  sum of squares overflowed to infinity before.

## [helios-imaging 0.3.0]

### Breaking

- `parallel_beam_radon`, `filtered_back_projection`, and `sirt_reconstruction`
  return `Result<_, HeliosError>`. Propagate failures with `?` before using
  the sinogram or volume. Generic callers of `Sinogram::from_readings` and
  `add_quantum_noise` also need the `eunomia::UnitScalar` bound.
- Acquisitions require finite angles and detector offsets and nonempty axes.
  Sparse and single-detector forward projections remain supported. Both
  reconstructors require at least two uniformly spaced detectors in either
  direction and finite measurements. FBP accepts a complete uniform half-turn
  in any acquisition order. SIRT accepts sparse or limited-angle views.

## [helios-domain 0.2.1]

### Fixed

- Validate the exact IEEE binary64 little-endian representation of both HDF5
  archive datasets before payload I/O. Files with a custom exponent bias or
  foreign byte order now return a dataset-qualified storage error. Helios
  archives retain their byte format and millimetre grid geometry.

## [0.2.0] - 2026-11-20

### Breaking

- [major] Use Aequitas 0.5 quantities and Leto 0.52 views, points, and grids.
  Upgrade consumers and any typed Atlas dependencies together. DICOM and
  translation registration use the compatible RITK 0.6 and 0.57 crates.
  The workspace requires Rust 1.97. The independent allocator stays at 0.1.0.
  See [ADR 0022](docs/adr/0022-published-physics-provider-boundary.md).

## [0.1.0]

First Rust registry release. See the July 2026 development baseline below.

The Python extension links when built directly by Cargo on macOS.

### Added

- `helios-imaging` exposes the FBP ramp-filter stage on its own:
  `ramp_filter_rows` (filter every projection row of a flat sinogram buffer in
  place), `ram_lak_kernel`, `RampMethod`, and `FFT_CROSSOVER` (the detector width
  at which `RampMethod::Auto` switches paths). A new `ramp_filter` bench target
  measures both convolution paths per detector width and is registered in the
  shared `BENCHMARK_TARGETS` list.

- `helios-imaging::register_translation` and `register_translation_ncc` now
  report a typed `TranslationRegistrationError` — re-exported from
  `ritk-registration` — instead of a sentinel displacement, and pin the
  delegated kernel's error surface with tests for a mismatched grid, a
  non-finite voxel in either buffer, and an all-zero-variance NCC search.

- The Compton-scattering book chapter now carries an executable Rust
  Thomson-limit oracle; `mdbook test` runs the analytical check instead of
  leaving the book's Rust-sample gate vacuous.

- `helios-python` now ships a typed `helios.pyi` extension-module stub and
  PEP 561 `py.typed` metadata in its abi3 wheel.

- The `helios-python` PyPI distribution now has a source-backed package README,
  dynamic Cargo versioning, abi3-py39 metadata, and a protected Trusted
  Publishing workflow. The distribution name avoids the occupied `helios`
  project name while the extension continues to import as `helios`.

- `LICENSE-APACHE` and `LICENSE-MIT` at the repository root, supplying the
  texts the `MIT OR Apache-2.0` manifest and README declaration referred to.

- `helios-solver`: value-semantic point-source inverse-square and
  percentage-depth-dose-in-water tests for the terma deposition kernel,
  instantiated at `f32` and `f64` with tolerances derived from `T::EPSILON`.
  The pre-existing inverse-square coverage asserted only an inequality, which a
  `1/r` divergence law satisfies.

### Changed

- Helios uses the Aequitas 0.4 registry cohort for material properties,
  photon transport, time stepping, and sampling.
- Helios CT and MVCT ingest uses RITK’s native dataset and pixel codecs.
  Frame interpretation, geometry, and stack assembly reside in separate modules.

- **build(deps)**: Widen the Leto requirement to `>=0.46.4, <0.51.0` and lock
  Leto and Leto Ops at 0.50.0. The lock advances the providers whose
  requirements now admit it: CoeUs, RITK, Gaia's mesh crate, Hephaestus and
  Apollo to their default-branch tips. No source changes.

- **build(deps)**: Advance the first-party providers to their current cohort.
  Aequitas to 0.3.1, Apollo FFT to 0.29.3, Asclepius to 0.3.0, CoeUs to
  0.12.0, the Consus edges to 0.4.0, Eunomia to 0.12.0, Gaia's mesh to
  0.6.10, Hephaestus to 0.28.0, Hermes to 0.9.2, Horae to 0.2.2, Leto to
  0.48.0, Mnemosyne to 0.10.1/0.7.1, Moirai to 0.12.0, the RITK edges to
  0.11.0/0.5.0/0.56.0/0.4.0, Themis to 0.11.1 and Tyche to 0.4.0. The
  lock is regenerated outside the Atlas dependency overlay and names one
  revision per provider repository, with every provider row at its
  repository's current default head.

  **This is a breaking public-contract change:** `helios-math` re-exports
  Eunomia's `RealField` as `Scalar` and its `FloatElement` and
  `NumericElement` traits, and Rust treats the trait of Eunomia 0.11 and the
  same-named trait of Eunomia 0.12 as distinct nominal contracts. Code
  generic over the Eunomia 0.11 `RealField` trait no longer satisfies
  Helios's public bounds; update the bound and the imports to 0.12 and select
  the same provider cohort before using Helios's public generic types.
  Consumers already using concrete scalar types keep the same Helios API.
  Moirai 0.12.0 removes the required `StateWord::get_mut` method, which
  Helios neither implements nor calls, so no Helios source changes with the
  move. See
  [ADR 0020](docs/adr/0020-eunomia-moirai-provider-contract.md).


  The CoeUs 0.12 tensor and autodiff surfaces are fallible, so the planning
  objective now carries that failure: `Tensor::from_slice_on`, `Var::new`,
  the tape operations and `Var::backward` report through the new
  `HeliosError::TensorBackend` variant instead of being absorbed. The
  objective, its gradient and the analytic differential oracle are
  unchanged.

- The FBP ramp filter is now a frequency-domain convolution through the Atlas
  transform provider (`apollo-fft`), replacing the spatial
  `O(n_ang · n_off²)` form with `O(n_ang · n_off log n_off)`. The pad length
  (`N ≥ 3·n_off − 2`) is the exact length of the linear convolution of a row
  with the `2·n_off − 1`-tap kernel, so no output sample is touched by circular
  wrap-around: the transform path reproduces the spatial result rather than
  approximating it. The spatial form is retained as `RampMethod::Direct`, the
  reference the transform path is differentially tested against, and
  `filtered_back_projection`'s signature is unchanged — the filter runs in `f64`
  internally, so no bound widens at the public seam. Measured on the new
  `ramp_filter` bench target (64 projections per width): **4.3×** at 181
  detector samples, **9.9×** at 512, **19.0×** at 1024 (backlog H-113).

- **Breaking**: `helios-imaging::register_translation` and
  `register_translation_ncc` delegate the exhaustive integer-voxel search to
  `ritk-registration` (`classical::translation`, with the `MeanSquaredDifference`
  and `NormalizedCrossCorrelation` metric policies) and return
  `Result<[isize; 3], TranslationRegistrationError>`. The hand-rolled search is
  deleted; the sign convention (`moving(v) ≈ fixed(v − s)`), the axis order, the
  tie-breaking and the metric definitions are unchanged, so the exact-recovery
  oracles hold verbatim. A volume that cannot be scored — a grid that does not
  account for both buffers, a search radius beyond `isize::MAX`, or a non-finite
  voxel — is now reported instead of silently returning a plausible-looking
  couch shift. See [H-113](backlog.md).

- Benchmarks are a local instrument; CI no longer classifies performance
  (ADR 0003, revision 2026-09-21). The hosted `benchmark-regression` timing
  gate — eight measured legs against a 60-minute cap it died inside of — and
  the `classify` job are deleted; CI keeps only the single-iteration bench
  smoke (`bench-smoke`, 120 s per-target bound derived from a measured 71 s
  slowest-target sweep). The paired `A B B A B A A B` schedule runs via the
  committed `cargo xtask bench-replicated` runner on one controlled host
  with the candidate bench sources held constant, classified through the
  Atlas criterion-regression gate (derived 1500 s suite bound from a
  measured 1101 s calibration). Draft PR #90 closes with the ADR as verdict.

- The Pages book caller now rebuilds when Helios source, examples, manifests,
  or the lockfile change and installs the pinned `mdbook-linkcheck2` renderer.
  CI runs `mdbook test docs/book`; the remaining explanatory `text` fences are
  tracked by H-103 until they are converted into executable Rust samples.

- The end-to-end and example gamma checks compare the delivered dose against an
  independently constructed, uniformly scaled comparison field with an
  analytically derived peak gamma and pass rate, plus a negative control that
  must fail. They previously ran the dose against itself, which is 100% by
  construction; the backlog and book entries reporting that as a validation
  result are corrected.

- `helios-solver::attenuation_map`'s calibration oracle writes the documented
  `max(0, 1 + HU/1000)` relation out instead of calling `mass_density_from_hu`,
  the function the engine under test itself calls, and now spans the sub-air
  clamp.

- `helios-gpu` tests that acquire a device are `#[ignore]`d, so a host without a
  wgpu adapter reports them as skipped rather than counting a test that
  dispatched no kernel as passed. Opt in with
  `cargo nextest run -p helios-gpu --run-ignored all`; under that flag a missing
  adapter is a hard failure.

- Helios DVH TCP and NTCP evaluation now uses Asclepius's distinct `Gamma50`
  and `LymanSlope` parameter types, preserving the model-specific validity
  domains at the provider boundary instead of allowing the parameters to be
  interchanged through one shared slope type.

- `helios-simulation::simulate_helical_sinogram` now routes projection-lane
  dispatch through a Themis+Moirai boundary (`CpuTopology::detect()` bounded by
  `moirai::global().worker_count()`), selecting sequential vs adaptive
  execution from provider-owned runtime capacity instead of a fixed local
  policy assumption.
- `helios-domain::HelicalDelivery` now stores/validates gantry rotation period
  through Horae `time::StepSize`, replacing a local raw-time invariant check
  with provider-owned finite/positive simulation-step validation at the timing
  boundary.
- `helios-domain` DICOM load paths (`load_ct_slice` / `load_ct_series`) now
  ingest and enforce `ImageOrientationPatient` as an oriented-grid boundary:
  voxel grids are built with `VoxelGrid::oriented`, series stacking is sorted
  by slice-normal projection instead of raw z, and synthetic-provider tests now
  validate non-identity orientation pose preservation through `ritk-dicom`.

- Bind the `moirai`, `mnemosyne-core`, and `themis` workspace dependencies to
  their registry package identities (`moirai-runtime`,
  `mnemosyne-memory-core`, `themis-topology`) so the Atlas overlay resolves
  them to the local provider trees instead of published/stale crates. This
  restores local-first provider utilization for the placement and
  memory-locality seams (themis is consumed by `helios-gpu`).

- **Breaking**: `helios-planning` autodiff DVH floors/ceilings and gEUD
  references now use Aequitas `AbsorbedDose<f64>`, while the gEUD volume-effect
  parameter uses `Dimensionless<f64>`. The shared `helios-analysis::Dvh`
  gEUD/TCP/NTCP entry points use the same typed exponent. Scalar extraction
  remains at the Coeus/Asclepius formula boundaries. The real planning law has
  no imaginary or complex unit. See [ADR 0017](docs/adr/0017-planning-dose-quantities.md)
  and [H-099](backlog.md).

- **Breaking**: `helios-imaging::Sinogram`, `parallel_beam_radon`, and
  `sirt_reconstruction` now carry projection angles, detector offsets, source
  distance, and ray-march step as Aequitas `Angle`/`Length` values. Scalar
  extraction remains at trigonometry, mesh, and FBP formula boundaries. The
  real imaging law has no imaginary or complex unit. The stale locked provider
  graph is refreshed as part of the same closure. See [ADR 0016](docs/adr/0016-radon-geometry-quantities.md)
  and [H-097](backlog.md).

- **Breaking**: `helios-simulation::HelicalProjection` now exposes optical
  depth and transmitted fraction as Aequitas `Dimensionless<T>` values. The
  ray kernel remains scalar and Hyperion remains the Beer–Lambert law owner;
  no imaginary or complex unit applies to this real acquisition contract. See
  [ADR 0015](docs/adr/0015-helical-acquisition-outcomes.md) and
  [H-096](backlog.md).

- `helios-solver` scatter/deposition kernels and
  `helios-simulation::CollapsedCone` now accept Aequitas `Length` values for
  physical ranges and sampling pitches, and `Dimensionless` values for
  spectral weights. Unit conversion remains at the real scalar formula and
  voxel-mesh boundaries; no complex unit is introduced for the real transport
  law. See [ADR 0014](docs/adr/0014-scatter-kernel-quantities.md) and
  [H-095](backlog.md).

- `helios-gpu::GpuAttenuationMapper::new` now accepts Aequitas `AreaPerMass`
  and `MassDensity` inputs instead of raw cm-based `f32` scalars. Conversion
  to the fused GPU kernel's cm units remains at the explicit formula boundary.
  See [ADR 0013](docs/adr/0013-gpu-attenuation-quantities.md).

- `helios-domain` restores typed Aequitas contracts for helical delivery
  kinematics and collimation penumbra. `helios-simulation` carries typed angle,
  length, time, and velocity values through helical projection, delivery,
  acquisition, dose, and portal APIs, converting only at scalar geometry
  kernels. See [ADR 0012](docs/adr/0012-helical-delivery-quantities.md) and
  [H-093](backlog.md).

- `helios-physics` Compton and Klein–Nishina APIs now accept Aequitas
  `Energy<T>` photon values. The Python binding retains validated MeV input and
  constructs the typed core value at the FFI boundary. See [ADR 0010](docs/adr/0010-compton-energy-quantity.md).

- `helios-analysis` now separates raw MVCT image statistics from dose-semantic
  metrics: `dose_roi_statistics` and `dose_volume_rmse` return typed Aequitas
  `AbsorbedDose` values, while contrast, CNR, and raw image APIs retain their
  scalar or dimensionless contracts. See [ADR 0009](docs/adr/0009-image-quality-physical-semantics.md).

- `helios-simulation` delivery frames and portal fluence now carry Aequitas
  `EnergyPerArea`, while couch position, leaf width, sampling step, standoff,
  and point-source axis use Aequitas `Length`. Typed values convert only at the
  existing millimetre-based ray/voxel kernel boundary; scalar dense-volume
  storage and dimensionless machine angles remain unchanged. See [ADR 0008](docs/adr/0008-delivery-physical-quantities.md).

- `helios-analysis::gamma_index_3d`, `gamma_index_3d_local`, and
  `gamma_pass_rate` now use Aequitas `Length` and `AbsorbedDose` for physical
  distance and dose criteria. Gamma values, fractional criteria, and pass rates
  remain dimensionless. See [ADR 0007](docs/adr/0007-gamma-physical-criteria.md).

- `helios-analysis::Dvh` now returns and accepts Aequitas `AbsorbedDose`
  quantities for extrema, mean, quantiles, gEUD, and TCP/NTCP dose thresholds.
  Fractions, homogeneity indices, probabilities, and gamma scalar boundaries
  remain dimensionless. See [ADR 0006](docs/adr/0006-dvh-dose-quantities.md).

- `helios-solver` TERMA deposition now returns an Aequitas `AbsorbedDose`
  quantity. Voxel storage remains scalar at the `Volume` boundary, while the
  public deposited-total contract preserves the dose dimension.

- Portal fluence now remains an Aequitas `EnergyPerArea` quantity through
  optical transmission before returning the established scalar frame API.

- H-088 adds a deterministic `xtask` figure manifest and `check-figures` SSOT
  gate for the mdBook. The gate validates all seven committed SVGs and both
  book indexes; Python and benchmark CI lanes refresh Cargo after Atlas path
  dependency materialization.

- H-085 precompiles each exact Criterion target outside its execution budget,
  smoke-runs every benchmark ID under a 60-second deadline, and bounds each
  full benchmark binary at 300 seconds without changing workloads, baselines,
  counterbalancing, confidence classification, or regression thresholds.
- H-083 makes the mdBook build deterministic (`create-missing = false`) and
  enables MathJax rendering. Its API, dependency, GPU, numeric, and changelog
  pages now reflect the current crate re-exports and canonical root documents;
  corrupt control characters and unimplemented API claims are removed.
- The legacy migration allowlist is empty after the audit confirmed zero
  remaining legacy dependency declarations and source tokens.

### Removed

- Remove the Chrono and older DICOM charset advisory holds after the native
  provider clears both packages from the full locked dependency graph.

- `helios-math` no longer re-exports `eunomia::CastFrom` and `eunomia::CastTo`;
  no Helios crate used them, and Eunomia retires both traits. Counts convert
  through `FloatElement::from_count` and signed integers through
  `FloatElement::from_integer`.

### Fixed

- `helios-solver::forward_project_ray` and the TERMA deposition kernels now
  integrate the half-line `[max(t_enter, 0), t_exit]` of a ray whose origin
  lies inside the grid, instead of also marching the segment behind the
  origin. Rays that start outside the grid are unchanged. This aligns the CPU
  march with the Hephaestus kernels and the gaia `Ray` half-line.

## 0.1.0 development baseline (2026-07-22)

### Breaking

- H-080 removes Helios's `LinearAttenuation`, `MassAttenuation`, NIST-table,
  and projection-law facade. Callers use Hyperion coefficient and quantity
  types directly. `attenuation_map`, `primary_fluence_parallel_x`,
  `simulate_helical_sinogram`, `frame_portal_fluence`, and
  `add_quantum_noise` now return typed validation errors instead of accepting
  invalid material or optical-depth values. `deposit_ray_terma`, its diverging
  counterpart, and both delivered-dose accumulation APIs also return typed
  transport errors; ray validation completes before output mutation.
- H-076: removed the duplicate `helios_analysis::{generalized_eud,
  tcp_logistic, ntcp_lkb}` free functions. `Dvh` now stores its sorted sample as
  Aequitas `AbsorbedDose` quantities and evaluates the canonical Asclepius laws
  without copying. Its three response methods return typed `ResponseError`
  results so invalid observations and parameters cannot silently produce
  non-finite values.
- H-069: `MassAttenuation::to_linear` now accepts Proteus `MassDensity<T>`
  instead of an unvalidated raw scalar. Proteus owns the shared material-density
  validity boundary; Helios retains mass-attenuation and CT-calibration laws.
- H-068: `EnergyMeV` and `VoxelSpacingMm` retain their Helios validation
  contracts while storing Aequitas `Energy<f64>` and `Length<f64>`. Compile-time
  layout assertions preserve their one-word transparent representation.
  Their `get` methods are no longer `const` because unit conversion is
  trait-driven. `HounsfieldUnit` remains Helios-owned because HU is a
  calibrated imaging scale rather than an SI linear unit.

### Fixed

- H-082 aligns every hosted path-dependency checkout and the consumer lock with
  Atlas `4a69a6a`. The lock now derives from that committed provider graph,
  including Eunomia's provider-owned relative-equality API, rather than from
  uncommitted changes in shared local provider checkouts.

- H-079: aligned hosted provider materialization with the lock's Atlas graph,
  restored the historical benchmark baseline's Tyche path dependency, and
  formatted the GPU attenuation and analysis validation examples required by
  the workspace gate.

### Changed

- H-080 makes Hyperion the single owner of coefficient validation,
  mass-to-linear conversion, NIST reference data, optical depth, and
  Beer–Lambert transmission. Proteus remains the material-density owner;
  Helios retains HU calibration, Compton source models, grid traversal, dose,
  imaging, and delivery. The GPU transmission differential now uses Hyperion
  as its CPU law oracle instead of a second raw exponential implementation.
  TERMA deposition validates the complete sampled ray before mutation without
  allocating a per-segment staging buffer.
- H-077: specialized the three scatter-convolution axes with const generics and
  computed each voxel's valid tap interval once, removing per-tap boundary
  branches without changing summation order. A bitwise differential oracle
  covers all axes and asymmetric boundaries; unchanged local Criterion
  instruments report 50.46% and 51.02% lower median time at 32³ and 64³.
- H-076: `helios-planning` delegates differentiable gEUD tape construction to
  `asclepius-coeus`; Helios retains the dose-influence matrix and one-sided
  planning objective. The Proteus pin advances with Asclepius to the merged
  Aequitas response-quantity revision, preserving one dimensional type
  identity across the consumer graph. The public Asclepius pin advances to
  `ceb8b6d`; local and hosted path materialization uses Atlas merge `05b7f5d`
  for both the checkout action and provider graph. The DVH query benchmark
  keeps its scalar reference sample independent of the changed typed storage
  API, so the candidate instrument also compiles against the historical
  baseline.
- H-075: benchmark CI now resolves the historical baseline lock once against
  the exact Ubuntu and Atlas path-dependency graph before measurement. All
  baseline and candidate benchmark runs remain `--locked`; the delivered
  candidate lock remains immutable. Each phase targets the four declared
  Criterion binaries directly, preventing benchmark arguments from reaching
  library test harnesses.
- H-072: upgraded the thin Python binding boundary to PyO3 0.29, closing
  RUSTSEC-2025-0020 and RUSTSEC-2026-0177. Compute now uses `Python::detach`
  under PyO3's corrected thread-safety contract; CI builds the abi3 wheel and
  runs the value-semantic Python contract suite.
- H-074: aligned the direct Aequitas and Proteus revisions with the merged
  temperature-response provider graph. Helios and Hephaestus now resolve one
  Aequitas source identity. CI materializes the coherent graph and its checkout
  action from Atlas `05b7f5d`; the radiation material contract remains
  unchanged.
- H-071: replaced the copied same-run Python benchmark check with the
  Atlas-owned phase-replicated Criterion gate pinned to merge `9bfb722`.
  Pull-request CI now compares baseline and candidate production revisions on
  one runner through ABBA and BAAB blocks, while native tests use the committed
  Nextest budget, doctests run separately, and RustSec/license/source policy is
  enforced with pinned verification tools.
- CI now materializes root and Coeus-transitive external path dependencies
  through the exact Atlas-owned provider-checkout action instead of a
  consumer-owned provider list.
- H-070: routed deterministic MVCT normal sampling through Tyche's
  counter-addressed `StandardNormal` provider, removed Helios's duplicate
  mutable SplitMix64/Box-Muller implementation, and pinned the seed-to-reading
  mapping with an exact regression vector.
- **Breaking / architecture (H-078)**: advanced quantum-noise replay to
  Tyche's versioned stream schedule, selected `SplitMix64` explicitly in the
  sampler type, and removed the local patch that masked the declared Git pin.
- H-067: refreshed the reproducibility lock to `apollo-fft` 0.25.0, Eunomia
  0.4.0, Leto 0.38.2, and Hephaestus 0.17.0 without changing Helios source or
  manifests. The lock graph no longer contains `num-complex`.
- H-066: removed Helios's unused direct `num-traits` workspace dependency.
  Provider-owned transitive requirements remain resolved through the locked
  Eunomia, Gaia, Half, and WGPU graph.
- Updated the reproducibility pin to `apollo-fft` 0.23.0 and
  `apollo-leto-interop` 0.17.0 from the merged Apollo provider release.
- H-005: reconciled the stale binary-MLC/collimator roadmap item with the
  delivered H-020b `LeafOpenTimeSinogram`/`MlcModel` and H-020k
  gaia-backed `FieldAperture`/delivery-collimation contracts; marked duplicate
  H-022 done; restored the workspace formatter gate for the affected math and
  solver sources.
- Helios 0.1.0 declares Rust 1.95, matching its merged Mnemosyne 0.5 and
  Leto 0.38 provider graph. The lockfile is the reproducibility pin; no
  revision-qualified first-party source quarantine is introduced.
- H-065: refreshed the locked Moirai provider graph to 0.3.0 after the
  provider-owned NUMA iterator retirement; all Helios examples compile against
  the resolved release graph.
- H-064: moved Helios DICOM parsing, typed attribute access, transfer-syntax
  selection, pixel decoding, and synthetic-input verification behind the
  `ritk-dicom` public API. Removed Helios's direct `dicom` dependency; the
  dicom-rs implementation is now an internal RITK provider detail.
- H-063: aligned Helios's direct DICOM dependency with the `ritk-dicom`
  provider at version 0.10.0 and regenerated the lockfile. The workspace now
  resolves one `dicom-core` type across the DICOM boundary; the four former
  `helios-domain` E0308 errors are closed.
- H-062: `helios-analysis::Dvh::volume_fraction_at_dose` now uses a
  zero-allocation binary lower bound over its sorted sample instead of scanning
  every voxel for each threshold query. NaN-containing samples retain the
  previous filter semantics through an explicit fallback. The fixed Criterion
  comparison is recorded in
  `validation_reports/2026-07-15-dvh-query-optimization.md`.
- H-061: validated all three runnable examples against the synchronized Atlas
  provider graph and removed Helios's direct dicom-rs `ndarray` feature
  activation; `ritk-dicom` remains the pixel-decoding owner.
- Normalized the five remaining runnable-example source files with the pinned
  Rust formatter; `cargo fmt --all --check` is clean across the workspace.

### Added
- H-011b: embedded the selected NIST X-ray `μ/ρ` tables for dry air, liquid
  water, and cortical bone over 10 keV–20 MeV. `NistMaterial` returns a
  validated generic `MassAttenuation` with allocation-free, native-precision
  log-linear interpolation between edge-free table knots; it explicitly does
  not claim to reproduce XCOM's cubic-spline output.
- H-003d: `VoxelGrid` now owns a Leto `Isometry3` pose and exposes
  `VoxelGrid::oriented`; its index/world transforms apply anisotropic spacing
  in local index space and the rigid pose exactly once. Axis-aligned grids use
  the identity rotation. The CPU projector and terma deposition clip in that
  local index frame, preserving world-space millimetre path length for an
  oriented volume. HDF5 geometry now carries the three rotation columns in its
  15-value dataset and validates them on load, so storage cannot discard pose.
  The present Hephaestus field kernel has no pose metadata and rejects a
  non-identity grid before upload; it does not silently project an oriented
  volume as axis-aligned. Generic f32/f64 index/world mapping and value-semantic
  projector/storage tests cover the rigid-pose contract. DICOM
  `ImageOrientationPatient` ingestion remains blocked on RITK's named provider
  tag (H-004d), so no raw DICOM tag is duplicated in Helios.

### Breaking

- The pre-0.1 HDF5 `geometry` dataset had six values (spacing plus origin). It
  now has fifteen, appending three world-space rotation columns. Regenerate
  archived volumes with 0.1.0 so their rigid grid pose is explicit and
  validated on load.
- Cargo workspace skeleton (`edition = "2021"`, `resolver = "2"`) with
  `workspace.package`/`workspace.lints`/`workspace.dependencies` SSOT declaring the
  Atlas stack as remote git dependencies (ritk, gaia, hephaestus, moirai, coeus,
  consus, leto, hermes, mnemosyne, themis, apollo — package names verified).
- `rust-toolchain.toml` (stable + rustfmt/clippy), `.config/nextest.toml` (30 s
  slow / 60 s terminate test-time budget), `.gitignore`.
- `helios-core` crate:
  - `HeliosError` typed error enum (`thiserror`, `#[non_exhaustive]`) with
    `InvalidDomainValue { field, value, reason }`.
  - `constants` module: CODATA-2018 / ICRU-90 physical constants (speed of light,
    elementary charge, Avogadro, vacuum permittivity, electron mass/rest energy,
    classical electron radius, MeV↔J, water density, water mean excitation energy)
    with value-semantic derivation tests (mass–energy equivalence, `r_e` defining
    relation, exact SI constants).
  - Validating newtypes `EnergyMeV`, `HounsfieldUnit`, `VoxelSpacingMm`
    (`#[repr(transparent)]`, `TryFrom<f64>` boundary validation, `Display`).
- `helios-math` crate:
  - `Scalar` seam re-exported as `eunomia::RealField` (Atlas numeric SSOT), with
    `FloatElement`/`NumericElement`/`CastFrom`/`CastTo`.
  - leto linear-algebra substrate re-exported (`Vector3`, `Point3`, `Isometry3`,
    `Quaternion`, `UnitQuaternion`, `Translation3`, `Vector2`).
  - leto consumed with `default-features = false, features=["std"]` to avoid the
    leto→mnemosyne→themis version skew (see `gap_audit.md` G-10).
  - Geometry *primitives* (`Aabb`/`Ray`/intersection) are **owned by gaia**, not
    Helios; `helios-math` re-exports `gaia::{Aabb, Ray}` (H-003b) once gaia's leto
    migration is consumed via the H-050 wiring. Helios does not define its own.
- `helios-domain` crate:
  - `VoxelGrid<T: Scalar>`: anisotropic per-axis spacing + rigid leto `Isometry3`
    patient pose; `index_to_world`/`world_to_index`/`voxel_center` affine mapping;
    construction validates non-zero dims, non-overflowing voxel count, and
    finite/positive spacing (`HeliosError::InvalidDomainValue`).
  - `Volume<T: Scalar>`: dense scalar field backed by leto `Array3` (C-contiguous),
    `from_shape_fn`/`zeros`/`from_shape_vec`, `get`, and `sample_trilinear`/
    `sample_world`. Trilinear reproduces affine fields exactly (analytical oracle).
- `helios-math` (H-055): geometry vocabulary (leto substrate + gaia primitives)
  moved behind a default `geometry` feature; the `Scalar` numeric seam is always
  available. Lets the numeric/physics layers build independently of the geometry
  kernel (and of the concurrent geometry-stack churn, G-14).
- `helios-physics::compton` (H-011d2): Klein–Nishina total Compton cross-section
  and Thomson cross-section (first-principles, `r_e`/`m_e c²` from `helios-core`).
  Analytical oracles: Thomson matches the CODATA value, low-energy KN limit →
  Thomson from below, monotonic decrease with energy, σ(6 MeV) ≪ σ_T, f32
  differential vs f64 (near-α=0 cancellation documented as f64-conditioned).
  Plus `electrons_per_gram` and `compton_mass_attenuation` — the Compton μ/ρ
  *derived from first principles* (`σ_KN · N_A·Z/A`); validated against the NIST
  water value at 1 MeV (0.0707 cm²/g, Compton-dominated) to within 2% — a computed
  coefficient, not a fabricated table entry.
- `helios-physics::compton` energy transfer (H-011d3): `klein_nishina_differential`
  (dσ/dΩ), `compton_energy_transfer_cross_section` (σ_tr by quadrature of the
  differential), `compton_mean_energy_transfer_fraction`, and
  `compton_mass_energy_transfer` — the collision-kerma coefficient (μ_tr/ρ)_C,
  the dose-relevant Compton quantity. Self-validated (numeric total matches the
  closed-form σ_KN to 1e-4) and validated against NIST water μ_tr/ρ at 1 MeV
  (≈0.0310 cm²/g) to within 5%.
- `helios-physics` crate:
  - `LinearAttenuation<T>` (cm⁻¹) and `MassAttenuation<T>` (cm²/g) validated
    newtypes; `μ = (μ/ρ)·ρ` via `MassAttenuation::to_linear`.
  - Beer–Lambert `transmission(path_cm)` and `half_value_layer` (`None` for μ=0).
  - `relative_electron_density_from_hu` / `mass_density_from_hu` (first-order CT
    calibration: air→0, water→1, clamped below air).
  - Analytical tests: `T(HVL)=½`, `T(0)=1`, μ scaling with density, HU reference
    points, f32 genericity.
- `helios-gpu` crate (H-010): GPU compute over `hephaestus_core::ComputeDevice` +
  hephaestus-wgpu. `default_device` (wgpu adapter) and `beam_transmission_into` —
  MVCT detector transmission `exp(−τ)` computed on the GPU (`NegOp`+`ExpOp`),
  differentially validated against CPU `f32::exp` on a live adapter. Replicated
  hephaestus's mnemosyne/moirai/hermes `[patch]` set so the GPU dependency cluster
  resolves against the local checkout (fixes the leto→mnemosyne→themis skew, G-12).
- `helios-gpu::GpuAttenuationMapper` (H-010b): GPU HU→μ map as a Helios-authored
  WGSL kernel over Hephaestus `KernelInterface` + `KernelSource<Wgsl>`, computing
  `μ = max(fma(scale, HU, offset), 0)` in one dispatch. Differential oracles cover
  the closed-form clamp and `helios_solver::attenuation_map`; the upstream seam
  required no type-specific affine-clamp helper.
- `helios-solver::forward_project_ray` (H-011c): MVCT forward-projection / dose
  ray-trace core — clips a gaia `Ray` to the `VoxelGrid` world `Aabb`, then
  midpoint ray-marches the trilinearly-sampled μ `Volume` to the optical depth
  `∫μ dl`. Axis-aligned grids (oriented-grid + exact Siddon tracked H-011d). 5
  analytical tests: homogeneous slab `τ=μ·L`, affine-field midpoint-exact,
  step-invariance, miss→`None`, f32. First consumer of the wired gaia geometry.
- `helios-solver::primary_fluence_parallel_x` (H-013a): dose-engine primary-
  transport stage — Beer–Lambert attenuated primary energy fluence
  `Ψ=Ψ₀·exp(−∫μ dl)` for a +x parallel beam via O(N) cumulative optical depth.
  Analytical oracles: homogeneous exponential depth curve, unattenuated entry,
  heterogeneous accumulation, f32. Kernel superposition (dose) tracked H-013b.
- **Fixed** `forward_project_ray` optical-depth units: `μ` is cm⁻¹ but the grid is
  mm, so path length is now converted mm→cm to yield a true dimensionless `τ`
  (previously 10× too large).
- `helios-physics`:
  - `projection` module: geometry-free ray line-integral reduction —
    `optical_depth(τ = Σ μᵢ·Lᵢ)` and `beam_transmission(exp(−τ))` over
    `(LinearAttenuation, length)` segments. 5 analytical tests (empty path,
    homogeneous = μ·L discretization oracle, additivity, multiplicative
    composition, f32). The geometry-coupled projector over this reduction landed
    in `helios-solver` (H-011c).
- End-to-end demonstration + coverage of the beam-following poly-energetic dose
  (H-041c): `examples/tomotherapy_workflow` now drives the therapy stage through
  `accumulate_delivered_dose_anisotropic` with a two-component (soft/hard)
  `CollapsedCone::poly_forward_peaked`, and its dose render was **inspected** (a
  centrally-concentrated distribution with smooth penumbra — the rotation-averaged
  forward-peaked helical delivery; recon μ +0.1%, self-gamma 100%). A new integration
  test `beam_following_poly_energetic_dose_end_to_end` exercises the full CT→delivery→
  anisotropic-poly-dose→DVH→gamma pipeline with analytical oracles: non-negativity,
  energy conservation (scattered dose ≤ deposited terma, >85% retained), positive DVH
  mean, and 3%/2 mm self-gamma 100%.
- Collimator field aperture + delivery collimation (H-020k). **helios-domain**:
  `FieldAperture` — the jaw-shaped open field as a gaia `Aabb` with a linear geometric
  edge penumbra. `transmission(point)` is 1 deep inside, 0 deep outside, and 0.5 on the
  geometric edge, ramping across a `±penumbra_mm` band (standard-box SDF; `contains`
  delegates to gaia `Aabb::contains_point`). **helios-simulation**: `collimate_frames`
  scales each leaf's fluence by the aperture transmission at that leaf's collimator
  coordinate `(lateral_offset, couch_mm, 0)` — jaw field-shaping + penumbra on top of the
  MLC modulation. Verified: centre→1 / far→0 / edge→0.5 / penumbra-band ramp / monotone /
  typed errors / f32; and end-to-end a narrow aperture shapes the field (edge leaves →
  50 %, outside leaves → 0, machine state preserved) while collimation never increases
  fluence. Deepens the mandated gaia-geometry consumption. Poly-energetic collapsed-cone
  kernels (H-020j). **helios-solver**:
  `poly_forward_peaked_kernel` + `SpectralComponent` — the deposition kernel is the
  energy-fluence-weighted convex combination of the monoenergetic `forward_peaked_kernel`s
  of a spectrum's components (each already Σ=1, so the sum renormalizes to Σ=1; weights
  need not be pre-normalized). Models **beam hardening**: harder (longer-range) components
  reach farther downstream. **helios-simulation**: `CollapsedCone::poly_forward_peaked`
  carries it into delivered dose (the two `CollapsedCone` constructors share a private
  `from_beam_kernel` assembly — SSOT). Verified: a single positive-weight component reduces
  to the monoenergetic kernel exactly (1e-15) and to the monoenergetic delivered dose
  (1e-13); weight scale-invariance + Σ=1; a harder-weighted spectrum raises the
  downstream/upstream kernel-mass ratio and shifts the delivered-dose beam-axis centroid
  downstream; empty spectrum → identity; f32. Per-leaf gaia collimation filed as H-020k.
- Beam-following anisotropic delivered dose (H-020i). **helios-solver**:
  `directional_convolve` — an oriented 1-D convolution along an **arbitrary** unit
  direction via trilinear resampling of the field (gather = `p − offset·d`, boundary
  samples → 0) — and `oriented_forward_scatter`, which composes it into a beam-frame
  collapsed cone (forward-peaked along the beam, symmetric across a Gram–Schmidt lateral
  basis). Reduces to `anisotropic_scatter_superposition` (H-020h) when the beam is a grid
  axis and the sample step is that axis's pitch (samples land on nodes — the differential
  oracle). **helios-simulation**: `CollapsedCone` (forward-peaked kernel config) and
  `accumulate_delivered_dose_anisotropic`, which scatters **each frame's terma along that
  frame's own gantry direction** before summing, so the forward-peaked physics follows
  the rotating helical beam (a single scatter on the pooled terma has no coherent beam
  axis). The per-frame beamlet deposition is extracted to a shared `deposit_frame_terma`
  (SSOT; `accumulate_delivered_dose` unchanged). Verified: axis-aligned reduction to the
  separable pipeline (1e-10), oblique downstream>upstream with lateral symmetry, interior
  energy conservation, forward-peaking shifts the delivered-dose beam-axis centroid
  downstream, and linearity + f32. Poly-energetic spectra + gaia per-leaf collimation are
  filed as H-020j.
- `helios-solver::{forward_peaked_kernel, anisotropic_scatter_superposition}` (H-020h):
  the beam-aligned **anisotropic** collapsed-cone scatter stage. `forward_peaked_kernel`
  builds a Σ=1 deposition kernel with *different* upstream/downstream exponential ranges
  (secondary electrons travel forward; backscatter is short-ranged), returning the
  zero-offset index; `anisotropic_scatter_superposition` applies it along the beam axis
  with the symmetric kernel laterally, on a generalized `convolve_axis_at` (explicit
  centre; the centred path delegates — one loop, no duplication). **Defect caught by the
  new oracle:** the shared gather was correlation (`src[pos+off]`), not convolution —
  invisible to every symmetric kernel, but it inverts anisotropy; fixed to
  `src[pos−off]` with symmetric results bitwise-unchanged. Verified: equal ranges reduce
  exactly to `scatter_superposition`; a point source deposits strictly more energy
  downstream than upstream while lateral symmetry holds; interior energy conserved;
  f32 + beam-axis selectability. Rotated per-gantry cone axes = H-020i.
- End-to-end per-structure plan evaluation (H-033c): a new integration test
  `per_structure_plan_evaluation_over_delivered_dose` runs the full surface — helical
  delivery → beam-following collapsed-cone dose → **masked** DVH (central target vs
  off-axis OAR spheres) → gEUD → TCP / NTCP. Oracles are clinical-plausibility +
  probability well-formedness: the central target is hotter than the off-axis OAR
  (rotational convergence), PTV gEUD > OAR gEUD, PTV TCP > 0.5 (TCD50 below the target
  gEUD), OAR NTCP < 0.5 (TD50 above the OAR gEUD) — proving the masks + DVH + radiobiology
  metrics compose over real delivered dose.
- Per-structure outcome methods on the DVH (H-033b): `Dvh::dose_sample` (zero-copy view
  of the structure's ascending-sorted Aequitas doses) plus
  `Dvh::{generalized_eud, tcp_logistic, ntcp_lkb}`. The methods evaluate
  Asclepius laws on the stored sample with no conversion allocation or
  dose-volume re-scan. Verified: direct Asclepius equality over the identical
  sample, typed invalid-parameter and invalid-observation failures, uniform-dose
  midpoint cases, and masked hot/cold structure ordering.
- `helios-planning::{EudPenalty, EudKind, eud_objective_gradient_autodiff}`
  (H-031d, feature `autodiff`): a **generalized-EUD (Niemierko)** biological planning
  objective. `asclepius-coeus` constructs the stabilized gEUD tape over `A·x`;
  Helios applies the target-floor or OAR-ceiling hinge. Verified: tape value
  matches an independent analytical power mean, the objective gradient matches
  a central finite difference, the inactive hinge has zero gradient, and domain
  plus shape failures remain typed.
- `helios-planning::{DvhPenalty, dvh_objective_gradient_autodiff, optimize_beam_weights_dvh}`
  (H-031c, feature `autodiff`): the **non-quadratic** clinical planning objective —
  one-sided DVH-style penalties `L(x) = w_u·Σ relu(floor − A·x)² + w_o·Σ relu(A·x −
  ceiling)²` (underdose below the prescription floor and overdose above the OAR ceiling
  penalized; the band in between free) — with its gradient from the coeus tape (`relu`
  kinks handled by reverse-mode AD; weights folded as `[1]`-shaped constant `Var`s, one
  backward pass) and a projected-gradient optimizer on top. Verified: the tape gradient
  matches the hand sub-gradient `−2w_u·Aᵀrelu(floor−Ax) + 2w_o·Aᵀrelu(Ax−ceiling)`
  within 1e-12; objective value cross-checked; zero value/gradient strictly inside the
  band; and on a target/OAR toy problem the optimizer selects the OAR-sparing beamlet
  (target dose ≥ floor, OAR dose ≤ ceiling, weights ≥ 0). This is the capability the
  mandated coeus component exists for — objectives with no closed-form gradient.
- `helios-planning::objective_gradient_autodiff` (H-031b **resolved**, feature
  `autodiff`): the planning gradient `∇ₓ ½‖A·x − d‖²` computed by coeus reverse-mode
  autodiff (`Var`/`matmul`/`sub`/`mul`/`sum` tape over the MoiraiBackend) — the mandated
  **coeus** component, the last unconsumed Atlas component, is now in use. Verified: the
  tape gradient matches the exact hand gradient `Aᵀ(A·x − d)` within 1e-12 (differential
  test), is zero at the least-squares optimum, and shape mismatches are typed errors.
  Landing required two cross-repo unblocks in prior cycles: apollo's vestigial
  `leto/ndarray-compat` feature leak (apollo f1ddf7a) and the peer's moirai-core
  refactor completing (moirai 2451715). Adds `DoseInfluence::rows()`. This is the
  gradient backend that generalizes to non-quadratic (DVH/biological) objectives.
- Resident GPU forward projection (H-043b **resolved**): `helios_gpu::GpuProjector`
  uploads the attenuation volume once and forward-projects whole ray batches per
  dispatch through hephaestus's new `ray_line_integrals` volume ray-integral kernel
  (**upstreamed**, commits 792ccc3/9354260: slab-clip to the node AABB →
  `n = ceil(L/step)` midpoint trilinear samples, one thread per ray, 4 live-GPU
  analytical oracles). Measured on a 128³ volume (report
  `validation_reports/2026-07-02-gpu-projection-throughput.md`): **171× vs the
  single-thread CPU projector at a 90×128 sinogram (75.4 ms → 0.441 ms) and 371× at
  360×256 (589.6 ms → 1.591 ms)** — residency converts the GPU from the
  transfer-bound elementwise loss into a two-order-of-magnitude win on the pipeline's
  dominant workload. Per-ray differential agreement with `forward_project_ray` within
  a derived 1e-3 f32 bound (live-adapter test); misses are exactly 0 on both paths.
  Closes G-18. ("VoLO-competitive" remains unclaimed — no reference engine here.)
- Fused GPU transmission kernel (H-043b step 1): `beam_transmission_into` now dispatches
  hephaestus's fused `ExpNegOp` (`exp(−x)`) — **upstreamed to hephaestus-wgpu for this
  path** (commit 669a9b3, with a live-GPU contract test) — one dispatch and no
  intermediate device buffer, replacing the `NegOp → ExpOp` chain. Measured: +30 % GPU
  throughput at 4M elements (373→485 Melem/s); still PCIe-transfer-bound at 0.66–0.73×
  CPU (honest addendum in the H-043 validation report). Remaining H-043b scope: the
  full on-device μ→projection→transmission pipeline.
- Performance/consolidation pass (H-048): `Volume::as_slice` — a public zero-copy view
  with a documented C-contiguous `(i,j,k)` layout contract (the private alias deleted;
  one accessor). The dose engine's hottest kernel, `scatter::convolve_axis`, now iterates
  that slice with a precomputed axis stride instead of per-voxel bounds-checked
  `get().expect()` inside a `from_shape_fn` closure: **8.3× faster at 32³
  (4.31→0.52 ms) and 7.4× at 64³ (37.41→5.02 ms), bitwise-identical results** (all 35
  solver oracles unchanged; criterion baseline + roofline analysis in
  `validation_reports/2026-07-02-scatter-superposition-optimization.md`; new
  `scatter_superposition` bench committed). `save_volume_hdf5` serializes the field via
  the same slice view. `MM_PER_CM` — previously duplicated in **five** modules — is now
  a single SSOT constant in `helios-core::constants` (all sites import it).
- `helios-domain::{save_volume_hdf5, load_volume_hdf5}` (H-046, feature `storage`):
  volumetric storage boundary via **consus** (the mandated Atlas storage component, now
  consumed — pure-Rust consus-core/consus-hdf5/consus-io, `[patch]`ed to the local
  checkout). Archives a dose/CT/MVCT `Volume` to a standard HDF5 file — a `volume`
  dataset (f64 LE, the Volume's own C-contiguous `(i,j,k)` order) plus a 6-element
  `geometry` dataset (spacing + origin) — and reconstructs the typed `Volume` on load.
  Adds `HeliosError::Storage` (distinct from `Dicom`). Verified: bitwise f64 round-trip
  on a distinct-per-voxel field with non-trivial spacing/origin, the file carries the
  standard HDF5 superblock signature (external-tool interoperability), f32 round-trips
  exactly through the f64 archive, and missing-file/garbage inputs are typed errors.
- `helios-simulation::simulate_helical_sinogram` moirai-parallel dispatch (H-021b): the
  independent per-projection forward projections are now dispatched through moirai's
  `Adaptive` execution policy (`map_collect_index_with` — sequential below its threshold,
  parallel above), consuming the mandated **moirai** orchestration component. The
  index-ordered collect makes the result identical to a sequential run regardless of
  scheduling (each projection is an independent read of `μ`; no reduction), verified by a
  determinism/order-preservation oracle at 256 projections. (The peer `mnemosyne-arena`
  breakage that blocked this last cycle has been reconciled; full workspace green again.)
- `helios-analysis::{spherical_mask, box_mask}` (H-047): geometric ROI mask predicates
  (sphere / axis-aligned box over a `VoxelGrid`) returning `Fn([usize;3]) -> bool`,
  directly usable as the mask for `Dvh::from_volume_masked` — per-structure DVH/statistics
  on analytically-defined ROIs (phantom inserts, simple targets) without a hand-written
  closure. Verified: radius/box voxel selection, masked-DVH mean over the ROI, f32.
  (Contour-defined ROIs via a ritk RT-struct rasterization remain H-032d.)
- `helios-simulation::frame_portal_fluence` (H-045): portal (EPID) exit dosimetry — the
  per-leaf transmitted primary fluence `Ψ_leaf · exp(−τ_leaf)` for a delivery frame, the
  image used to *verify* delivered fluence against the plan. Composes the forward
  projector with the per-leaf beamlet geometry, now factored into a shared
  `beamlet_ray`/`gantry_basis` (a `Beamlet` struct) used by both portal dosimetry and
  dose accumulation — one fan-geometry definition, no duplication. Verified: full
  transmission at μ=0, Beer–Lambert attenuation (`fluence·e^{−μ·chord}`), closed leaf
  reads 0, higher μ darkens, f32.
- `helios-imaging::register_translation_ncc` (H-044b): normalized-cross-correlation
  rigid translation registration, robust on low-texture images. It maximizes
  `NCC = Σ(m−m̄)(f−f̄)/(N·σ_m·σ_f)` over the overlap; because NCC measures correlation
  (invariant to intensity offset/scale), a shift that slides all structure out of the
  overlap leaves a near-constant, zero-variance region that is *rejected* rather than
  scored as a perfect match — curing the SSD false-minimum documented for
  `register_translation` (H-044). Verified: recovers a known shift on the flat-background
  spike phantom where plain SSD is ambiguous, on a textured phantom, and is generic over
  f32. Sub-voxel/rotation/deformable registration via ritk = H-044c.
- `helios-analysis::Dvh::homogeneity_index` (H-032e): the ICRU-83 dose homogeneity
  index `HI = (D₂ − D₉₈)/D₅₀`, a standard target plan-quality metric (lower = more
  homogeneous). Verified: `0` for uniform dose, `1.92` for a 0..99 ramp (D₂=98, D₉₈=2,
  D₅₀=50); `0`-guarded when `D₅₀` is zero.
- Tooling (G-17, coverage): the coverage-instrumentation *link* is unblocked —
  `RUSTFLAGS="-Clink-arg=-fuse-ld=lld"` (LLVM lld from the MSYS2 toolchain) links the
  instrumented binaries where the mingw bfd `ld` failed, and the full suite runs
  instrumented (183 tests, 356 profraw). A residual `cargo llvm-cov` region-attribution
  issue on the GNU target still leaves the coverage *percentage* unquantified (path
  forward: grcov / MSVC / Linux CI). Recorded, not fabricated.
- `helios-analysis::gamma_index_3d_local` (H-032c): local-normalization gamma index —
  the dose-difference criterion `ΔD = criterion·D_r` scales with the *local* reference
  dose (vs a single global value), the stricter, appropriate metric where relative
  agreement everywhere matters; reference points below `low_dose_cutoff` are excluded
  (gamma 0), the standard low-dose threshold that also avoids a vanishing `ΔD`. Shares
  one impl with the global `gamma_index_3d` (a `Norm` enum selects the mode). Verified:
  equals the global gamma for uniform dose, is strictly stricter in a low-dose region
  (local γ=1.0 vs global γ=0.2 on a two-level phantom), and excludes sub-cutoff points.
- `helios-solver::deposit_ray_terma_diverging` + divergent-fan inverse-square (H-020g):
  the divergent point-source fan now applies inverse-square fluence falloff — each
  per-segment terma is scaled by `(SAD/r)²` from the focal spot (`r` = focal-to-segment
  distance), 1 at isocentre, >1 nearer the source, <1 beyond. `BeamGeometry::PointSource`
  routes through it (parallel path unchanged; shared ray-march, no duplication).
  Verified: reduces to the energy-conserving no-falloff deposition as `SAD → ∞`, and
  steepens the entry/exit dose ratio (near-source enhancement) beyond pure attenuation.
  Anisotropic beam-aligned collapsed-cone kernel = H-020h.
- `helios-analysis::Dvh::from_volume_masked` (H-032b): structure-masked (per-PTV/OAR)
  cumulative DVH built only from voxels a mask predicate selects — the per-structure DVH
  clinical plan evaluation and DVH-agreement metrics operate on. `from_volume` is now the
  `include ≡ true` case (consolidated, one code path). Verified: disjoint target/OAR masks
  yield distinct means (2.0 vs 8.0 vs whole-volume 5.0), and a single-voxel mask is a
  point DVH. RT-struct ROI rasterization (via ritk) + local-normalization gamma = H-032c.
- Runnable end-to-end example (H-041b): `helios-simulation/examples/tomotherapy_workflow.rs`
  runs the full pipeline (CT→μ→Radon/FBP recon + helical MLC delivery→divergent-fan
  dose→collapsed-cone scatter→DVH/gamma) and renders inspectable PNGs (`ct/mu/recon/dose`)
  per the Output & visual verification discipline. On the synthetic phantom it reports
  recon water-ROI μ within +0.1% of 0.06 cm⁻¹ and a 3%/2 mm self-gamma of 100%; the
  rendered images were inspected and depict the expected structure (air/water/bone
  phantom, FBP recovery, central rotational-delivery dose falloff). Adds `image`
  (PNG-only) as a dev-dep; `cargo build --examples` covers it in CI.
- End-to-end workflow validation (H-041): `helios-simulation/tests/end_to_end.rs` — a
  single integration test where one shared attenuation volume `μ` (from a CT phantom via
  `attenuation_map`) drives BOTH the imaging branch (parallel-beam Radon → FBP → water-ROI
  μ recovery within 20%; rigid registration recovers a known couch shift) AND the therapy
  branch (helical MLC delivery → divergent-fan terma deposition → collapsed-cone scatter →
  dose, then DVH mean > 0 and 3%/2 mm self-gamma 100% pass). Proves the domain / physics /
  solver / imaging / analysis / simulation layers compose across their seams. Pulls
  `helios-imaging`/`helios-analysis` as test-only dev-deps (no production cycle). This is
  the integrated imaging-delivery clinical-realism workflow on synthetic/self-consistent
  data; a runnable `examples/` + Python program on real DICOM is H-041b.
- `helios-imaging::register_translation` (H-044): IGRT rigid setup correction — the
  whole-voxel translation `s` aligning a daily image (e.g. an MVCT reconstruction) to a
  planning reference by minimizing the mean squared difference over their overlap
  (exhaustive search over `±max_shift`). The couch-shift / setup-error estimate IGRT
  applies before delivery. Verified: recovers a known applied shift exactly (positive,
  negative, zero) on a textured phantom, f32. Assumes textured images; masked/NCC
  metric, sub-voxel refinement, and rotation/deformable registration via `ritk` = H-044b.
- `helios-imaging::sirt_reconstruction` (H-030c): SIRT iterative MVCT reconstruction —
  `x ← max(0, x + λ · C⁻¹ ⊙ Aᵀ(R⁻¹ ⊙ (b − A x)))` with `A` the Radon projector, `R⁻¹`
  per-ray chord normalization, `C⁻¹` per-voxel hit normalization, and a non-negativity
  (`μ ≥ 0`) projection. Iterative and robust to noise / sparse-angle data where FBP
  streaks. The back-projection geometry is extracted into a shared `back_project_rows`
  used by both FBP and SIRT (consolidation — FBP re-expressed as ramp-filter →
  back_project, net deletion of the duplicated loop). Verified: converges to its own
  forward model (interior mean within the 15% reconstruction tolerance; whole-image L2
  edge-Gibbs-dominated < 20%), error falls monotonically with iterations, zero sinogram
  → zero image, f32.
- `helios-simulation::BeamGeometry` + divergent-fan dose accumulation (H-020f): the
  `accumulate_delivered_dose` beam model is now a seam — `BeamGeometry::Parallel`
  (small-fan approximation, unchanged) or `BeamGeometry::PointSource { source_axis_mm }`,
  where each MLC leaf's beamlet runs from a focal spot through its isocentre-plane
  offset point so beamlets **diverge with depth** (the true TomoTherapy fan). Verified:
  the point-source fan reduces to parallel as `SAD → ∞` (matching total dose within
  1e-4), and a far off-axis beamlet that stays in one detector row when parallel sweeps
  ≥3 rows under divergence (on a 1 mm grid). Existing parallel oracles unchanged.
  Anisotropic beam-aligned CC kernel + inverse-square falloff = H-020g.
- `helios-domain::load_ct_series` (H-004c, feature `dicom`): multi-slice DICOM series
  → 3-D HU `Volume`. Parses/decodes each slice, validates an identical in-plane grid
  (Rows/Columns/PixelSpacing/in-plane origin within a 1 µm tolerance), sorts by
  `ImagePositionPatient` z, derives a uniform slice spacing (rejecting a missing/duplicate
  slice), and stacks along `k` (origin at the lowest-z slice). Refactors the shared
  per-slice parse+decode into `read_slice` + `scatter_slice` (used by both
  `load_ct_slice` and the series loader — no duplication). Verified by a *shuffled*
  3-slice synthetic round-trip (sorted stacking, Δz derived, HU per slice) plus
  single-path==single-slice equivalence and empty/non-uniform error paths. A real CT
  series can now drive the full pipeline.
- `helios-domain::load_ct_slice` (H-004b, feature `dicom`): the real-input DICOM
  boundary — parses a CT/MVCT slice with the `ritk-dicom` provider, decodes the
  pixel frame with its `RescaleSlope`/`RescaleIntercept` calibration to Hounsfield
  units, and maps Rows/Columns/PixelSpacing/SliceThickness/ImagePositionPatient into a
  typed HU `Volume` on an axis-aligned `VoxelGrid`. **First consumption of the mandatory
  `ritk` Atlas component.** Feature-gated so the RITK DICOM provider stays out of the
  core build (a complete impl, not a stub). Adds `HeliosError::Dicom`. Verified by a
  deterministic synthetic-DICOM round-trip through the real parser (2×2 slice, raw
  [10,20,30,40] · slope 2 − 10 → HU [10,30,50,70], spacing/origin exact) and a
  missing-file error-path test. Multi-slice series stacking = H-004c.
- `helios-imaging::add_quantum_noise` (H-033b): deterministic MVCT quantum
  (photon-counting) noise model — `N = N₀·exp(−τ)`, Poisson draw (Gaussian
  approximation `N + √N·z`, exact for large counts), `τ' = −ln(N'/N₀)` — via a
  committed SplitMix64 PRNG (no external dep, reproducible from a seed). Adds
  `Sinogram::from_readings` (validated constructor) and `Sinogram::map_readings`
  (geometry-preserving combinator). Validated against analytical photon statistics:
  `Var(τ') ≈ exp(τ)/N₀` (10% ensemble tol), noise grows with attenuation, high-flux →
  clean line integrals, seed determinism, f32. An end-to-end `helios-imaging` test
  injects noise into the disk sinogram, reconstructs, and confirms interior-ROI noise
  exceeds the noiseless ripple and falls with photon flux — closing the MVCT
  *noise/CNR* sub-gate on synthetic data (the metrics from H-033 now run on genuinely
  noisy reconstructions).
- `helios-gpu/benches/transmission_throughput.rs` (H-043): GPU-vs-CPU scaling study for
  the Beer–Lambert transmission kernel (criterion, elements/s across 1 k–4 M). Delivers
  the performance-gate measurement instrument + a quantitative report
  (`validation_reports/2026-07-01-gpu-transmission-throughput.md`). Honest finding: the
  isolated `exp(−τ)` kernel is transfer-bound — on an RTX 5080 it reaches only
  ~0.5–0.72× a single-threaded CPU loop because each call round-trips the buffer over
  PCIe for ~1 flop/element (a correct roofline result). GPU throughput needs the
  on-device fused pipeline filed as H-043b; "competitive with VoLO" is not claimed (no
  external reference).
- `helios-analysis::image_quality` (H-033): quantitative MVCT image-quality metrics —
  reconstruction accuracy (`volume_rmse`, `volume_relative_l2_error` vs a ground-truth
  attenuation volume), noise (`roi_statistics` — mean + population std over a uniform
  ROI), contrast (`michelson_contrast`), and detectability (`contrast_to_noise_ratio`).
  Oracles: uniform-ROI zero noise, hand-computed mean/std, Michelson `(3,1)=0.5`, CNR
  `|10−4|/2=3`, RMSE identity + constant-offset, relative-L2 closed form (`0.25`),
  dimension-mismatch / zero-norm errors, f32. An end-to-end test in `helios-imaging`
  reconstructs the disk phantom (Radon→FBP) and quantifies interior-ROI accuracy
  (mean within 15 % of μ₀), background suppression, disk/air contrast (>0.85), and CNR
  (>1) with these metrics — the MVCT-reconstruction-accuracy/contrast gate on synthetic
  data. Stochastic quantum-noise injection (for end-to-end noise/CNR) = H-033b.
- `helios-solver::scatter_superposition` + `symmetric_deposition_kernel` (H-020e):
  stage 2 of the collapsed-cone / convolution dose model — spreads the delivered
  terma (stage 1) into dose. Separable 3-D convolution (`K = kₓ ⊗ k_y ⊗ k_z`, three
  `O(N·taps)` axis passes) with centred, `Σ=1`-normalized per-axis kernels; produces
  lateral penumbra (a beamlet's energy reaches off-line voxels) and depth build-up
  that the primary-only terma lacks. Oracles: `[1]`-kernel identity (differential vs
  the primary reference), interior point-source energy conservation, symmetric
  spread, off-axis penumbra, fluence linearity, kernel normalization/peaking, f32,
  and an end-to-end `accumulate_delivered_dose → scatter_superposition` composition
  test (zero-terma off-line voxel gains scattered dose). Separable-isotropic
  approximation; anisotropic forward-peaked CC kernel + divergent fan = H-020f.
- `helios-solver::deposit_ray_terma` + `helios-simulation::accumulate_delivered_dose`
  (H-020d): the delivery→dose loop. `deposit_ray_terma` ray-marches a gaia `Ray`
  through the μ volume depositing the primary-beam energy lost in each path segment,
  `w·(e^{−τ_before} − e^{−τ_after})`, into the nearest voxel; the per-segment losses
  telescope, so the returned total is exactly `w·(1 − e^{−τ})` (step-independent
  conservation oracle) and equals the summed voxel dose. `accumulate_delivered_dose`
  builds per-leaf beamlets from each `DeliveryFrame` (gantry angle → axial-plane
  direction, couch → z-slice, leaf index → lateral offset, effective fluence →
  weight) and sums their terma into a delivered-dose `Volume` — the input the DVH /
  gamma gates consume. Oracles: single central beamlet vs analytic `w·(1−e^{−μ·L})`,
  linearity in fluence, frame superposition, three-leaf offset fan, zero-fluence, f32.
  Adds `Volume::add_at` (bounds-checked scatter accumulation) and `Volume::sum`.
  Beamlets are parallel (small-fan approximation); divergent fan + lateral scatter =
  H-020e.
- `helios-python` crate (H-040): thin PyO3 binding surface (`import helios`) — the
  11th and final crate, completing the workspace roster. Geometry-free `f64`
  wrappers over the physics/planning cores: `thomson_cross_section`,
  `klein_nishina_cross_section`, `compton_mass_attenuation`, `mass_density_from_hu`,
  `optimize_beam_weights` (interpreter detached via `Python::detach` around the
  iterative solve). Untrusted-input hardening at the boundary: non-finite/non-positive
  energies and shape mismatches map to Python `ValueError`. abi3-py39 cdylib
  (`maturin`); no domain logic and no other Helios crate depends on `pyo3`. Verified
  by 13 value-semantic `pytest` equivalence tests (Thomson exact, Klein–Nishina
  Thomson-limit + monotonicity, water μ/ρ vs NIST 0.0707 cm²/g, HU→density
  calibration, identity/non-negativity planning oracles, error paths) against the
  `maturin develop` module.
- `helios-planning` crate (H-031): inverse treatment planning by projected gradient
  descent — `DoseInfluence` (linear dose model `A`, `apply`/`transpose_apply`) and
  `optimize_beam_weights` minimizing `½‖A x − d‖²` over `x ≥ 0`. Convex-convergence
  oracles: identity problem → prescription, negative target → 0, monotone objective
  decrease, diagonal least-squares solution, f32. (coeus-autodiff backend for
  non-quadratic objectives = H-031b.)
- `helios-imaging::filtered_back_projection` (H-030): MVCT reconstruction by
  Ram-Lak filtered back-projection (ramp filter + linear-interpolated back-
  projection, computed in cm so it recovers μ directly). Forward→reconstruct
  round-trip on a disk phantom recovers the interior μ (centre within 15%) with
  near-zero background — the MVCT-reconstruction-accuracy capability.
- `helios-imaging` crate (H-030a): `parallel_beam_radon` + `Sinogram` — the MVCT
  forward-projection sinogram `p(θ,s) = ∫μ dl` over projection angles and signed
  detector offsets, built on the ray-march projector. Validated against the
  analytical uniform-disk sinogram `μ·2√(R²−s²)` (2% at 0.5 mm voxels),
  angle-independence, off-object zero. FBP reconstruction = H-030.
- `helios-simulation` integrated delivery (H-020c): `simulate_helical_delivery`
  ties `HelicalDelivery` kinematics to the binary-MLC `LeafOpenTimeSinogram`/
  `MlcModel` → a time-ordered `DeliveryFrame` sequence (gantry angle + couch +
  effective per-leaf fluence with leakage/T&G). `total_delivered_fluence`
  integrates the sequence. The integrated imaging-delivery-workflow layer. Oracles:
  frame count/kinematics track the sinogram, per-frame fluence matches `MlcModel`,
  all-closed → leakage-only total, all-open → full total, f32.
- `helios-simulation` crate (H-021): `simulate_helical_sinogram` — time-dependent
  helical MVCT acquisition integrating `HelicalDelivery` (gantry rotation + couch
  translation, a helix) with the forward projector: each projection rotates the
  central beam in the axial plane at the couch `z` and forward-projects through the
  μ volume → optical depth + transmission. Analytical oracles: projection count,
  axial central-ray τ = μ·chord, uniform-cube rotational symmetry (0°=90°), couch
  monotonicity, empty→full transmission, f32. CPU reference (moirai parallel
  dispatch + fan/cone detector = H-021b).
- Geometry-stack migration (H-003c): adapted Helios to the new `leto::geometry`
  API after the upstream leto rewrite settled — `helios-math` re-exports
  `Point2/Point3/Vector3/UnitVector3` (+ gaia `Aabb`/`Ray`); `VoxelGrid` simplified
  to **axis-aligned** (origin + spacing), dropping the now-reduced leto `Isometry3`
  pose (oriented grids tracked H-003d); projector pose-rotation check removed.
  Restored the full-workspace build (97 tests, all crates incl. live GPU).
- `helios-solver` dose kernel superposition (H-013b): `dose_convolution_x`
  (dose = TERMA ⊛ forward kernel) + `exponential_deposition_kernel`. Analytical
  oracles: delta-kernel identity (dose = TERMA), normalized-kernel interior energy
  conservation, physical depth-dose build-up, empty-kernel. Now verified (was
  blocked by G-14).
- Integration wiring (H-050): `[patch]` redirecting `leto`/`eunomia`/`gaia` git
  sources to the local synchronized Atlas checkout, so Helios builds against one
  consistent source and consumes gaia's **migrated leto/eunomia geometry**.
- `helios-math` (H-003b): re-exports `gaia::{Aabb, Ray}` as the Helios geometry
  vocabulary (upstream ownership); bridge test verifies a gaia `Ray` intersects a
  gaia `Aabb` through Helios. Unblocks the voxel-DDA projector (H-011c).
- `helios-domain` binary MLC (H-020b): `LeafOpenTimeSinogram` (validated per-
  projection/leaf open-time fractions) + `MlcModel` — effective transmitted
  fluence = leakage-adjusted transmission (`open + (1−open)·τ`) minus a
  tongue-and-groove edge loss where a neighbour is more closed, clamped to `[0,1]`.
  The binary-MLC leakage/tongue-and-groove clinical-realism capability. Analytical
  oracles: closed→leakage, open→1, uniform-row no T&G loss, isolated-open-leaf
  underdose, neighbour-aware sinogram application, bounds, f32.
- `helios-domain`: `HelicalDelivery<T>` — helical TomoTherapy delivery kinematics
  (gantry rotation + couch translation + pitch synchronization). Projection/time →
  gantry angle (unwrapped + wrapped) and couch position; pitch relation
  (`couch_travel_per_rotation = pitch·field_width`), couch velocity. 7 analytical
  tests (one-rotation advances angle by 2π and couch by the pitch travel,
  projection↔time agreement, half-rotation = π, monotonic couch, f32).
- `helios-analysis` crate:
  - `Dvh`: cumulative dose-volume histogram from a dose `Volume` — `min`/`max`/
    `mean`, `volume_fraction_at_dose` (Vx), `dose_at_volume_fraction` (Dx,
    nearest-rank). Verified on uniform (step) and ramp (known quantiles) fields.
  - `gamma_index_3d`: Low's 3D gamma (dose-difference / distance-to-agreement,
    global normalization) with grid + criterion validation, and `gamma_pass_rate`.
    Analytical oracles: identical→γ=0/100% pass, γ scales with dose-ratio, 2×
    criterion→fail, f32 genericity. The 3%/2 mm quality-gate machinery.
- `helios-solver` crate:
  - `attenuation_map`: deterministic per-voxel HU→μ engine mapping a CT `Volume`
    to a linear-attenuation `Volume` (cm⁻¹) via `ρ = mass_density_from_hu(HU)` and
    `μ = (μ/ρ)·ρ` (Compton-dominated MV approximation). CPU reference — the
    differential oracle for the future GPU kernel (H-010).
  - Tests: uniform-water constant μ, air→0/bone-scaling, per-voxel closed-form
    differential match over a heterogeneous field, grid preservation, f32.
- Foundation documentation: `README.md`, `ARCHITECTURE.md` (layering + Atlas
  dependency map), and PM artifacts `backlog.md`, `CHECKLIST.md`, `gap_audit.md`,
  `SPRINT_1.md`, `SPRINT_2.md`.

### Verification
- `cargo build`, `cargo clippy --all-targets --all-features -- -D warnings`,
  `cargo fmt --check`, `cargo nextest run` (13 tests) — all green.

[0.0.1]: https://github.com/ryancinsight/helios/releases/tag/v0.0.1
