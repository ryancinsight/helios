# Helios Checklist (tactical)

[Atlas v1 dependency backlog and release checklist](docs/atlas-v1-handoffs.md)


## helios-solver 0.2.1

- [x] [patch] Share the checked cm⁻¹ conversion and use dimensioned ray steps for radiation deposition and primary fluence. Verify analytic slab and invalid-input cases in the solver suite.

## Stable release checklist

Follow the [versioned sprints](backlog.md#versioned-sprints-through-v100) and
[release scope](docs/adr/0021-release-scope-1-0.md). Use the
[qualification plan](docs/v1-qualification.md) for the test inputs and expected
outcomes. Attach each receipt to its checkpoint with the exact commit,
package/feature set, toolchain and platform.

- [x] H-HDF5-IEEE against published Consus HDF5 0.6.0. Exact canonical bytes
  and values, datatype rejection for both datasets, and the contiguous read
  above 64 MiB passed. Preserve this as the storage regression baseline.
  [Evidence and close-out](https://github.com/ryancinsight/helios/pull/239)
- [x] Establish the typed sinogram geometry baseline at the Imaging 0.3.0
  source tag. Preserve single-offset forward projection, the complete
  uniform half-turn FBP contract, and limited-angle SIRT.
  [Implementation and tests](https://github.com/ryancinsight/helios/pull/236)
- [x] Verify the 11 cached 0.2.0 archives against their checksums and source
  revisions. Replay the registry-only CT/HDF5/registration/fluence/planning
  smoke test with Imaging 0.2.0 and Domain/Solver 0.2.1.
  [Baseline and remaining receipts](docs/v1-qualification.md#reviewed-baseline)

### Numbered sprint checklist

Use the backlog's deliverable and exit for each checkbox. Record the exact
source SHA and gate result before checking it. When an exit needs more work,
add the next patch number and carry the failed evidence forward. Stable
promotion includes the [Atlas qualification record](https://github.com/ryancinsight/atlas/blob/17b0124a7548ad81e817284afc5cb115c1d1bc78/docs/parity/repositories.json).

**[v0.2 series — active cohort](backlog.md#sprint-series-v02)**

- [ ] `v0.2.2` — Match archive, manifest, checksum and source-tag ledger.
- [ ] `v0.2.3` — Verify Imaging registry outcome and clean typed Rust consumer.
- [ ] `v0.2.4` — Prove package-specific release gate and rejection paths.
- [ ] `v0.2.5` — Reconcile live PyPI and the independently built wheel.
- [ ] `v0.2.6` — Verify solver exponential error bounds on named targets.
- [ ] `v0.2.7` — Demonstrate the revised tolerances reject an amplified error.
- [ ] `v0.2.8` — Check ROI oracles and negative controls in both precisions.
- [ ] `v0.2.9` — Accept the verified starting package cohort and known discrepancies.

**[v0.3 series — projection and registration](backlog.md#sprint-series-v03)**

- [ ] `v0.3.0` — Record fallible API contract, callers and regression inputs.
- [ ] `v0.3.1` — Bound checked ray counts and preserve the divisible-chord oracle.
- [ ] `v0.3.2` — Reject negative physical attenuation before reduction.
- [ ] `v0.3.3` — Propagate invalid geometry and preserve legitimate misses.
- [ ] `v0.3.4` — Reject mismatched physical grids in both registration modes.
- [ ] `v0.3.5` — Verify exact cell paths, pose and boundary cases.
- [ ] `v0.3.6` — Verify signed fan mappings against analytic and parallel rays.
- [ ] `v0.3.7` — Check coordinate conversion values, bounds and cost.
- [ ] `v0.3.8` — Replay reconstruction and provider compatibility.
- [ ] `v0.3.9` — Qualify packages and test downstream API migration.

**[v0.4 series — calibrated dose and metrics](backlog.md#sprint-series-v04)**

- [ ] `v0.4.0` — Review physical units, normalization and stated model.
- [ ] `v0.4.1` — Preserve areal loss and prove invalid outputs stay untouched.
- [ ] `v0.4.2` — Verify coefficient roles and independent water anchors.
- [ ] `v0.4.3` — Match calibrated absolute scale and finite-bin reference.
- [ ] `v0.4.4` — Prove receiving mass/spacing and scatter accounting.
- [ ] `v0.4.5` — Test DVH values, invalid samples and empty ROI.
- [ ] `v0.4.6` — Check gamma sample counts, extreme bounds and outcomes.
- [ ] `v0.4.7` — Measure ROI performance and replay conversion oracles.
- [ ] `v0.4.8` — Attach H-112 reference, uncertainties and failing controls.
- [ ] `v0.4.9` — Accept the dose scope and replay known-scale dose-to-DVH.

**[v0.5 series — inverse planning](backlog.md#sprint-series-v05)**

- [ ] `v0.5.0` — Specify linear effective-fluence and indexing semantics.
- [ ] `v0.5.1` — Reject invalid shapes and capacity before allocating.
- [ ] `v0.5.2` — Verify the native optimizer's step, inputs and convergence.
- [ ] `v0.5.3` — Match Coeus gradients and exercise feature/error parity.
- [ ] `v0.5.4` — Match produced influence bases to direct simulation.
- [ ] `v0.5.5` — Reproduce mixed-weight dose, objective and ROI landmarks.
- [ ] `v0.5.6` — Measure construction copies and iteration allocations.
- [ ] `v0.5.7` — Demonstrate the capacity limit and supported workloads.
- [ ] `v0.5.8` — Run Rust/Python optimizer migration and example cases.
- [ ] `v0.5.9` — Qualify the planning package(s) and record memory budgets.

**[v0.6 series — CT, RTSTRUCT and archive interoperability](backlog.md#sprint-series-v06)**

- [ ] `v0.6.0` — Define the accepted object, identity and coordinate scope.
- [ ] `v0.6.1` — Verify frame class, signed bits and calibrated HU.
- [ ] `v0.6.2` — Validate series/frame UID and duplicate rejection.
- [ ] `v0.6.3` — Compare oblique LPS landmarks with independent values.
- [ ] `v0.6.4` — Pin the typed RITK RTSTRUCT provider and test identity.
- [ ] `v0.6.5` — Verify contour topology and broken-reference behavior.
- [ ] `v0.6.6` — Check rasterized holes, ROI volume and oblique landmarks.
- [ ] `v0.6.7` — Verify RTSTRUCT round trip with a separate reader.
- [ ] `v0.6.8` — Replay licensed CT/RTSTRUCT and canonical HDF5 checks.
- [ ] `v0.6.9` — Qualify the released provider and clean feature matrix.

**[v0.7 series — Python](backlog.md#sprint-series-v07)**

- [ ] `v0.7.0` — Pin supported ABI, workflow, types and errors.
- [ ] `v0.7.1` — Check installed input validation on current exports.
- [ ] `v0.7.2` — Inspect PEP 561 wheel metadata and run strict typing.
- [ ] `v0.7.3` — Exercise the thin CT binding, ownership and GIL behavior.
- [ ] `v0.7.4` — Match clean Python values/rejections against Rust.
- [ ] `v0.7.5` — Pass fresh installs at the Python and platform bounds.
- [ ] `v0.7.6` — Match wheel, sdist, ABI tags and artifact checksums.
- [ ] `v0.7.7` — Rehearse protected PyPI promotion and version rejection.
- [ ] `v0.7.8` — Run installed-user examples and migration checks.
- [ ] `v0.7.9` — Qualify the distribution and exact support matrix.

**[v0.8 series — GPU and performance](backlog.md#sprint-series-v08)**

- [ ] `v0.8.0` — Bound the advertised CPU/WGPU capability matrix.
- [ ] `v0.8.1` — Reject over-budget rays before GPU dispatch.
- [ ] `v0.8.2` — Exercise geometry, step and value errors without an adapter.
- [ ] `v0.8.3` — Match live GPU projection to independent chord/CPU values.
- [ ] `v0.8.4` — Match live HU mapping and transmission to CPU.
- [ ] `v0.8.5` — Test explicit fallback, CPU-only and unsupported pose.
- [ ] `v0.8.6` — Attach live results for advertised adapters and drivers.
- [ ] `v0.8.7` — Verify the benchmark schedule, instrument and verdict.
- [ ] `v0.8.8` — Capture replicated timing and peak memory on fixed inputs.
- [ ] `v0.8.9` — Review perf budgets, device scope and package receipts.

**[v0.9 series — integrated candidate](backlog.md#sprint-series-v09)**

- [ ] `v0.9.0` — Draft the supported package/API/file/feature inventory.
- [ ] `v0.9.1` — Replay historical input and archive compatibility.
- [ ] `v0.9.2` — Replay the complete versioned CT-to-plan research study.
- [ ] `v0.9.3` — Verify reverse consumers, type identity and allocator rules.
- [ ] `v0.9.4` — Check the book, executable examples, links and figures.
- [ ] `v0.9.5` — Pass the feature, compiler, wheel and GPU support matrix.
- [ ] `v0.9.6` — Dry-run package bundles and SemVer in dependency order.
- [ ] `v0.9.7` — Rehearse exact Python distributions and doc promotion.
- [ ] `v0.9.8` — Rehearse partial release recovery and verify board closure.
- [ ] `v0.9.9` — Approve beta scope, references and eligibility for freeze.

**[Stable qualifiers](backlog.md#sprint-series-v10)**

- [ ] `v1.0.0-beta.1` — Freeze approved contracts and pass exact beta migration.
- [ ] `v1.0.0-rc.1` — Run fmt, warning-denied Clippy/rustdoc, locked Nextest and doctests, package/SemVer, book and benchmark gates and clean-consumer replay with zero open in-scope correctness blockers.
- [ ] `v1.0.0` — Promote dependency-first from approved RC source and confirm published package, wheel, consumer and Atlas receipts.

### Crate checkpoints

Baselines are manifest versions at [reviewed main](https://github.com/ryancinsight/helios/tree/640b7f9b638a548532ffbd60b1c93d8c0700d1b7).
Each crate works through its applicable numbered repository sprints below.
Record its actual version at each sprint exit. A package patch series records
every increment from its current `z` through `.9` or beyond when continued
qualification is needed, using the current artifact for evidence-only slots.
The planned package version is the next candidate when the scoped change
ships. Derive publish order and dependent bumps from the final API/type
changes and normalized manifests. Split inherited versions where needed for
selective releases.

| Package | Manifest baseline | Numbered development sprints and candidate package versions | Required crate evidence before stable |
| --- | --- | --- | --- |
| `helios-allocator` | `0.1.0` | `v0.2.2`, `v0.2.4` and `v0.5.6` verify archive, macro and allocations. Candidate `0.1.1` if compatibility work ships. `v0.9.3` and `v0.9.5` qualify independently. | Example/binary installs the allocator once; library dependency graph keeps allocator selection with the application. Verify supported compiler floor. |
| `helios-quantities` | `0.2.0` | `v0.3.0`–`v0.3.2` and `v0.4.0`–`v0.4.2` verify shared errors and unit contracts. Candidate `0.2.1` for compatible corrections or `0.3.0` for new public contracts. | Aequitas unit identity, invalid-value rejection, and checked conversion cases at f32/f64. |
| `helios-math` | `0.2.0` | `v0.3.1`, `v0.3.5`, `v0.3.7` and `v0.6.3` qualify geometry/index helpers. Candidate `0.2.1` for compatible fixes. `v0.9.3` and `v0.9.5` qualify consumers. | Default and reduced features; Leto/Gaia geometry and Eunomia scalar identity in a downstream compile. |
| `helios-domain` | `0.2.1` | `v0.2.2`–`v0.2.3` reconcile published storage and CT. `v0.6.0`–`v0.6.9` work toward `0.3.0` for typed RTSTRUCT; `0.2.2` if an earlier compatible fix ships. | Oblique grid and native CT values, RT references, storage fixtures and feature matrix. |
| `helios-physics` | `0.2.0` | `v0.4.0`–`v0.4.3` qualify material/spectrum/calibration. Candidate `0.3.0` if a public adapter ships; a compatible correction starts at `0.2.1`. | HU calibration bounds and reference physics values; one Hyperion coefficient and Proteus density identity. |
| `helios-solver` | `0.2.1` | `v0.2.6`–`v0.2.7` verify existing kernels; compatible fixes start at `0.2.2`. Target `0.3.0` after `v0.3.9` for fallible projection and `0.4.0` after `v0.4.9` for calibrated dose. | ADR 0019 values, bounded march, conservation, absolute dose, reference comparison and CPU/GPU differential. |
| `helios-analysis` | `0.2.0` | `v0.2.8` compatible ROI work can qualify `0.2.1`. `v0.4.5`–`v0.4.9` calibrate metrics for `0.3.0` if the public contract changes. `v0.6.5`–`v0.6.9` add contour integration in the next eligible minor. | DVH units, gamma normalization, ROI edge cases and numerical rounding in both precisions. |
| `helios-imaging` | `0.3.0` | `v0.2.3` reconcile source and registry. `v0.3.0`–`v0.3.9` work toward `0.4.0` for fallible projection/fan/registration migration. `0.3.1` applies to a compatible fix on a confirmed 0.3.0 release. | Geometry/reconstruction matrix, signed chord oracles, differential registration, and Apollo FFT/RITK dispatch. |
| `helios-simulation` | `0.2.0` | `v0.3.3`–`v0.3.9` migrate caller errors. `v0.4.3`–`v0.4.9` finish calibrated delivery, then `v0.5.4`–`v0.5.9` expose the influence seam. Assign `0.3.0` to the first changed public cohort and the next available minor to later public changes. | Helical delivery, typed dose/fluence and portal, known-scale replay and H-114 handoff. |
| `helios-planning` | `0.2.0` | `v0.5.0`–`v0.5.9` target `0.3.0` for H-142/H-114; compatible follow-up starts at `0.3.1`. | Direct/composed dose, hand/autodiff gradients, checked dimensions, layout and peak memory. |
| `helios-gpu` | `0.2.0` | `v0.8.0`–`v0.8.9` qualify dispatch. Candidate `0.2.1` for compatible fixes or `0.3.0` for a public capability/dispatch change. | Live CPU/WGPU parity, backend errors, memory limits and supported geometry. |
| `helios-python` | `0.2.0` (Cargo) | `v0.2.5` reconcile distribution. `v0.5.8` exercises optimizer migration. `v0.7.0`–`v0.7.9` target `0.3.0` for workflow bindings after any compatible `0.2.1` package repair. | Clean installed wheel, ABI/platform and stub tests; verify Cargo, wheel and PyPI versions independently. |
| `xtask` | `0.1.0` (internal) | `v0.5.6` instrument allocations, `v0.8.7`–`v0.8.8` complete H-120, and `v0.9.4`/`v0.9.6` rehearse book and release. | Benchmark/book tooling preserves commands and verdicts. `publish = false` stays in effect. |

Every approved public package has a `1.0.0` checkpoint after beta and RC.
Record its public surface, feature matrix, consumer and distribution evidence
before assigning `1.0.0`. Where a package remains on 0.x, record the authority's
scope decision and its supported dependency role in the stable cohort.

## Release target 0.2.0

- [x] [major] Align the provider requirements for the 11 affected crates.
- [ ] [major] Verify the exact registry lock and required hosted checks.
- [ ] [major] Verify all archives, the standalone Chrono-free registry graph,
  and the native DICOM and registration value tests.

## Release target 0.1.0 on crates.io

- [x] [patch] Verify the native DICOM cutover and Aequitas 0.4 package graph.
- [x] [patch] Verify the exact merged workspace, publish, and test a fresh consumer.

## H-073 and H-129 — Native RITK DICOM provider [patch]

- [x] Resolve the locked RITK 0.5 dataset and decoder.
- [x] Verify the all-feature, all-target dependency graph excludes Chrono
      and the retired DICOM charset backend. Remove both audit holds.
- [x] Pass 54 locked `helios-domain` tests with all features at RITK
      `0602cfe8`. The native deflate round trip preserves the grid pose and
      the analytical HU values. Warning-denied Clippy and advisories pass.
- [x] [patch] Resolve and test the Aequitas 0.4 release graph without a
      pre-existing lockfile. See
      [the release evidence](gap_audit.md#aequitas-04-and-native-ct-release).

## current session — H-118a typed Python surface [patch] — in-progress

- [x] Add the five-function `helios.pyi` contract and `py.typed` marker.
- [x] Include both files in the maturin wheel and enforce missing Rust docs;
      disable the unsupported cdylib Rust test target so the workspace doctest
      gate can traverse the binding package.
- [x] Verify the stub and wheel contents against the built extension contract.
      Maturin emits `helios.pyi` and `helios/py.typed` without a duplicate
      root marker; mypy 2.3.1 resolves a consumer snippet in strict mode.
- [ ] Run the binding, package, and provider documentation gates; push the
      exact head for hosted verification.

## current session — H-103a executable book oracle [patch] — done

- [x] Add a self-contained Rust analytical check to the Compton chapter. Its
      tolerance is derived from the supplied electron-radius precision and
      f64 rounding.
- [x] Run `mdbook test docs/book` (one executable Rust sample passes),
      `mdbook build`, and `mdbook-linkcheck2 --standalone --no-cache`.
- [ ] Synchronize the changelog and push the exact head for hosted Pages
      verification.

## Codex — H-100 Themis GPU placement ownership [arch] [minor] — done 2026-08-05

- [x] Alias the provider's actual package identity (`themis-topology`) in the
      Helios workspace SSOT and add only the owning `helios-gpu` edge.
- [x] Replace GPU `upload`/allocation defaults in attenuation, projection, and
      transmission with Themis `PlacementHint::Tier(MemoryTier::Device)`;
      transmission uses a caller-owned output so the fused operation does not
      hide an unhinted allocation.
- [x] Keep placement vocabulary in Themis/Hephaestus and do not add a direct
      Melinoe dependency; Melinoe remains transitively owned by Moirai.
- [x] Retain the exact `helios-gpu -> themis-topology` lock edge without
      retaining unrelated overlay regeneration.

Evidence: touched-file Rustfmt and `git diff --check` pass. Unlocked/offline
focused `helios-gpu` check, warning-denied Clippy, and Nextest pass (10/10);
doctest collection passes with no executable doctests. Locked metadata/build
commands remain blocked by the pre-existing Helios sibling-provider overlay:
Cargo requests a 141-line source/patch lock reconciliation; that broad
regeneration was not retained. The current lock contains the intentional direct
`themis-topology` edge. Existing dirty workflow changes remain outside H-100.

## Codex — H-097 typed Radon imaging geometry [arch] [major] — done 2026-08-02

- [x] Carry `Angle<T>` and `Length<T>` through `Sinogram`, Radon, FBP, SIRT,
      noise, examples, and workflow validation; extract radians/millimetres/
      centimetres only at scalar formula and mesh boundaries.
- [x] Refresh `Cargo.lock` after the earlier provider rev-pin removal so the
      standalone `--locked` gate resolves the current git source identities.
- [x] Record the breaking contract in ADR 0016 and document that this real
      imaging law has no Eunomia imaginary or complex unit.
- [x] Run standalone locked check, focused Nextest, warning-denied Clippy,
      doctests, Rustdoc, touched-file Rustfmt, and diff checks.

Evidence: standalone locked imaging check passes; Nextest run
`26905c71-03f1-447a-be77-df0c84278c3c` passes 33/33; warning-denied Clippy,
doctests, Rustdoc, touched-file Rustfmt, and the analysis validation example
check pass. The downstream simulation gate remains externally blocked by
Moirai/Mnemosyne provider diagnostics recorded in `gap_audit.md`.

## Codex — H-090 typed gamma physical criteria [arch] [major] — done 2026-07-23

- [x] Type gamma distance-to-agreement and search radius as Aequitas
      `Length<T>`; type normalization, cutoff, and pass-rate thresholds as
      `AbsorbedDose<T>` while retaining scalar gamma and pass-rate results.
- [x] Migrate analysis/simulation callers, examples, tests, and book snippets;
      add ADR 0007.
- [x] Run focused analysis/simulation gates, mdBook, and warning-denied
      diagnostics; locked metadata remains externally blocked by unrelated
      sibling-provider manifest drift and was not changed.

## Codex — H-091 typed delivery physical quantities [arch] [major] — done 2026-07-23

- [x] Carry `EnergyPerArea<T>` through `DeliveryFrame`, collimation, portal
      transmission, and total delivered fluence; type all public delivery and
      beam geometry distances as Aequitas `Length<T>`.
- [x] Convert typed quantities once at the millimetre-based ray/voxel kernel
      boundary; migrate simulation callers, examples, tests, and book snippets
      without retaining scalar compatibility wrappers.
- [x] Verify simulation nextest 38/38, analysis nextest 31/31, all-target
      checks, warning-denied Clippy, doctests, Rustdoc, mdBook, and format.
      Locked metadata remains externally blocked by unrelated sibling-provider
      manifest drift; the generated lockfile changes were not retained.

## Codex — H-089 typed DVH dose metrics [arch] [major] — done 2026-07-23

- [x] Return Aequitas `AbsorbedDose<T>` from DVH extrema, mean, nearest-rank
      dose queries, and gEUD; accept typed dose thresholds for Vx, TCP, and
      NTCP.
- [x] Migrate all Helios analysis/simulation callers, examples, benchmarks,
      and book snippets with explicit `into_base()`/`in_unit::<Gray>()` scalar
      boundaries; add ADR 0006.
- [x] Verify analysis nextest 31/31, simulation end-to-end nextest 3/3,
      all-target checks, warning-denied Clippy, doctests, Rustdoc, and format.
      Locked metadata is externally blocked by unrelated sibling-provider
      manifest drift; offline checks passed without retaining generated lock
      changes.

## Codex — H-011b NIST X-ray mass-attenuation data [minor] — done 2026-07-17

- [x] Pin the authoritative NIST X-ray source, supported material set, energy
  grid, and absorption-edge interpolation contract in Rustdoc and the audit.
- [x] Add one typed, allocation-free material/energy lookup API that returns
  validated `MassAttenuation` values without a consumer-side table copy.
- [x] Add source-value, boundary, interpolation, and `f32`/`f64` tests; run
  package formatting, warning-denied Clippy, nextest, doctests, and rustdoc.
  `helios-physics`: fmt and Clippy clean; nextest 37/37; doctests 0/0;
  rustdoc clean; semver checks 196/196 (baseline `origin/main`, assumed minor).

### H-003d [minor] done — oriented `VoxelGrid`

- [x] Consume Leto 0.38's checked rotation-column contract through
  `helios-math`; store one local-index-to-world `Isometry3` in `VoxelGrid`.
- [x] Preserve the axis-aligned constructor as the identity-pose case; verify
  rotated f32/f64 index/world mapping and inverse round trips.
- [x] Transform CPU projector/deposition clipping into scaled-index space;
  serialize and validate the full pose through HDF5; reject the unsupported GPU
  pose before upload rather than dropping rotation.
- [x] Regenerate the locked 0.1.0 provider graph under Rust 1.95. Package
  `fmt`, warning-denied Clippy, doctests, rustdoc, and nextest pass; nextest
  runs 104/104 domain/solver/GPU tests, including live-GPU differentials.
  Workspace example compilation and `cargo fmt --all --check` pass. Semver
  checks pass 196/196 each for `helios-domain`, `helios-math`,
  `helios-solver`, and `helios-gpu`. H-004d is done: Helios uses RITK's
  provider-owned `ImageOrientationPatient` constant (local duplicate
  deleted), `CtVolume`/`MvctVolume` modality newtypes are delivered with
  round-trip tests, and RITK PR #149 (merged Aug 2026) is no longer a gate.

## Codex — H-065 Moirai 0.3 provider-graph refresh [patch] — done 2026-07-15

- [x] Regenerated `Cargo.lock` after Moirai 0.3.0 retired the unowned NUMA
  iterator and benchmark. Helios does not consume that removed surface.
- [x] `cargo check --workspace --examples --all-features` resolves every
  Moirai package at 0.3.0 and compiles the complete example graph.
- [x] Evidence tier: compiler-checked dependency resolution and example
  compilation; this lock-only change adds no Helios behavior.

### H-061 done — all runnable examples and DICOM graph audited (2026-07-14)

The three existing examples (`validate_foundation_units`,
`voxel_grid_construction`, and `tomotherapy_workflow`) compile with
`cargo check --workspace --examples --all-features` and
`cargo build --workspace --examples --all-features` against the synchronized
Atlas graph. The mdBook relative-link audit passes for `docs/book/SUMMARY.md`.
Helios consumes `ritk-dicom` for parsing, typed attributes, transfer-syntax
selection, and pixel decoding; Helios has no direct DICOM dependency.
`cargo metadata --locked` passes,
and the lockfile contains no `ndarray` package entry. Evidence tier: compile-
time/build verification plus manifest/lockfile inspection; mdBook rendering is
not claimed because `mdbook` is not installed on this host.

### H-020k done — gaia-`Aabb` collimator field aperture + delivery collimation (jaw field-shaping + penumbra). Next: wire aperture into the dose pipeline / oriented-scatter perf — `todo`

`helios-domain::FieldAperture` (open field = gaia `Aabb`, geometric edge penumbra via box
SDF; `contains` → `Aabb::contains_point`) + `helios-simulation::collimate_frames` (scales
per-leaf fluence by aperture transmission at `(lateral_offset, couch_mm, 0)`). Oracles:
centre→1/far→0/edge→0.5/penumbra-ramp/monotone/typed-errors/f32; field-shaping consumer
(narrow aperture → edge leaves 50%, outside 0, machine state preserved, never increases
fluence). Deepens mandated gaia consumption; the last modelled delivery gap at fluence
level. (Full per-beamlet geometric occlusion in the dose ray-trace remains a follow-on.)

### (prior) H-033c done — per-structure plan evaluation demonstrated end-to-end

Integration test `per_structure_plan_evaluation_over_delivered_dose`: helical delivery →
beam-following collapsed-cone dose → central-PTV vs off-axis-OAR masked DVH → gEUD → TCP
(PTV) / NTCP (OAR). Clinical-plausibility oracles: target hotter than OAR (rotational
convergence), PTV gEUD > OAR gEUD, PTV TCP>0.5, OAR NTCP<0.5, all well-formed.

### (prior) H-033/H-033b done — radiobiology metrics + per-structure DVH outcome methods

Superseded by H-076: Asclepius now owns these laws, and Helios retains only the
zero-copy DVH receiver boundary.

New `helios-analysis::radiobiology`: `generalized_eud` (**promoted from planning** — a dose
metric, no longer gated behind the `autodiff` feature; now generic over Scalar),
`tcp_logistic` (Niemierko), `ntcp_lkb` (Lyman–Kutcher–Burman, via eunomia `erfc`). Oracles:
gEUD power-mean bounds/monotonicity, TCP [0,1]/0.5-at-TCD50/slope, **NTCP vs the normal CDF
at published Φ(±1)=0.8413/0.1587**, f32. Architectural realignment: the metric now lives in
analysis (SoC); planning's EUD objective is unchanged and its tests use an independent inline
gEUD oracle, so planning keeps its lean core+math deps (no geometry-stack pull).

### (prior) H-031d done — generalized-EUD biological objective on the coeus tape

Updated by H-076: `asclepius-coeus` now owns the gEUD tape construction.

`generalized_eud` (gEUD = (mean(D^a))^(1/a)) + `EudPenalty`/`eud_objective_gradient_autodiff`
— a one-sided gEUD hinge whose gradient w.r.t. beam weights flows by reverse-mode AD
through matmul/pow/mean (no closed form). Oracles: power-mean bounds + monotonicity +
uniform invariance; tape value == analytic gEUD; **autodiff gradient == central finite
difference** (differential oracle over the whole tape); inactive-hinge zero; typed errors.
Concurrency note: a transient peer coeus WIP (uncommitted topk.rs deletion) briefly broke
the build; detected, left untouched, self-reconciled. A test threshold I first wrote was
analytically unsound (gEUD→max is slow, (1/N)^{1/a}); corrected to rigorous power-mean
bounds, not weakened.

### (prior) H-041c done — beam-following poly-energetic dose demonstrated end-to-end

`tomotherapy_workflow` example upgraded to `accumulate_delivered_dose_anisotropic` +
`CollapsedCone::poly_forward_peaked`; ran it and **inspected the dose render**
(centrally-concentrated with smooth penumbra — correct rotation-averaged forward-peaked
helical delivery; recon μ +0.1%, self-gamma 100%). Added integration test
`beam_following_poly_energetic_dose_end_to_end`: non-negativity, energy conservation
(dose≤terma, >85% retained), positive DVH, 3%/2 mm self-gamma 100%. Examples build gate
(`cargo build --examples`) green.

### (prior) H-020j done — poly-energetic (beam-hardened) collapsed-cone kernels

**helios-solver**: `poly_forward_peaked_kernel` + `SpectralComponent` — energy-fluence-weighted
convex combination of monoenergetic `forward_peaked_kernel`s (beam hardening: harder
components reach farther downstream). **helios-simulation**: `CollapsedCone::poly_forward_peaked`
(two constructors share a private `from_beam_kernel` SSOT). Oracles: single-component reduces to
mono (kernel 1e-15, delivered dose 1e-13), weight scale-invariance + Σ=1, harder spectrum →
higher downstream/upstream ratio + downstream centroid shift, empty→identity, f32.

### (prior) H-020i done — beam-following anisotropic delivered dose (rotated cone axes)

**helios-solver**: `directional_convolve` (oriented 1-D convolution along any unit vector,
trilinear gather) + `oriented_forward_scatter` (forward-peaked collapsed cone along an
arbitrary beam direction, Gram–Schmidt lateral basis). **helios-simulation**:
`CollapsedCone` + `accumulate_delivered_dose_anisotropic` — scatters each frame's terma
along that frame's gantry direction before summing, so forward-peaking follows the
rotating beam; per-frame beamlet deposition extracted to a shared `deposit_frame_terma`
(SSOT, `accumulate_delivered_dose` behavior unchanged). Oracles: axis reduction to the
separable pipeline (1e-10), oblique downstream>upstream + lateral symmetry, conservation,
delivered-dose centroid shifts downstream under forward-peaking, linearity, f32. This
wires the H-020h capability into actual delivered dose at real gantry angles.

### (prior) H-020h done — anisotropic beam-aligned collapsed-cone scatter (grid-axis)

`forward_peaked_kernel` (asymmetric up/downstream ranges, Σ=1) +
`anisotropic_scatter_superposition` (forward-peaked along the beam axis, symmetric
lateral) on a generalized `convolve_axis_at`. The anisotropy oracle caught a real
defect — the gather was correlation, not convolution (invisible to symmetric kernels,
inverts asymmetric ones) — fixed with symmetric results bitwise-unchanged. Verified:
exact reduction to the symmetric case, downstream > upstream, lateral symmetry,
interior conservation, f32/axis-select. The last modelled dose-fidelity gap at the
axis-aligned level is closed; rotated per-gantry cones = H-020i.

### (prior) H-031c done — non-quadratic DVH-penalty objective + optimizer

`DvhPenalty` + `dvh_objective_gradient_autodiff` + `optimize_beam_weights_dvh` (feature
`autodiff`): one-sided underdose/overdose penalties with the gradient from the coeus
tape (`relu` kinks via reverse-mode AD, weights as `[1]` constant `Var`s, one backward).
Verified: tape grad == hand sub-gradient (1e-12), value cross-check, zero inside the
band, and the optimizer picks the OAR-sparing beamlet (target ≥ floor, OAR ≤ ceiling).
This is the no-closed-form capability coeus was mandated for.

### (prior) H-010b done — GPU HU→μ mapper over the Hephaestus authored-kernel seam

`helios_gpu::GpuAttenuationMapper` computes `μ = max(fma(scale, HU, offset), 0)` in
one WGSL dispatch authored as a Helios consumer kernel over
`hephaestus_core::KernelInterface` + `KernelSource<Wgsl>`. No type-specific
affine-clamp helper was required upstream: the Hephaestus seam is the support
surface. Evidence tier: differential/empirical validation. Current focused checks:
`rustup run nightly cargo nextest run -p helios-gpu attenuation` passes 5/5
(closed-form clamp, solver oracle via `helios_solver::attenuation_map`, typed error
paths) and `rustup run nightly cargo nextest run -p hephaestus-core -p
hephaestus-wgpu stream` passes 8/8. No separate throughput report is added for this
single elementwise upload/download lane; H-043/H-043b already record that isolated
elementwise GPU calls are transfer-bound and that throughput evidence belongs to the
resident on-device pipeline.

### (prior) H-031b RESOLVED — coeus autodiff consumed (last mandated component)

The peer's moirai-core refactor landed (2451715) → the parked module re-landed and
verified: `objective_gradient_autodiff` (feature `autodiff`) — coeus tape gradient ==
exact hand gradient `Aᵀ(Ax−d)` within 1e-12, zero at the least-squares optimum, typed
shape errors. **All mandated Atlas components are now consumed** (ritk, gaia,
hephaestus, moirai, coeus, consus, leto, hermes, eunomia; mnemosyne/themis + apollo
transitively). 217 `--all-features` tests pass, clippy/fmt clean. Detect-and-reconcile
note: peers refactored hephaestus ops into a dialect seam (`UnaryExpr<Wgsl>`) migrating
our `ExpNegOp`/volume kernel compatibly — helios builds unchanged.

### (prior) H-031b advanced — apollo feature-unification fix; blocked on moirai WIP

Root-caused the coeus consumption failure across three layers: (1) leto-ops E0034 ×332
under `leto/ndarray-compat` → trigger was apollo's **vestigial** workspace-level feature
request (no apollo lib/test code needs it) → **fixed upstream** (apollo f1ddf7a, whole
apollo workspace verified `--all-targets` without it); (2) with that resolved, the next
layer is **peer WIP in moirai-core** (staged `dtype/` deletion + `mod security` w/o the
file — actively churning) — their claimed scope, sequenced behind, NOT touched. The
complete autodiff module (tape gradient + differential test vs the exact hand gradient)
is parked (session scratchpad) for immediate re-landing; `DoseInfluence::rows()` +
the coeus `[patch]` block landed now. 209 `--all-features` tests pass.

### (prior) H-043b RESOLVED — resident GPU projector, 171×/371× vs CPU

Upstreamed `ray_line_integrals` to hephaestus (volume ray-integral kernel, 792ccc3 +
9354260, 4 live-GPU oracles; peer WIP untouched via disjoint files) and consumed it as
`helios_gpu::GpuProjector` (μ resident on-device, batched sinogram projection, mm→cm at
the boundary). **171× @ 90×128 / 371× @ 360×256 sinogram vs single-thread CPU** on a
128³ volume; per-ray differential vs `forward_project_ray` within 1e-3 (derived f32
bound). Closes G-18; GPU-scaling gate demonstrated on the pipeline workload. 200 default
tests pass; clippy/fmt clean. Bench + report committed.

### (prior) H-043b step 1 — fused ExpNegOp upstreamed + consumed

Upstreamed `ExpNegOp` (`exp(−x)`) to hephaestus-wgpu (commit 669a9b3; live-GPU contract
test; peer WIP in reduction.rs/device.rs untouched — disjoint-scope concurrent work, not
deferred). `beam_transmission_into` = one dispatch, no intermediate buffer: GPU +30% at
4M (373→485 Melem/s) but still PCIe-bound at 0.66–0.73× CPU (report addendum). The
remaining GPU-beats-CPU path is the resident on-device μ→projection→transmission pipeline.

### (prior) H-048 done — perf/consolidation pass (8.3× scatter kernel; MM_PER_CM SSOT)

`Volume::as_slice` zero-copy accessor (documented layout contract); `convolve_axis`
strided-slice rewrite — **8.3×/7.4× at 32³/64³, bitwise-identical** (baseline report in
validation_reports/); `save_volume_hdf5` via the slice view; `MM_PER_CM` 5 duplicates →
one helios-quantities SSOT constant. 207 `--all-features` tests pass, clippy/fmt clean.

### (prior) H-046 done — consus HDF5 volumetric storage (mandated consus consumed)

`helios-domain::{save_volume_hdf5, load_volume_hdf5}` (feature `storage`) archive a
`Volume` (data + grid geometry) to standard HDF5 via consus-core/hdf5/io ([patch]ed to
the local checkout; skew-free). Verified: bitwise f64 round-trip, HDF5 superblock
signature, f32 exactness, typed error paths. Adds `HeliosError::Storage`. 198 default /
**207 `--all-features`** tests pass. Consumed mandated components now: ritk, gaia,
hephaestus, moirai, consus, leto, hermes, eunomia. Remaining: coeus (H-031b),
mnemosyne/themis (indirect via leto), apollo.

### (prior) H-021b done — moirai-parallel helical-projection dispatch

`simulate_helical_sinogram` dispatches per-projection work via moirai `Adaptive`
(deterministic, order-preserving; verified at 256 projections).

### (prior) H-047 done — geometric ROI masks (per-structure DVH)

`spherical_mask`/`box_mask` predicates for `Dvh::from_volume_masked`.

### (prior) H-045 done — portal (EPID) exit dosimetry

`frame_portal_fluence` — per-leaf transmitted fluence; shared `beamlet_ray`/`gantry_basis`.

`helios-simulation::frame_portal_fluence` computes per-leaf transmitted fluence
`Ψ_leaf·exp(−τ_leaf)` for a delivery frame (delivery-verification image), sharing the
`beamlet_ray`/`gantry_basis` geometry with dose accumulation (consolidated into a
`Beamlet` struct). Verified: full transmission at μ=0, Beer–Lambert attenuation, closed
leaf 0, darkening with μ, f32. 193 default / 198 `--all-features` tests pass. The
delivery-side imaging surface (MVCT acquisition, portal dosimetry) is now complete.

### (prior) H-044b done — NCC registration (robust IGRT on low-texture images)

`register_translation_ncc` — NCC over overlap, rejecting zero-variance overlaps; recovers
a known shift on the flat-background spike phantom where SSD is ambiguous.

### (prior) H-032e + G-17 — homogeneity index; coverage link unblocked (lld)

`Dvh::homogeneity_index` (ICRU-83); `RUSTFLAGS=-Clink-arg=-fuse-ld=lld` links the
instrumented build (183 ran), region attribution pending (H-060).

### (prior) H-032c done — local-normalization gamma + low-dose cutoff

`gamma_index_3d_local` — global + local 3%/2 mm gamma; local γ=1.0 vs global γ=0.2 in
low-dose, cutoff exclusion.

### (prior) H-020g done — inverse-square fluence falloff on the divergent fan

`deposit_ray_terma_diverging` scales per-segment terma by `(SAD/r)²`; verified SAD→∞
limit + entry/exit steepening. Remaining dose fidelity: anisotropic CC kernel (H-020h).

### (prior) H-032b done — structure-masked (per-PTV/OAR) DVH

`Dvh::from_volume_masked` — the per-structure DVH clinical DVH-agreement metrics use.

`helios-analysis::Dvh::from_volume_masked` builds a per-structure DVH from a voxel-mask
predicate — how clinical DVH-agreement metrics are evaluated (target vs OAR). `from_volume`
consolidated as the unmasked case. Verified: disjoint target/OAR masks give distinct means,
single-voxel point DVH. 180 default / 185 `--all-features` tests pass. Remaining analysis:
RT-struct ROI rasterization (ritk) + local-normalization gamma (H-032c).

### (prior) H-041b done — runnable end-to-end example with inspected PNG renders

`examples/tomotherapy_workflow.rs` — full pipeline demo, renders inspected; recon μ +0.1%,
self-gamma 100%.

`helios-simulation/examples/tomotherapy_workflow.rs` runs the full pipeline and renders
`ct/mu/recon/dose.png` (Output & visual verification — **inspected**: phantom, FBP
recovery, central rotational dose falloff). Reports recon μ +0.1% of target, self-gamma
100%. `cargo build --examples` covers it in CI; output dir gitignored. 178 default / 183
`--all-features` tests pass. This completes the Sprint-5 `examples/` required artifact.

### (prior) H-041 done — end-to-end workflow validation (integration test)

Shared μ drives imaging + therapy branches with self-consistency oracles across all
layers.

`helios-simulation/tests/end_to_end.rs`: one shared μ (CT→`attenuation_map`) drives both
the imaging branch (Radon→FBP→water-ROI μ within 20%; registration recovers a known
shift) and the therapy branch (helical MLC delivery→divergent-fan dose→scatter→DVH mean>0,
3%/2 mm self-gamma 100%). Proves domain/physics/solver/imaging/analysis/simulation compose
across seams (test-only dev-deps, no production cycle). 178 default / 183 `--all-features`
tests pass. This is the integrated imaging-delivery clinical-realism workflow on
synthetic/self-consistent data; runnable example + Python on real DICOM = H-041b.

### (prior) H-044 done — IGRT rigid translation registration

`register_translation` — whole-voxel couch-shift estimate; recovers a known shift exactly.

### (prior) H-030c done — SIRT iterative reconstruction

`sirt_reconstruction` (normalized SIRT, non-negativity-projected) — a second MVCT
reconstruction method robust where FBP streaks; shared `back_project_rows` with FBP.

### (prior) H-020f done — divergent point-source fan (TomoTherapy beam geometry)

`BeamGeometry::PointSource` — beamlets diverge from a focal spot (verified parallel
limit + multi-row divergence).

`helios-simulation::BeamGeometry` seam: `accumulate_delivered_dose` now supports a
divergent point-source fan (`PointSource { source_axis_mm }`) alongside the parallel
approximation — beamlets diverge from a focal spot with depth (true TomoTherapy fan).
Verified: reduces to parallel as SAD→∞ (dose within 1e-4); off-axis beamlet sweeps ≥3
detector rows under divergence. Existing parallel oracles intact. 169 default / 174
`--all-features` tests pass. Remaining dose fidelity: anisotropic beam-aligned CC
kernel + inverse-square falloff (H-020g).

### (prior) H-004c done — multi-slice DICOM series → 3-D HU Volume

`load_ct_series` stacks a real CT/MVCT series into a 3-D HU `Volume` (sorted by z,
uniform Δz). Real-input path complete (slice + series).

`helios-domain::load_ct_series` (feature `dicom`) stacks a real DICOM CT/MVCT series
into a 3-D HU `Volume`: identical-in-plane-geometry validation, sort by
`ImagePositionPatient` z, derived uniform Δz (rejecting missing/duplicate slices),
`k`-stacking. Shares `read_slice`/`scatter_slice` with the single-slice loader. Verified
by a shuffled 3-slice synthetic round-trip + error paths. **A real CT series can now
drive the full pipeline** (μ-map → projection → recon → dose → metrics). 172 Rust tests
pass with `--all-features` (169 + 3 series). Remaining real-inputs: HU newtypes +
oriented pose (H-004d), RT-struct/registration (ritk-registration, needs burn).

### (prior) H-004b done — DICOM single-slice path (mandatory ritk consumed)

`load_ct_slice` via the `ritk-dicom` provider boundary. First consumption of the
mandatory ritk Atlas component.

### (prior) H-033b done — MVCT quantum-noise model (imaging noise/CNR sub-gate)

`add_quantum_noise` (Tyche counter-addressed normal sampling over photon statistics)
— the H-033 metrics now run on genuinely noisy reconstructions (MVCT
accuracy+noise+contrast quantified on synthetic).

### (prior) H-043 done — GPU-vs-CPU scaling study (performance instrument)

`helios-gpu/benches/transmission_throughput.rs` + `validation_reports/2026-07-01-gpu-
transmission-throughput.md` deliver the performance-gate measurement instrument with
real numbers (RTX 5080 vs Core Ultra 9 285K). **Honest finding (G-18):** the isolated
`exp(−τ)` kernel is transfer-bound — GPU reaches only ~0.5–0.72× a single-threaded CPU
loop because each call round-trips the buffer over PCIe for ~1 flop/element. GPU
throughput needs the on-device fused pipeline (H-043b); "competitive with VoLO" is not
claimed (no external reference). Benchmark is instrument-only; 160 lib tests unchanged.

### (prior) H-033 done — MVCT image-quality metrics (imaging gate, synthetic)

`helios-analysis::image_quality` adds the MVCT quality instruments — reconstruction
accuracy (`volume_rmse`/`volume_relative_l2_error`), noise (`roi_statistics`),
contrast (`michelson_contrast`), CNR (`contrast_to_noise_ratio`) — and an end-to-end
`helios-imaging` test that quantifies FBP disk-recon accuracy (interior mean within
15% of μ₀), background suppression, contrast (>0.85), CNR (>1). 160 Rust tests pass
(was 151: +8 metric oracles, +1 end-to-end). The MVCT accuracy/contrast gate is met on
synthetic phantoms; genuine quantum-noise validation (H-033b) and real-data (H-004b)
remain. **Coverage gate blocked (G-17):** `cargo llvm-cov` fails to link under the
MSYS2 GNU toolchain (profiler-runtime linker error) — coverage % unmeasurable here.

### (prior) H-020e done — collapsed-cone stage 2 (lateral scatter)

`scatter_superposition` (+ `symmetric_deposition_kernel`): separable 3-D kernel
superposition → lateral penumbra + build-up, completing the two-stage dose model.
Fidelity gaps (G-16): anisotropic CC kernel + divergent fan (H-020f).

### (prior) H-020d done — delivery→dose loop closed

`deposit_ray_terma` + `accumulate_delivered_dose`: per-frame per-leaf beamlets →
delivered-dose `Volume`, exact `w·(1−e^{−τ})` conservation oracle.

### (prior) H-040 done — 11/11 crate roster complete

`helios-python` (H-040): thin PyO3 wrappers over physics/planning, abi3-py39 wheel,
13 pytest equivalence tests green.

### (prior in-flight) H-004b `helios-domain` ritk DICOM load path — `todo`

**H-021 done:** `helios-simulation::simulate_helical_sinogram` integrates
`HelicalDelivery` + forward projector into a helical MVCT acquisition (8/11 crates,
103 tests). Next: real inputs (ritk DICOM, H-004b) and reconstruction
(`helios-imaging`, H-042) to close the imaging/therapy validation loop; moirai
parallel projection dispatch (H-021b); planning (`helios-planning`, coeus).

### (done) H-021 helical delivery simulation

**G-14 RESOLVED (H-003c):** the concurrent leto geometry rewrite settled; leto+gaia
build against the new `leto::geometry` API. Helios adapted — `helios-math` re-exports
the new leto types + gaia `Aabb`/`Ray`; `VoxelGrid` simplified to axis-aligned
(origin+spacing); projector pose-check removed. **Full workspace builds; 97 tests
pass**; dose kernel superposition (H-013b) verified. The H-055 geometry-feature split
remains (physics still builds standalone).

Next: H-021 (moirai-orchestrated helical delivery simulation combining
`HelicalDelivery` kinematics + per-projection forward projection / dose over time),
then end-to-end dose→gamma/DVH validation.

*Also queued:* H-020b (binary-MLC sinogram), H-003d (oriented grids when leto
`Isometry3` gains transforms), H-011d (exact Siddon), H-004b (ritk DICOM).

## Gate status (last run, H-020k — collimator field aperture)

| Gate | Result |
|------|--------|
| `cargo build` (whole workspace) | pass (all 11 crates) |
| `cargo nextest run` (focused H-010b) | `rustup run nightly cargo nextest run -p helios-gpu attenuation` pass: 5/5 (incl. live-GPU HU→μ solver differential) |
| `cargo nextest run --all-features` | **231 passed / 0 failed** (+7: oriented scatter + anisotropic delivery) |
| `cargo clippy -D warnings` / `cargo fmt --check` | clean (helios + hephaestus additions) |
| criterion `forward_projection_sinogram` | GPU **171×/371×** vs single-thread CPU (report committed) |
| criterion `scatter_superposition` | 8.3× @32³ / 7.4× @64³ vs recorded baseline |
| `cargo llvm-cov` (coverage %) | link unblocked via lld (183 ran instrumented); attribution empty on GNU target (G-17/H-060) |
| `pytest` (helios-python, maturin develop) | 13 passed / 0 failed |
| `cargo clippy -D warnings` | 0 code warnings |
| `cargo test --doc` | pass |
| `cargo fmt --check` | pass |
| `cargo llvm-cov` (coverage %) | **blocked** — GNU-toolchain profiler-runtime link failure (G-17) |
| GPU-vs-CPU perf (H-043) | instrument delivered; transmission kernel transfer-bound, GPU ~0.5–0.72× CPU (G-18) |

**11/11 crates — full roster delivered.** `helios-python` is a thin abi3-py39 PyO3
surface (`import helios`) over the physics/planning cores, GIL released around the
solve, verified by value-semantic pytest equivalence. The deterministic pipeline
(CT→μ→forward-projection/Radon→FBP recon; helical+MLC delivery; dose; DVH/gamma;
inverse planning) is coherent on synthetic phantoms.

Next (clinical-validation gates need real data + heavier Atlas backends): H-004b ritk
DICOM CT/MVCT load path (real inputs), H-020d delivered-dose accumulation
(delivery→dose loop), H-031b coeus-autodiff planning, H-021b moirai GPU orchestration,
H-040b numpy zero-copy Volume/attenuation/recon exposure.

Clinical-realism gate: helical synchronization ✓, binary-MLC leakage/tongue-and-
groove ✓, integrated imaging-delivery workflow (H-020c) ✓. Remaining: IGRT
registration workflows (H-041, needs ritk), delivered-dose accumulation (H-020d).
Crates 9/11; remaining helios-planning (coeus), helios-python (PyO3).

9/11 crates. Imaging round-trip works: CT→μ→Radon→FBP recovers μ. Remaining crates:
helios-planning (coeus inverse planning), helios-python (PyO3). Next: H-031 planning
or H-004b ritk DICOM (real inputs → clinical validation) or H-020b binary-MLC.

### Completed

- [x] **H-013a** `helios-solver::primary_fluence_parallel_x`: dose primary-transport
  stage (Ψ=Ψ₀·exp(−∫μ dl), +x parallel beam, O(N) cumulative). 4 oracles
  (homogeneous exponential, unattenuated entry, heterogeneous accumulation, f32).
  Also fixed projector optical-depth units (mm→cm; G-13).
- [x] **H-010** `helios-gpu`: real GPU kernel — `beam_transmission_into` computes
  `exp(-τ)` on the GPU (hephaestus-wgpu `NegOp`+`ExpOp`), differentially validated
  vs CPU `f32::exp` on a live adapter; `default_device`. Replicated hephaestus's
  mnemosyne/moirai/hermes `[patch]` set (resolves the G-12 cluster skew). Closes G-12.
- [x] **H-011c** `helios-solver::forward_project_ray`: MVCT forward projector —
  clip gaia `Ray` to grid `Aabb`, midpoint ray-march trilinear μ `Volume` → ∫μ dl.
  5 oracles (uniform slab τ=μ·L, affine midpoint-exact, step-invariance, miss, f32).
- [x] **H-050 / H-003b** Wired Helios to the local synchronized Atlas checkout
  (`[patch]` leto/eunomia/gaia → local paths); `helios-math` re-exports
  `gaia::{Aabb, Ray}`; bridge test green. Consumes gaia's migrated geometry;
  unblocks the projector.

### Deferred (current open scope)

- **H-011d** exact Siddon voxel-DDA and oriented-grid projection.

### H-020b — binary-MLC leaf-open-time sinogram — resolved

`LeafOpenTimeSinogram` and `MlcModel` are delivered in
`crates/helios-domain/src/mlc.rs`. Their value semantics and consumer behavior are
covered by the domain and end-to-end tests; the authoritative completion state is
recorded in `backlog.md` and G-23 in `gap_audit.md`.

*Resolved:* H-010 GPU transmission, H-011c CPU forward projection, H-012 GPU
forward projection (`helios_gpu::GpuProjector`, delivered under H-043b), H-020b
binary MLC, and H-020h anisotropic scatter. *Queued:* H-011d.

### Completed

- [x] **H-020** `helios-domain::HelicalDelivery`: helical delivery kinematics
  (gantry rotation + couch translation + pitch/time synchronization). 7 tests
  (one-rotation angle 2π + couch travel, projection↔time agreement, half-rotation π,
  monotonic couch, f32). Clinical-realism "helical synchronization" capability.
- [x] **H-032** `helios-analysis`: cumulative `Dvh` (Dx/Vx/mean) + `gamma_index_3d`
  (Low, global norm) + `gamma_pass_rate`. 8 tests (identical→γ=0, γ scales with
  dose ratio, 2×criterion→fail, uniform-DVH step, ramp quantiles, f32). Builds the
  3%/2 mm + DVH quality-gate machinery (G-3 partial). *(Sprint-4 crate pulled
  forward — it is unblocked and gate-relevant, unlike the GPU/geometry work.)*
- [x] **H-012b** `helios-solver::attenuation_map`: deterministic per-voxel HU→μ
  engine (CT `Volume` → μ `Volume`, Compton-MV approximation). CPU reference / GPU
  differential oracle. 5 tests (uniform water, air/bone, closed-form differential,
  grid preservation, f32).
- [x] **H-011c (reduction)** `helios-physics::projection`: `optical_depth`
  (τ=Σμᵢ·Lᵢ) + `beam_transmission` (exp(−τ)) over `(μ,length)` segments. 5 tests
  (homogeneous=μ·L oracle, additivity, multiplicative composition, empty, f32).
- [x] **H-011** `helios-physics`: attenuation relations + HU→density (9 tests).
- [x] **H-004** `helios-domain`: `VoxelGrid` + `Volume` trilinear (see SPRINT_1).

### Completed (Sprint 1)

- [x] **H-004** `helios-domain`: `VoxelGrid<T>` (dims, per-axis spacing, leto
  `Isometry3` pose; `index_to_world`/`world_to_index`/`voxel_center`) + `Volume<T>`
  backed by leto `Array3` with `sample_trilinear`/`sample_world`. 11 tests: affine-
  field exact-reproduction oracle, C-contiguous layout lock, identity + 90°-rotated
  pose round-trips, out-of-bounds/NaN → None, f32 genericity.
- [x] **H-003** `helios-math`: `Scalar = eunomia::RealField` seam + leto substrate
  re-export (geometry primitives corrected to gaia ownership; local `Ray`/`Aabb`
  removed — see decision log). Worked around leto→mnemosyne→themis skew (G-10) via
  `default-features=false`.

- [x] **H-001** Workspace skeleton (Cargo.toml edition 2021/resolver 2,
  rust-toolchain, `.config/nextest.toml` 30s/60s budget, `.gitignore`) + Foundation
  artifacts (README, ARCHITECTURE with Atlas dependency map, backlog, gap_audit,
  CHANGELOG, SPRINT_1).
- [x] **H-002** `helios-quantities`: `HeliosError` (thiserror, `#[non_exhaustive]`),
  CODATA/ICRU physical constants with derivation tests, validating newtypes
  (`EnergyMeV`, `HounsfieldUnit`, `VoxelSpacingMm`). 13 tests pass; build + clippy
  `-D warnings` + fmt + nextest green.

## Decision log (this sprint)

- **Scalar seam = `eunomia::RealField`; substrate from `leto`** (H-003): eunomia is
  the Atlas datatype SSOT (`RealField`/`FloatElement`/`NumericElement`) and leto
  owns `Vector3`/`Point3`/`Isometry3`. `helios-math` re-exports them rather than
  reinventing (consolidation/subtractive bias).
- **Geometry primitives belong to gaia, not Helios** (correction, user directive):
  the initial `helios-math` `Ray`/`Aabb` were a downstream duplication and were
  **removed**. gaia already owns `Aabb` (default branch) and a validated `Ray` +
  `intersect_aabb` (leto-migration branch). Helios will re-export gaia's types once
  that migration lands on gaia's default branch (H-003b, blocked; G-11). Do not
  re-implement geometry in Helios.
- **leto `default-features = false`** (G-10): leto's default `mnemosyne-memory`
  pulls an mnemosyne rev bound to `themis ^0.8`, conflicting with themis HEAD 0.9.x.
  Consuming leto with only `std` sidesteps the skew; mnemosyne placement is opted
  into at the layer that needs it. Upstream fix filed as G-10.

- **Edition 2021 / resolver 2** chosen over the edition-2024 default heuristic:
  explicit user directive in the goal + "exact kwavers/cfdrs process" (kwavers uses
  resolver 2). Recorded override of the standards default.
- **`helios-quantities` constants are `f64`** at their definition boundary (not generic
  over `Scalar`): the generic numeric seam lives in `helios-math` (H-003); constants
  are literals converted by callers. Avoids a premature `Scalar` dependency in the
  foundation crate.
- **No speculative empty crates:** only `helios-quantities` is a workspace member; the
  remaining 10 crates are added when their layer is built (architecture_scoping
  growth triggers). `workspace.dependencies` declares the full Atlas set now as the
  integration SSOT.
## H-076 done 2026-07-20 — Asclepius response ownership

- [x] Delete Helios's duplicate gEUD, logistic TCP, and Lyman NTCP functions.
- [x] Store the DVH response sample as Aequitas absorbed-dose quantities and
  borrow it directly into Asclepius without a conversion allocation.
- [x] Return Asclepius typed domain failures from all DVH response methods and
  migrate the end-to-end delivered-dose caller.
- [x] Delegate the Coeus gEUD tape to `asclepius-coeus` while retaining the
  Helios planning objective.
- [x] Advance Proteus and Helios to the merged Aequitas response-quantity
  identity and confirm the focused dependency graph has no duplicate Aequitas.
- [x] Keep the DVH benchmark instrument source-compatible with the historical
  scalar sample and the candidate's typed Aequitas storage.
- [x] Verify 84 focused analysis, planning, and simulation tests, including the
  analytical gEUD value, finite-difference planning gradient, typed failures,
  and masked PTV/OAR outcome workflow.
- [x] Complete exact locked all-target/all-feature check, warning-denied Clippy,
  270 workspace nextest tests, doctests, Rustdoc, examples, and supply-chain
  gates. Semver analysis classifies the intentionally removed public functions
  and fallible response signatures as the declared breaking migration.
- [x] Pin public Asclepius merge `ceb8b6d`, patch both workspace packages to
  the Atlas sibling checkout, and use Atlas merge `05b7f5d` for both checkout
  action provenance and provider-graph resolution.
- [x] Pass implementation-head hosted Rust, Python-binding, and benchmark verification
  at `44fb2768d` in run `29784712768`.

## HELIOS-HERMES-LOCKSTEP-001 — Coeus/Hermes consumer lock

- [x] Record the dependency-ordered lock update from current Coeus to Hermes
      `0.7.0` without changing Helios source or the active dirty checkout.
      The lock selects Coeus `32d7f4e8`, Hermes `eb1a2f87`, Hephaestus
      `dc7b72c6`, and the co-evolved first-party graph.
- [x] Run isolated locked metadata/build, focused tests, strict Clippy,
      doctests, Rustdoc, and supply-chain gates. Locked all-feature check,
      format, and warning-denied Clippy pass; Nextest passes 283/283 with
      9 skips; doctests and warning-denied Rustdoc pass; `cargo audit` and
      all-feature `cargo deny check` pass.
- [x] Synchronize `backlog.md` and `gap_audit.md` for publication of the
      lockstep increment. The active dirty Helios checkout remains untouched.

The license policy adds only the two precise transitive licenses required by
the optional DICOM provider: `encoding`'s CC0-1.0 charset tables and
`jpeg-encoder`'s IJG license. Both are already allowed by sibling Atlas
providers; no broad license allowance was added.

## gap-audit-2026-08-20 (owner: atlas-gap-audit)

Read-only scope-vs-delivery audit at detached HEAD `f31f261`. No cargo command
was run (shared `CARGO_TARGET_DIR`, global lock), so nothing below claims a
suite result. Findings recorded in `gap_audit.md` "Finding 2026-08-20"; items
filed as H-110 through H-118.

Completed this session:

- [x] Oriented: `git log --oneline -8`, `git status -sb` (detached HEAD, 1
      pre-existing peer edit in `crates/helios-python/Cargo.toml`, left as
      found).
- [x] Read declared scope: `README.md`, `CHANGELOG.md` Unreleased,
      `docs/adr/README.md` + 16 ADR files, `docs/book/SUMMARY.md`, `backlog.md`,
      `CHECKLIST.md`, `gap_audit.md`.
- [x] Measured: 12 members, 14,304 src LOC, 293 `#[test]` fns, 3 `proptest!`
      sites, 18 examples, 4 benches, 25 chapters, 0 `todo!`/`unimplemented!`/
      TODO/FIXME, 0 production unwraps, 0 allow sites, 7 oversized files, 11
      `#[ignore]`d tests (all `helios-gpu`).
- [x] Cross-checked each README sprint claim and each Accepted-ADR subject
      against the code.
- [x] Corrected four unambiguously false book claims (`memory.md`,
      `validation_phantoms.md`, `validation_regression.md`,
      `validation_clinical.md`).

Ordered execution steps for whoever claims the filed items:

1. **H-110** first. Sweep the remaining chapters for claims that do not resolve
   against the tree; the four corrected here were found by grepping each named
   symbol and path, and that sweep is not exhaustive.
2. **H-111** next, because it is the gate that lets H-110 stay fixed. Convert
   the genuinely-Rust `text` fences into ```rust doctests and prove the gate
   fails on a seeded break before trusting it.
3. **H-117** in parallel — PM-only, no file overlap with 1 and 2 except
   `CHANGELOG.md`. Re-verify each `blocked` row against the tree rather than
   waiting on its recorded trigger; H-003b's blocker has already expired.
4. **H-116** after H-111, since both touch the figure/book tooling. Delete the
   12 orphan `ch23`-`ch34` SVGs, renumber `ch35`-`ch37` to chapters 23-25, then
   extend `check_figures` to scan chapter bodies so the next orphan fails CI.
5. **H-114** — smallest real capability increment: a beamlet-decomposition
   producer for `DoseInfluence`, with `A * x` differential-checked against the
   directly accumulated dose. Rewire `dvh_optimization` to it.
6. **H-113** — adjudicate the seven unconsumed provider declarations one at a
   time. Start with `apollo-fft` for FBP (bounded, measurable, differential
   against the existing direct convolution), then `ritk-registration`.
7. **H-115** — `RTSTRUCT` contour import first; it unblocks contour-based DVH,
   which is the prerequisite for any meaningful plan-evaluation benchmark.
8. **H-112** last of the capability items and largest. Do not open it before
   H-114 and H-115: a reference-benchmark comparison without contour ROIs or an
   engine-produced influence matrix cannot be set up honestly. Publish
   tabulated depth-dose/profile data as the first oracle; a live Monte-Carlo
   engine is not runnable in this environment and must not be simulated.
9. **H-118** any time — independent of all of the above.

Standing constraint for every item above: Helios is research and simulation
software. No item here produces clinical validation, and no report generated
from them may be phrased as if it does.
