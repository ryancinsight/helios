# Helios v1.0 qualification plan

Reviewed December 2, 2026 at [Helios main](https://github.com/ryancinsight/helios/tree/640b7f9b638a548532ffbd60b1c93d8c0700d1b7).
Use the [versioned backlog](../backlog.md#versioned-sprints-through-v100) for
work status and the [checklist](../CHECKLIST.md#stable-release-checklist) for
release receipts. [ADR 0021](adr/0021-release-scope-1-0.md) governs the
research workflow, supported package set, and evidence required for release.

## Reviewed baseline

| Evidence | Result and coverage |
| --- | --- |
| Standalone source suite | `cargo nextest run --offline --locked --workspace --all-features --profile ci` on arm64 macOS, Rust 1.97.0: 338 passed, 9 GPU tests skipped. `cargo test --offline --locked --workspace --all-features --doc`: 1 doctest passed. Source and lock match the reviewed `main`. |
| Live WGPU attempt | `cargo nextest run --offline --locked -p helios-gpu --all-features --profile ci --run-ignored all` stopped at adapter discovery. Neither hardware nor fallback Metal was visible to this session. |
| Published Rust packages | All 11 cached 0.2.0 archives match their recorded SHA-256 and embedded source revision. Allocator 0.1.0 and Domain/Solver 0.2.1 match their cached sparse index checksums and embedded revisions. |
| Fresh registry consumer | A new lock with registry-only dependencies replayed CT HU and pose, canonical HDF5 values, SSD registration shift `[1,-1,0]`, analytic primary fluence, and a Coeus gradient. It used Imaging 0.2.0 and Domain/Solver 0.2.1. It resolved one Aequitas 0.5.0, Eunomia 0.12.1, and Leto 0.52.0, with no Chrono or retired `dicom-encoding`. |
| Imaging and Python distribution | Imaging 0.3.0 has a source tag at [PR #236](https://github.com/ryancinsight/helios/pull/236). The local registry cache lacks its archive and index entry. [Hosted CI](https://github.com/ryancinsight/helios/actions/runs/46919773784) built and tested a wheel. The live PyPI receipt remains open. |

### Reproduced contract gaps

These probes used bounded inputs through public APIs. Preserve each as a
regression test in its owning crate when implementing the fix.

| Finding | Reproduction at the reviewed source | Target |
| --- | --- | --- |
| Invalid ray step becomes a valid integral | `forward_project_ray` on a 16 mm central chord at 0.2 cm⁻¹ returned `Some(0.32)` with a NaN step. `RayMarchPlan` converts the count through a saturating cast. | [H-132](../backlog.md#H-132), [H-130](../backlog.md#H-130) |
| A positive total hides invalid attenuation | A 4 mm chord through three nodes with μ=[−0.4, 0, +0.8] cm⁻¹ uses two midpoint samples of −0.2 and +0.4 cm⁻¹. `forward_project_ray` returned τ≈0.04. Deposition rejected the same ray before modifying its output. | [H-148](../backlog.md#H-148) |
| Invalid delivery geometry is treated as a miss | A central leaf with zero source-axis distance (SAD) returned all 2 J/m² through the portal API and a zero-filled deposition volume. `beamlet_ray(...).ok()` erases the invalid-ray error. | [H-140](../backlog.md#H-140) |
| Unit label and output validation fail at deposition | An incident 2 J/m² over `τ = 0.32` produced `0.5477019258526181` as `AbsorbedDose`, exactly the numeric areal loss `2(1−e⁻⁰·³²)`. A NaN weight returned `Ok` and wrote NaNs into the caller's volume. | [H-141](../backlog.md#H-141) |
| Deposition accepts an incompatible destination pose | An output volume with the same shape and spacing as the attenuation grid, shifted 30 mm along x, received the same indexwise deposition as the correctly aligned volume. | [H-141](../backlog.md#H-141) |
| Short Rust prescription silently changes the objective | Two voxels, one beamlet, matrix `[1,1]`, three iterations and step 0.25 produced weight `0.578125` for `[1]` and `0.875` for `[1,1]`. The Rust loop zips slices and leaves the missing residual at zero. | [H-142](../backlog.md#H-142) |
| CT series assembly loses study identity | Two synthetic CT slices with the same in-plane geometry and different Series and Frame of Reference UIDs stacked into a `[2,2,2]` volume. The frame struct retains geometry and HU only. | [H-143](../backlog.md#H-143) |
| SSD and NCC accept different physical grids | Identical textured buffers on grids whose world origins differ by 11 mm both returned `[0,0,0]` at zero search radius. Only the fixed dimensions reach the provider. | [H-144](../backlog.md#H-144) |
| No gamma samples produces a passing fraction | Two zero fields at a 1 Gy cutoff returned `1.0` with no evaluated voxel. This is the documented helper behavior and requires an explicit reporting outcome for the qualification comparison. | [H-146](../backlog.md#H-146) |

## v0.2.2–v0.2.9 — qualify the starting cohort

1. Replay the 11 crate receipts from immutable registry artifacts. Use
   sparse index version, yanked status, archive SHA-256, normalized manifest,
   embedded `.cargo_vcs_info.json`, source tag, and exact CI run as the record.
   Finish the Imaging 0.3.0 receipt on a live registry connection and rerun
   the typed consumer against that exact version. Record the PyPI version and
   wheel hashes independently of the Cargo `helios-python` archive.
2. Review the existing solver PRs [#240](https://github.com/ryancinsight/helios/pull/240)
   and [#241](https://github.com/ryancinsight/helios/pull/241) in order. Verify
   what the precision oracles discriminate on each target. An observed glibc
   test maximum supplies evidence for that build and tested input range.
3. Exercise [H-145](../backlog.md#H-145) at `v0.2.4` on the direct tag and dispatch paths
   before the first changed crate release. Keep the pending-publish workflow's
   package-specific gate and verify its allowlist against actual manifests.
   A verification-only completion carries forward current manifest versions.

## v0.3.0–v0.3.9 — bound projection, then extend geometry

- **March admission, `v0.3.0`–`v0.3.1`.** In [the solver plan](../crates/helios-solver/src/projector.rs),
  distinguish invalid step, invalid extent/count, miss, zero-length contact,
  and a valid nonzero chord. Apply the same checked rule in read-only projection
  and deposition. Check step and request-wide limits before allocation or
  dispatch. Test `0`, `-0`, negative, NaN, infinity, a subnormal, a count that
  cannot be represented, and a finite count above the agreed work ceiling.
  Retain `ceil` across the 16 mm / 5 mm example (four samples) on f32/f64.
  Derive allowable count from supported precision and workload and capture
  a below-limit/at-limit/over-limit test before freezing the API.
- **Physical attenuation, `v0.3.2`.** Use one checked coefficient law with
  Hyperion for projection and deposition. The signed slab makes an
  aggregate-only check fail to detect invalid input. Verify the physically
  typed path and use a separate mathematical contract for any legitimate
  signed data.
- **Caller migration, `v0.3.3`.** Inventory [Radon](../crates/helios-imaging/src/radon.rs),
  [SIRT](../crates/helios-imaging/src/sirt.rs),
  [helical acquisition](../crates/helios-simulation/src/acquisition.rs),
  [dose](../crates/helios-simulation/src/dose_accumulation.rs), and
  [portal](../crates/helios-simulation/src/portal.rs). Preserve zero optical
  depth for a geometric miss. Propagate malformed ray/step as an error, also
  for an all-closed or empty batch. Validate SAD, standoff, pitch, gantry
  angle, couch position, and leaf fluence at the typed boundary. Retain
  RITK/Hyperion errors as owned provider causes where they occur.
- **Exact traversal, `v0.3.5`.** Finalize [ADR 0019](adr/0019-cell-constant-radiological-path.md)
  and test the eight specified cases against analytical lengths, beginning
  with axis-aligned, single-voxel and heterogeneous controls. A uniform
  11-node grid at 2 mm spacing supports a 20 mm node chord and 22 mm cell
  chord. Test both and preserve the existing trilinear convention. Check
  half-line origins, ties at faces/edges/vertices, pose invariance, segment
  order, and allocation-free traversal.
- **Fan rows, `v0.3.6`.** Specify signed angles and centering in the fan API.
  For source `C + SAD·r(β)` and direction `−cos(γ)·r + sin(γ)·t`, with
  `t = (−sin β, cos β)`, the parallel equivalent is `θ = β + π/2 − γ`,
  `s = SAD·sin(γ)`. Canonicalizing `θ` by a half-turn flips `s`. Compare
  matched full chords and an independent uniform-box oracle. Cover fan
  center and both signed sides, irregular angles, interior sources outside
  the full-chord contract, and the large-SAD parallel limit at fixed offset.
- **Compatibility qualification, `v0.3.7`–`v0.3.9`.** Preserve the published-source acquisition matrix
  for single-offset forward projection, complete uniform half-turn FBP, and
  sparse/limited-angle SIRT. Use an asymmetric phantom and a signed coordinate
  transform to detect flips. Quantify how the interpolating SIRT backprojection
  behaves against the forward operator with a dot-product diagnostic and
  residual history. Record the algorithm actually supported and retain fan
  reconstruction as separate work. Implement [H-144](../backlog.md#H-144)
  at `v0.3.4` and replay both registration modes during compatibility
  qualification. Account for any registration API change in the crate minor.

## v0.4.0–v0.4.9 — establish absolute dose and independent evidence

1. Trace each boundary from incident fluence to primary beam removal, local
   energy transfer, and absorbed dose at receiving voxels. Specify material,
   energy or spectrum, units, beamlet normalization, and voxel mass/volume
   dependence. Give the areal result and calibrated dose distinct types.
   Keep Hyperion's transport and coefficient ownership and Proteus's density
   ownership. Check for a suitable published energy-absorption contract in
   Hyperion before proposing a provider extension. Helios owns geometry,
   accumulation, scatter policy, and its application calibration.
2. Preserve the loss oracle `Ψ_in·(1−exp(−τ))` in J/m² and compare the
   calibrated boundary independently. At 1 MeV [NIST liquid water](https://physics.nist.gov/PhysRefData/XrayMassCoef/ComTab/water.html)
   gives `μ/ρ = 0.07072 cm²/g` and `μ_en/ρ = 0.03103 cm²/g`. The latter
   maps 1 J/m² to a collision kerma of 0.003103 Gy under the specified
   monoenergetic water model. Use the volume-averaged attenuated fluence in
   finite scoring bins. Compare absorbed-dose values where charged-particle
   equilibrium is an explicit assumption, and score buildup separately.
   Exercise changed voxel spacing or mass, absolute-scale and coefficient
   swaps, finite nonnegative inputs, and unchanged caller output on failure.
3. Wire the typed calibrated data to [DVH](../crates/helios-analysis/src/dvh.rs)
   and [gamma](../crates/helios-analysis/src/gamma.rs). Verify non-finite
   samples, empty/zero-overlap masks and no evaluated gamma samples have an
   explicit outcome. Retain raw numerical kernels with documented contracts
   where appropriate. Guard a zero or unrepresentable normalization product
   and clamp search bounds to the grid using checked arithmetic.
4. Pre-register the H-112 cases before fitting or examining differences.
   Candidate independent run: a pinned [OpenTOPAS water scoring case](https://opentopas.readthedocs.io/en/latest/examples-docs/MVLinac/WaterPhantom.html)
   with project-owned inputs, scored energy/dose and uncertainty, followed by
   a heterogeneous slab or off-axis dose profile with the same conventions.
   Record source spectrum, coordinate systems, voxel dimensions, histories,
   seeds, scoring units, normalization, masks, and independent uncertainty.
   Evaluate depth dose, an off-axis profile, and absolute dose only when the
   source normalization is traceable. Plot candidate and reference together
   with a signed residual. Derive numerical and statistical tolerances from
   resolution, reference uncertainty and agreed model accuracy, then require
   a deliberate unit/pose perturbation to fail. The [AAPM TG-119 test set](https://www.aapm.org/pubs/reports/detail.asp?docid=112)
   supplies follow-on IMRT geometry and interop fixtures after access and
   rights are verified. Freeze the allowed claim or obtain the bounded
   decision under ADR 0021 before moving to the integrated planning gate.

## v0.5.0–v0.5.9 — connect inverse planning to the dose producer

- At the planning API, use checked shape arithmetic and explicit exact-length
  and finite-value validation for matrix, weights, target and residual. Define
  empty inputs and accepted steps/iterations. Share checks between native and
  PyO3 callers and test hand and Coeus outcomes and error semantics. Preserve
  the four existing work-vector allocations independent of iteration count on
  the dense hand-optimizer path.
- Keep beamlet/dose generation in simulation, optimization in planning, and
  solver kernels below both. Specify row-to-voxel/ROI mapping, beamlet IDs and
  dose per unit of effective fluence. For command-space inputs the existing
  [MLC model](../crates/helios-domain/src/mlc.rs) includes leakage and
  neighbor-dependent edge loss. Use effective post-MLC fluence for the first
  linear contract. A command-space extension needs its own affine baseline
  or nonlinear model qualification. Compare basis vectors, zero fluence,
  mixed weights and adjoint dot products with brute-force direct delivery.
- Calculate shape and byte capacity before allocation. A dense f32 matrix
  for `256³ × 1024` already needs 64 GiB before scratch. Measure conversion
  copies and peak memory on a small dense baseline, then qualify a blocked
  or operator path only if the target workload requires it. Record voxel/
  beamlet counts, backend, precision, objective trajectory, per-iteration
  allocation count, and peak host/device bytes so the scope is reproducible.

## v0.6.0–v0.7.9 — qualify imaging identity, protocol and bindings

- Add classic CT admission before RTSTRUCT integration. Preserve the SOP,
  series, and frame identity across sorted slices. Reject mixed identities,
  non-CT or out-of-scope multi-frame data, conflicting orientation/position,
  and duplicate SOP or slice coordinates. Explicitly test signed stored bits,
  rescale, orientation precision, out-of-scope transfer syntax, and LPS
  landmarks from [DICOM PS3.3 C.7.6.2](https://dicom.nema.org/medical/dicom/current/output/chtml/part03/sect_C.7.6.2.html).
  Preserve classic CT writer/reader behavior for conformant input. Keep
  a licensed public or de-identified fixture in addition to malformed
  synthetic cases, with recorded rights, provenance and checksum.
- Locate or request a published RITK typed RTSTRUCT surface. The locked
  `ritk-dicom` 0.6.0 source review found no RTSTRUCT-specific API. Map the
  accepted subset using [Structure Set](https://dicom.nema.org/medical/dicom/current/output/chtml/part03/sect_C.8.8.5.html)
  and [ROI Contour](https://dicom.nema.org/medical/dicom/current/output/chtml/part03/sect_C.8.8.6.html)
  modules. Require round-trip ROI identifiers and consistent referenced
  series/images/frame. Exercise `CLOSED_PLANAR`, `CLOSEDPLANAR_XOR`,
  unsupported contours, off-plane points, duplicate references and oblique
  asymmetry. Compare analytic mask volume and landmarks with an independent
  reader/rasterizer on identical data. Replay the HDF5 archive contract
  separately, including canonical representation and rejection before reads.
- Bind a small, approved workflow through existing Rust entry points. Define
  Python exception mapping, accepted path types and array shape/dtype/units,
  copy and lifetime policy, and GIL release. First prove the existing five
  exports from an installed native wheel with strict `.pyi` and `py.typed`
  checks. Then use the validated CT fixture for one Rust/Python differential.
  Run fresh environment installs at the CPython floor and current supported
  version per advertised wheel architecture and verify wheel and sdist metadata.

## v0.8.0–v1.0.0 — qualify deployable capabilities and freeze them

- WGPU projection currently uses axis-aligned f32 data. Admit rotated grids
  through an explicit CPU path when one is selected. Probe unsupported
  geometry and invalid lengths before any dispatch. For the live tests
  capture adapter/backend/driver, jobs and exact artifacts. Compare central,
  oblique-ray, near-face and forward-half-line fixtures, valid misses, and
  invalid coefficient or step errors. Check sample-count precision and
  resource bounds with Hephaestus through [H-147](../backlog.md#H-147).
  Scope any unqualified hardware/backend out of the advertised matrix.
- Partition/reconcile the existing benchmark instrument under H-120 before
  the replicated baseline. Run CPU projector/dose, GPU transfer and resident
  projection, planning and DVH families separately. Capture cold compile,
  steady wall time, allocation/peak memory and adapter identity. Compare
  candidate and baseline with the same runner and instrument. Keep test and
  performance runs independent of fixture downloads.
- Rehearse `cargo package` and publish dry-run against normalized package
  manifests, with topological normal/build dependency waves. Reconcile
  test-only edges separately. Freeze public error, feature, unit, provider
  type, axis/grid, archive and Python ABI contracts in beta. Exercise a
  fresh consumer and approved reverse dependencies on pinned artifacts.
  Rerun those gates at the exact RC with reviewed evidence. Record any
  stable-only manifest/lock changes and replay registry and wheel installs
  after promotion. If promotion stops mid-cohort, retain successful immutable
  receipts, hold dependents, and publish a replacement patch for any version
  that needs correction. Rehearse the recovery path without publishing.

### Package dependency and feature gates

- At the reviewed manifest, Quantities is the shared foundation. Math
  consumes it. Domain, Physics and Planning then consume Quantities/Math.
  Solver consumes Domain/Physics, and Imaging/Simulation consume Solver.
  GPU consumes Domain/Math/Quantities and uses Solver for tests. Python
  consumes Physics and Planning. Allocator is independent and is used by
  program/test targets, including internal `xtask`. Generate the exact
  dependency waves again from normalized release manifests as these edges
  move. In particular, check the Analysis/Imaging test-only cycle in a
  registry replay before invoking the publisher.
- Prove Math with and without `geometry`, Domain in the default/`dicom`/
  `storage`/combined configurations, and Planning with and without
  `autodiff`. Verify the Python wheel's actual feature closure separately
  from Cargo's workspace all-feature build. Record active provider versions
  and compile one typed cross-crate consumer at each affected series exit.
- A package receipt pairs the repository sprint with the package name and
  version, manifest features, source commit, artifact checksum, and
  exact test run. If a sprint is evidence-only, identify the previously
  published artifact or candidate source it exercised in the checklist.
