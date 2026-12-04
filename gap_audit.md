# Helios Gap Audit

## Radiation segment units

The two deposition paths separately reconstructed voxel attenuation and distance. Both now convert file units at input and pass quantities to the same optical-depth law. The uniform-slab test counts seven non-accumulation roundings per segment after removal of the intermediate centimetre conversion.

## Incremental release baseline

Reviewed [helios-domain 0.2.1](crates/helios-domain/Cargo.toml) at [e28a0fe335c4](https://github.com/ryancinsight/helios/tree/e28a0fe335c43c24bdd0267b05b96ce57c8dd439). The exact version appears in the [registry](https://crates.io/crates/helios-domain/0.2.1).

The next [patch] checkpoint uses [storage contract](crates/helios-domain/tests/storage_contract.rs). [Target version and acceptance criteria](CHECKLIST.md#stable-release-checklist).

## Aequitas 0.5 and Leto 0.52

Helios 0.2.0 shares one published Aequitas 0.5, Eunomia 0.12.1, Leto
0.52, and Coeus 0.14 provider set. RITK DICOM 0.6 and Registration 0.57
resolve from crates.io. The all-feature workspace builds, and the 115
focused domain, imaging, and planning tests pass. The release checklist
tracks publication and the fresh-consumer tests.

## Aequitas 0.4 and native CT release

The registry manifests use RITK DICOM 0.5 and the reviewed Aequitas 0.4
provider packages. The lock guard checks that every source-less package
belongs to the workspace. Starting without a lockfile, the merged
workspace resolves 403 distinct package versions and the published Rust
library consumer resolves 330. Both graphs have zero Chrono packages. H-129 removes the Chrono and
retired DICOM charset advisory holds after inspecting the locked
all-feature and all-target normal, build, and development graph.

All 12 crates.io archives and tags match merge commit
`2b5325d8796ed50c5e14ed81ce4955e683aa6766`. The merged local run passes
133 focused tests. The registry CT round trip preserves the 2 × 2 × 1
grid pose and calibrated values −10, 10, 190, and 2036 HU. The
Python package also builds and imports on macOS through Cargo.
See [merged CI](https://github.com/ryancinsight/helios/actions/runs/44787999949).

Physics, numerics, accuracy, architecture, and integration gaps. Closed by
evidence, not silence. Each gap: ID, description, class, current evidence tier,
target closure.

## Finding 2026-10-26: primary-fluence deposition labels areal energy as dose [phys]

Risk: `helios-solver::deposit_ray_terma` conserves `w·(1 − e^{−τ})`, and `w` is
a `DeliveryFrame` per-leaf `EnergyPerArea` [J/m²]. That product is the **areal
energy** removed from the beam, not `AbsorbedDose` [J/kg]; the two differ by the
segment's mass thickness `ρ Δl` or, equivalently, by the mass energy-absorption
coefficient `μ_en/ρ` [m²/kg]. The kernel returned `AbsorbedDose` and
`accumulate_delivered_dose` feeds the scalar field to DVH/gamma as Gy, so the
absolute dose was a convention with no stated physical calibration.

Evidence: the two deposition functions and their shared ray-march now return
`EnergyPerArea<T>`; the kernel and `dose_accumulation` docs state the missing
factor and that the scalar field inherits the areal unit. Numerical output is
unchanged, so this is an honest label on an open calibration, not a behavior
change. The conservation oracle `w·(1 − e^{−τ})` is unchanged and still exact.

Check that would close it: a homogeneous-slab differential against
`(μ_en/ρ)·Ψ` using tabulated `μ_en/ρ` at a fixed energy (1 MeV water is the
existing NIST anchor), plus the delivery → dose → DVH chain at a known absolute
dose. Owner: helios-solver / helios-simulation. Re-open: a consumer applies the
mass-thickness or `μ_en/ρ` factor.

## Finding 2026-08-20: helios scope-vs-delivery audit

Static, read-only audit at detached HEAD `f31f261` (the working tree carried one
pre-existing peer edit: `crates/helios-python/Cargo.toml`). No cargo command was
run; every number below is a file or grep measurement, so no test-suite result
is claimed here.

### Measured baseline

| Quantity | Value | How measured |
|---|---|---|
| Workspace members | 12 (11 `helios-*` + `xtask`) | `Cargo.toml` `[workspace].members` |
| Source LOC | 14,304 (`crates/*/src` + `xtask/src`) | recursive `wc -l` over `*.rs` |
| `#[test]` functions | 293 in crates, 0 in xtask, plus 10 pytest cases | grep |
| `proptest!` sites | 3 | grep |
| Runnable examples | 18 across 8 crates | `crates/*/examples` |
| Bench binaries | 4 (`dvh_queries`, `projection_throughput`, `transmission_throughput`, `scatter_superposition`) | `crates/*/benches` |
| Book | 25 numbered chapters + 18 example pages + 3 appendices | `docs/book/SUMMARY.md` |
| ADRs | 16 files, all `Accepted`; numbering hole at 0011 | `docs/adr/` |
| `todo!(` / `unimplemented!(` / TODO / FIXME / HACK | 0 / 0 / 0 | grep over `crates`, `xtask` |
| Production `.unwrap()` outside `#[cfg(test)]` | 0 (30 `expect(` carrying stated invariants) | per-file awk scan |
| `#[allow(` sites | 0 | grep |
| Files over the 500-line target | 7 | `wc -l` scan |
| `#[ignore]`d tests | 11, all in `helios-gpu` (which holds 10 `#[test]` fns) | grep |

The Atlas conformance baseline for helios is corroborated: 7 oversized files,
0 production unwraps, 0 allow sites, 1 existence-only assertion
(`crates/helios-imaging/src/radon.rs:254`, `assert!(ok.is_ok())`), 1 crate
missing `deny(missing_docs)` (`crates/helios-python/src/lib.rs`), 2 re-export
shims (`crates/helios-gpu/src/lib.rs:28-29`, re-exporting
`hephaestus_core::{HephaestusError, Result}` and `hephaestus_wgpu::WgpuDevice`),
and 1 implementation-bearing manifest (`crates/helios-math/src/lib.rs`, 103
lines carrying the `ShippedScalar` trait and its impls).

### Dose-engine state

The only dose engine is a separable convolution/superposition model: terma from
ray deposition (`crates/helios-solver/src/deposition.rs`, parallel and divergent
point-source variants) convolved with per-axis kernels
(`crates/helios-solver/src/scatter.rs`: `symmetric_deposition_kernel`,
`forward_peaked_kernel`, `poly_forward_peaked_kernel`, `scatter_superposition`,
`anisotropic_scatter_superposition`) plus a beam-following orientation pass
(`crates/helios-solver/src/oriented_scatter.rs`,
`crates/helios-simulation/src/dose_accumulation.rs::CollapsedCone`).

There is no pencil-beam engine and no Monte-Carlo engine in the tree; a
case-insensitive grep for `monte carlo` and `pencil beam` returns prose only.
The module header at `crates/helios-solver/src/scatter.rs:12-13` states that a
true collapsed-cone (cone-angle transport) kernel is a later increment, which
remains accurate.

### Verification tier

Strong at the analytical tier and honestly labelled:

- `crates/helios-solver/src/deposition.rs:520-532` derives a 256-ulp bound from
  subtractive-cancellation and `exp` rounding analysis and asserts the textbook
  `PDD(d) = exp(-mu*(d-d0)) * ((SSD+d0)/(SSD+d))^2` law at `f32` and `f64`.
- `crates/helios-simulation/tests/end_to_end.rs:430` runs gamma against an
  independently constructed scaled comparison field with a failing negative
  control.
- `crates/helios-imaging/src/radon.rs:181-199` asserts the analytical cylinder
  chord `2*mu0*sqrt(r^2 - s^2)`.
- GPU paths are differentially checked against the CPU reference kernels.

Not present, and correctly not claimed by the repository (`gap_audit.md` G-16;
`crates/helios-simulation/tests/end_to_end.rs:14-16`): any comparison against a
measured beam, a reference Monte-Carlo engine (TOPAS/GATE/EGSnrc), TG-119, or a
licensed clinical dataset. Helios is research and simulation software: it
carries no clinical validation and makes no regulatory claim. The
delivered-dose evidence tier is analytical-oracle plus differential only.

Two mechanical weaknesses in the verification surface:

1. `mdbook test docs/book` (`.github/workflows/ci.yml:65-66`) and the Pages
   caller's `mdbook-test: true` (`.github/workflows/book-pages.yml:42`) are
   vacuous. The book contains zero rust code fences (73 bare, 69 `text`, 4
   `bash`), so the gate cannot fail. It is precisely the gate that would have
   caught the false code samples corrected in this pass.
2. Every `helios-gpu` test is `#[ignore]`d, so hosted CI exercises no GPU
   kernel; GPU evidence lives only in the local reports under
   `validation_reports/`.

### Substrate consumption

Consumed by at least one member crate: `aequitas`, `eunomia`, `leto`, `gaia`,
`hyperion`, `proteus`, `asclepius` (+ `asclepius-coeus`),
`coeus-{core,tensor,autograd}`, `consus-{core,hdf5,io}`,
`hephaestus-{core,wgpu}`, `moirai` / `moirai-parallel`, `themis`, `tyche-core`,
`horae`, `ritk-dicom`, `apollo` (`apollo-fft`).

Declared in the workspace SSOT but consumed by no member: `ritk-core`,
`ritk-io`, `hermes-simd`, `mnemosyne-core`, `consus-compression`. Both
Helios-local substitutions that stood in for a provider that owns the capability
are now resolved (H-113):

- `crates/helios-imaging/src/registration.rs` hand-rolled exhaustive whole-voxel
  SSD and NCC registration while `ritk-registration` was never declared at member
  level; it now delegates the search to
  `ritk-registration::classical::translation` and returns the provider's typed
  error.

- `crates/helios-imaging/src/ramp.rs` now
  performs the Ram-Lak ramp convolution through `apollo-fft` — a zero-padded
  linear convolution whose pad length (`N ≥ 3·n_off − 2`) leaves no sample touched
  by circular wrap-around, so the transform path reproduces the spatial form it
  replaced. The spatial convolution is retained as the reference the transform
  path is differentially tested against.

`mnemosyne-core` is the sharpest case: `docs/book/memory.md` documented an arena
integration that exists nowhere in the source (zero `mnemosyne` matches under
`crates/`).

### Clinical-pipeline coverage

Implemented: CT/MVCT DICOM image import (`load_ct_slice`, `load_ct_series`,
feature `dicom`); voxel grid and volume domain; HU calibration and Compton
physics; Radon, FBP, SIRT reconstruction and quantum noise; rigid whole-voxel
IGRT registration; binary-MLC leaf-open-time sinogram, field aperture, helical
delivery kinematics; terma plus separable and anisotropic superposition dose;
DVH, gamma, ROI and image-quality metrics; projected-gradient and
Coeus-autodiff DVH/gEUD beam-weight optimization; GPU attenuation, projection
and transmission.

Declared or implied but absent: DICOM-RT `RTSTRUCT` / `RTPLAN` / `RTDOSE` I/O
(grep returns zero matches; ROIs are analytic box and sphere masks only),
contour-based structure sets, a machine and beam commissioning model (no monitor
units, no absolute dose-rate calibration, no measured spectrum), pencil-beam and
Monte-Carlo engines, leaf sequencing / DAO / VMAT, OS-SEM and MLEM
reconstruction, deformable or mutual-information registration, and delivery QA.

One structural break sits inside the implemented set:
`helios_planning::DoseInfluence` has no producer anywhere in the workspace. The
only constructors are an example
(`crates/helios-planning/examples/dvh_optimization.rs:62`) and the Python
wrapper (`crates/helios-python/src/lib.rs:90`). The optimizer is therefore not
wired to the dose engine, so "planning" is a solver over a caller-supplied
matrix rather than an end-to-end inverse-planning stage.

### Python binding surface

`crates/helios-python/src/lib.rs` is 113 lines and correctly thin: 5
`#[pyfunction]`s, `Python::detach` around the one compute-heavy call, typed
errors mapped to `ValueError`, no domain logic, `#![forbid(unsafe_code)]`.
`pyproject.toml` metadata is complete (readme, `requires-python >=3.9` matching
abi3-py39, license, classifiers, urls) and `.github/workflows/python-release.yml`
uses the Atlas trusted-publishing workflow under `id-token: write`.

Residuals: no `py.typed` and no `.pyi` stubs anywhere in the repository, so the
surface is untyped to mypy and IDEs; no NumPy zero-copy path (H-040b); the
crate lacks `deny(missing_docs)`; and 10 of the 11 crates have no README (only
`crates/helios-python/README.md` exists).

### Documentation and figure drift

- Four chapters asserted facts contradicted by the tree; all four are corrected
  in this pass (H-110 records what was corrected and why the gate missed them).
- 12 committed SVGs under `docs/book/figures/ch23` through `ch34` are
  referenced by no chapter. They belong to a removed "Atlas migration" part
  (`fig01_23_migration_overview.svg` through `fig01_34_migration_validation.svg`).
- Chapters 23, 24 and 25 embed figures numbered 35.1, 36.1 and 37.1 drawn from
  `figures/ch35`, `ch36` and `ch37`: the figure tree still uses a retired
  37-chapter numbering.
- `xtask check-figures` cannot see either problem. It scans only
  `docs/book/SUMMARY.md` and `docs/book/README.md`
  (`xtask/src/check_figures.rs:1-5`), and `FIGURE_SPECS` covers 7 figures while
  59 chapter and appendix SVGs are committed. `xtask/src/prebook.rs:12-15` also
  states the figures are `HandAuthored`, the opposite of the
  regenerated-from-data requirement.

### PM hygiene

- `backlog.md` H-003b is `blocked` on gaia's leto migration, but
  `crates/helios-math/src/lib.rs:76` already re-exports `gaia::{Aabb, Ray}` with
  a bridge test exercising it, and this file already calls G-11 "effectively
  resolved".
- H-103 (mdbook snippet conversion) is `todo`, but the conversion landed (zero
  rust fences) and both workflows enable the gate; the `CHANGELOG.md` Unreleased
  entry still states that "the separate mdBook sample gate remains disabled".
- Duplicate IDs on the board: two different `H-101` rows and two `H-086` rows.
- `docs/adr/` has no 0011. The record exists only on the unmerged commit
  `aa70fab` as `0011-attenuation-physical-quantities.md`.
- Root carries `SPRINT_1.md` and `SPRINT_2.md` (roadmap duplicated in
  `README.md`) plus the generated `parity_artefacts/INDEX.html`.

### Completeness

Approximately 60% of the repository's own declared scope is delivered and
verified. Denominator: the five README sprints, the 25 book chapters, and the 16
Accepted ADRs. Weighting per the audit rubric: capabilities without stubs 0.60
(zero stubs, but no RT-object I/O, no machine model, no Monte-Carlo or
pencil-beam engine, no leaf sequencing, and no optimizer-to-dose-engine wiring);
verification depth 0.55 (excellent analytical tier, but no reference-engine or
published-benchmark dose validation, a vacuous mdbook gate, and GPU untested in
CI); documentation 0.60 (complete book and example map, but four factually wrong
chapters, orphan figures, and 10 crates without READMEs); conformance floor
0.70.

## Inverse-planning dose objective metrics (H-099, 2026-08-05)

The live planning audit found one remaining public Aequitas gap spanning the
autodiff-only `helios-planning` objective layer and the shared
`helios-analysis::Dvh` gEUD entry points: `DvhPenalty` exposed clinical dose
floors and ceilings as `&[f64]`, `EudPenalty` exposed its gEUD reference dose
as `f64`, and the public gEUD volume-effect parameters were untyped
dimensionless scalars. These were physical planning inputs, not dense tensor
storage.

H-099 closes the gap. DVH bands and gEUD references now use Aequitas
`AbsorbedDose<f64>`, and the gEUD parameter uses `Dimensionless<f64>`. Base
values are extracted only at the Coeus or Asclepius formula boundaries. Beamlet
weights, penalty coefficients, response slopes, and dense dose-influence
entries remain scalar because their units are optimization-model coefficients
rather than fixed SI metrics.

The planning law is real-valued under Eunomia. It has no phasor boundary, so no
imaginary dose unit or complex physical wrapper is introduced. The focused
all-feature package check passes; the value-semantic autodiff suite retains its
independent gEUD, finite-difference, hinge, and optimizer coverage. The
committed lock now includes the direct planning-to-Aequitas edge with Git
source identity, and the exact clean-source locked package check passes. Hosted
run `31011688127` passes the Rust, Python, dependency, and phase-replicated
benchmark gates at exact head `c00d270`; the classifier reports 0 regressions
and 0 replication-universe mismatches. See [`ADR 0017`](docs/adr/0017-planning-dose-quantities.md).

## Eunomia complex compatibility refresh (2026-07-28)

The live Helios source contains no `Complex`, `Complex32`, `Complex64`, or
imaginary-valued public physical contract. Its Aequitas migration therefore
needs no complex-unit extension or consumer wrapper. Eunomia's complex support
is relevant to other numerical consumers, but no Helios metric crosses that
boundary.

## Radon imaging geometry (H-097, 2026-08-02)

The live imaging audit found a remaining public Aequitas gap in
`helios-imaging`: `Sinogram` stored projection angles and detector offsets as
raw `T`, while Radon and SIRT accepted raw source distance and ray-march step.
The documentation named radians and millimetres, but the type system did not
enforce those dimensions.

H-097 carries `Angle<T>` and `Length<T>` through `Sinogram`, Radon, FBP, SIRT,
the quantum-noise path, all affected examples, the analysis validation example,
and the end-to-end workflow. Scalar extraction is confined to radians for
trigonometry, millimetres for ray/grid geometry, and centimetres for the FBP
ramp filter. Dense voxel-grid coordinates and line-integral readings remain
scalar kernel storage.

This imaging law is real-valued. It has no phasor or Fourier-valued physical
field, so Eunomia complex values do not require an imaginary length unit or a
consumer wrapper. Complex compatibility remains the existing Eunomia rule:
complex components share one real physical unit when a numerical domain
actually needs a phasor.

The earlier provider rev-pin removal left the committed lockfile without the
current git source identities. H-097 refreshes that derived lock state so the
standalone `--locked` gate is executable again.

Evidence: `cargo check --offline --locked -p helios-imaging --all-targets`,
warning-denied Clippy, `cargo test --doc`, Rustdoc, and the analysis
`validation_regression` example check pass. Nextest run
`26905c71-03f1-447a-be77-df0c84278c3c` passes all 33 `helios-imaging` tests,
including the analytical disk oracle and f32/f64 reconstruction paths.

The downstream `cargo nextest -p helios-analysis -p helios-simulation` gate
does not reach test execution: `mnemosyne-memory` exits from `rustc` with code
1 and no diagnostic. The simulation example check reaches the provider graph
but is rejected by Moirai's existing `missing_docs` errors for public fields in
`moirai-executor/src/metrics/mod.rs` and `moirai-executor/src/task/mod.rs`.
These are external provider integration blockers, not failures of the typed
Radon contract; they remain open in the provider-owned audit path.

## Scatter-kernel physical inputs (H-095, 2026-07-31)

The audit found a public Aequitas gap in `helios-solver`: exponential,
symmetric, forward-peaked, poly-energetic, and oriented scatter APIs accepted
physical ranges and sampling pitches as raw `T`, while
`SpectralComponent` also exposed a raw relative weight. `helios-simulation`
repeated the untyped ranges in `CollapsedCone` constructors and stored the
oriented sampling step as a scalar.

H-095 closes the gap by carrying `Length<T>` through all public range and
sampling-pitch boundaries and `Dimensionless<T>` through spectral weights.
Scalar conversion remains only at the centimetre exponential formula and
millimetre voxel-mesh boundaries; dense taps and dose fields remain scalar
storage. The public unit-suffixed names were removed rather than retained as
forwarding shims. Eunomia compatibility is real-only: these transport kernels
have no phasor, Fourier, or imaginary-valued physical contract, so no complex
quantity extension is required.

Evidence: targeted `cargo check -p helios-solver -p helios-simulation
--all-targets --offline` passes after migrating tests, examples, and the
benchmark. Focused Nextest, warning-denied Clippy, doctest, Rustdoc, and the
full locked-workspace gate remain closure checks. The latter also depends on
the pre-existing dirty shared provider manifest/lockfile and peer workspace
changes, which are outside this item.

## H-003d oriented-grid provider convergence (closed)

- Leto 0.38 now owns checked conversion from world-space rotation columns to a
  `UnitQuaternion`; Helios uses that provider contract to restore the
  local-index-to-world `Isometry3` grid pose. CPU ray clipping and terma
  deposition run in scaled-index space and retain the world-space millimetre
  parameter; the HDF5 boundary records three validated rotation columns. The
  grid core does not duplicate DICOM tags or matrix-to-quaternion logic.
- The current Hephaestus `FieldGeometry` has no rigid pose. `GpuProjector`
  therefore returns a typed dispatch error for a non-identity rotation before
  data upload (correctness evidence: type/contract plus a value-semantic test),
  rather than silently omitting orientation. A pose-bearing GPU field geometry
  remains an upstream Hephaestus capability gap.
- Evidence tier: type-level rigid pose and checked Leto basis construction;
  analytical/differential validation through the 104/104 focused nextest run
  (including oriented Beer–Lambert and HDF5 pose round trips, live GPU checks);
  warning-denied Clippy, doctest/rustdoc, workspace example build, workspace
  format check, and four 196/196-package SemVer checks are clean.
- H-004d is closed: Helios uses
  `ritk_dicom::tags::IMAGE_ORIENTATION_PATIENT` and no longer owns a duplicate
  `(0020,0037)` constant; `CtVolume`/`MvctVolume` modality newtypes are
  delivered with round-trip tests. RITK PR #149 (merged Aug 2026) carried the
  provider SSOT; the exact-head cross-repository gate is satisfied by the
  merged provider tag plus the helios-domain dicom round-trip suite.

## Open gaps

### H-102 — Pages trigger and link-check coverage (implemented in current branch)

- The Pages caller previously rebuilt only for `docs/book/**` and its own
  workflow, so source, example, manifest, and lockfile changes could leave the
  published book stale. The caller now includes `crates/**`, `Cargo.toml`, and
  `Cargo.lock` in both push and pull-request path filters.
- `docs/book/book.toml` declares the optional `mdbook-linkcheck2` renderer. The
  caller now installs the exact `0.12.2` renderer through the Atlas-owned
  reusable workflow, so internal link checking runs with the HTML build.
- Local evidence: workflow YAML and input names are source-verified against the
  pinned Atlas reusable workflow; the change does not claim a hosted Pages
  result until the exact branch head runs.

### H-103 — Helios mdBook sample rot gate (open)

- A direct `mdbook test docs/book` run on the current merged Helios base fails
  across illustrative snippets: shell commands and architecture diagrams are
  fenced as Rust, many snippets intentionally omit setup values, and provider
  imports are not staged as declared extern crates. The command therefore
  provides real failure evidence rather than a green gate.
- The Pages caller must not enable `mdbook-test` until the snippets are either
  converted into complete, value-semantic samples or explicitly rendered as
  explanatory non-code. The existing Cargo examples remain the runnable
  documentation surface and are already covered by the workspace example
  gate. Re-open this item after the documentation conversion lands.

### H-088 — deterministic book-figure SSOT gate (implemented, PR #32 merged)

- `xtask` now owns `FIGURE_SPECS`, deterministic SHA-256 manifest generation,
  and the `check-figures` command. The command validates the seven committed
  SVGs, scans `docs/book/SUMMARY.md` and `docs/book/README.md`, and fails on
  either an unlisted asset or a docs/spec mismatch.
- The workflow runs the gate after Rustdoc. The Python and benchmark lanes
  allow Cargo to refresh the lock after Atlas path-dependency materialization;
  the Rust workspace remains locked. The previous CI failure was the absent
  subcommand, not a figure mismatch.
- Local evidence: `cargo check -p xtask --offline`, formatter check, `mdbook
  build docs/book`, and `cargo run -p xtask --offline --locked -- check-figures`
  pass with `SSOT_IN_SYNC` and 7/7 references. Hosted PR #32 run
  `30070400660` passes build, Rust workspace, Python bindings, and the
  replicated benchmark gate; the PR merges as `02d7a775`.

### H-087 — portal fluence quantity boundary (implemented, PR #32 merged)

- `helios-simulation::frame_portal_fluence` now carries the transmitted portal
  fluence as Aequitas `EnergyPerArea<T>` through Hyperion's dimensionless
  transmission product before converting at the established scalar frame API.
  The direct Aequitas pin is `3ae0b6b`; implementation commit `b2a9ebe`.
- This closes the remaining quantity-conversion seam in the portal workflow;
  the dense fluence frame remains representation storage, not a second metric
  owner. The direct provider pin is now the merged Aequitas revision
  `e0fc5f3`. Existing full-transmission, Beer–Lambert, closed-leaf, f32, and
  invalid-optical-depth regressions remain the behavioral oracle.
- PR #32 merges as `02d7a775` from implementation head `31147f0` and PM
  follow-up `5832ffa`. The hosted build, Rust workspace, Python, and
  replicated benchmark checks pass. A local focused `helios-simulation`
  Nextest attempt could not start because active peer CFDrs/Leto builds held
  the shared Atlas lock; no local package-gate result is claimed.

### G-29 — DICOM charset dependency [patch] — closed

RITK’s native dataset switches character repertoire handling to the
provider’s decoder. The locked Helios graph contains neither `encoding`
nor `chrono`, covering workspace features and target platforms. H-073
and H-129 close together. The registry adoption gate follows
[the release evidence](#aequitas-04-and-native-ct-release). A lockfile-free resolver reaches Asclepius 0.3.0,
which still requires Git Aequitas 0.3.

### Recently closed

- **G-30 — RESOLVED (H-083).** A stale unclaimed mdBook expansion described
  numerous types and methods absent from the current Helios source, while four
  older appendix/numeric pages contained control characters created by escaped
  Markdown delimiters. The expansion was not published. The recovered book now
  names APIs verified against crate re-exports, delegates release history and
  architecture to their root SSOT documents, contains no control characters,
  resolves every relative Markdown link, and builds without warnings under
  mdBook 0.5.4. The legacy scanner independently proves that its emptied
  migration allowlist matches zero current legacy dependency or source surfaces.

- **G-27 — RESOLVED (H-071).** The copied same-run classifier and bare native
  test invocation are deleted. Implementation head `44fb2768d` uses Atlas gate
  `9bfb722`, holds the candidate Criterion harness constant, measures
  phase-reversed ABBA and BAAB replications, runs native tests through the
  committed Nextest budget, and passes Rust, Python, and benchmark jobs in
  hosted run `29784712768`.

- **G-28 — RESOLVED (H-072).** The isolated Python binding crate previously
  resolved PyO3 0.23.5, which is affected by RUSTSEC-2025-0020 and
  RUSTSEC-2026-0177. PyO3 0.29.0 closes both vulnerabilities; the thin boundary
  uses `Python::detach` around the existing Rust planning call and retains no
  domain logic. The built extension is covered by the value-semantic Python
  contract suite. G-29 records the sole exact unmaintained dependency
  quarantine.

- **G-26 — RESOLVED (H-068).** `EnergyMeV` and `VoxelSpacingMm` previously
  stored dimensionless `f64` values despite representing physical quantities.
  Their validated newtypes now store Aequitas `Energy<f64>` and `Length<f64>`,
  preserve MeV and millimetre at the public boundary, and retain their
  zero-overhead scalar layout through compile-time size/alignment assertions.
  Round-trip properties use a bound derived from four machine-epsilon
  roundings. `HounsfieldUnit` remains Helios-owned because it is a calibrated
  non-SI scale. Evidence: warning-denied all-target Clippy, 17/17 configured
  Nextest tests, doctests, and warning-clean rustdoc for `helios-quantities`.

- **G-25 — RESOLVED (H-067).** The stale local lock changed only the
  `apollo-fft` version field, which was not a complete Cargo resolution and
  failed the warning-denied locked gate. Regenerating the Apollo package
  closure selects `apollo-fft` 0.25.0, Eunomia 0.4.0, Leto 0.38.2, and
  Hephaestus 0.17.0, removes Eunomia's obsolete `num-traits` edge, and removes
  Hephaestus WGPU's `num-complex` edge plus the package itself. The root
  manifest already follows the Apollo default branch; no source, manifest,
  compatibility wrapper, or fallback change is required. Locked metadata and
  format pass; warning-denied all-target/all-feature workspace Clippy passes;
  configured Nextest is 272/272; all ten Rust library doctest targets pass
  with zero examples; workspace rustdoc is warning-clean. Evidence tier:
  compiler-checked dependency resolution, warning-denied diagnostics, and
  value-semantic workspace regression execution.

- **G-24 — RESOLVED (H-066).** The workspace declared `num-traits` directly
  even though no Helios manifest or source consumed it. The direct declaration
  is removed. `cargo check --workspace --locked` passes, and
  `cargo tree -i num-traits --locked --edges normal` shows only transitive
  provider paths through Eunomia, Gaia, Half, WGPU, and their dependencies.
  Evidence tier: compiler-checked dependency resolution plus an inverse
  dependency-tree ownership audit.

- **G-23 — RESOLVED (H-005 reconciliation).** The foundation roadmap still
  listed a binary-MLC plus collimator/jaw model as todo after H-020b delivered
  `LeafOpenTimeSinogram`/`MlcModel` and H-020k delivered gaia-backed
  `FieldAperture` plus `collimate_frames`. The board marks duplicate H-022
  done and the README states the delivered ownership without creating a
  duplicate implementation track.
  The same reconciliation check found and restored the exact workspace formatter
  output in `helios-math::lib` and the solver deposition/projector tests.
  Evidence tier: source/API and board reconciliation plus formatter verification.

- **G-19 — RESOLVED (H-062).** Repeated `Dvh::volume_fraction_at_dose` queries
  previously scanned the complete sorted sample for every threshold, which made
  a plan with `q` DVH queries O(q·n). The query now uses a zero-allocation
  `partition_point` lower bound over the existing sorted slice, reducing the
  finite/infinite path to O(q·log n). A `contains_nan` marker preserves the
  previous `>=` filter semantics for unordered samples, and a NaN threshold
  returns zero as before. The fixed 64³/1,024-query Criterion workload measured
  30.090 ms [29.717, 30.472] for the scan reference and 29.229 μs [28.426,
  30.023] for production after the change; the paired median ratio is 1,029×.
  Value-semantic focused nextest passes 34/34. Evidence tier: empirical
  Criterion comparison plus value-semantic/differential boundary tests; see
  `validation_reports/2026-07-15-dvh-query-optimization.md`.

- **G-20 — RESOLVED (H-063).** Helios's direct DICOM dependency declared 0.8
  while the local `ritk-dicom` provider supplied `dicom-object` 0.10. The
  resulting duplicate `dicom_core::Tag` types caused four E0308 errors in
  `helios-domain/src/dicom.rs` during the workspace example check. Helios now
  declares DICOM 0.10, and the lockfile resolves one DICOM 0.10.0 graph across
  Helios and `ritk-dicom`. Locked workspace examples, all-target all-feature
  Clippy, 261/261 workspace nextest tests, doctests, and rustdoc pass. Evidence
  tier: compile-time dependency/type verification plus value-semantic tests.

- **G-21 — RESOLVED (H-064).** Helios previously used `dicom::core` and
  `dicom::object` directly for typed attributes and synthetic test fixtures,
  despite `ritk-dicom` owning the DICOM boundary. Helios now consumes only the
  `ritk-dicom` public tags, attribute-read trait, parser, transfer-syntax, and
  decoder contracts. Production and test scans contain no direct `dicom::`
  imports; the focused provider-backed domain suite remains 41/41.

- **G-22 — RESOLVED (H-065).** Helios's lockfile still selected Moirai 0.2.0
  after the upstream 0.3.0 release retired its unowned NUMA iterator and
  benchmark. The regenerated lockfile selects 0.3.0 for every Moirai package;
  `cargo check --workspace --examples --all-features` compiles the complete
  example graph. Evidence tier: compiler-checked dependency resolution and
  example compilation.
  Evidence tier: dependency/identifier scan plus value-semantic nextest.

- **G-14 — RESOLVED (H-003c).** The concurrent leto geometry rewrite settled: leto
  and gaia now build against the new `leto::geometry` API (Vector3/Point3 with
  `.x/.y/.z` fields; `Isometry3` reduced to `{rotation, translation}`). Helios was
  adapted: `helios-math` re-exports the new leto types (`Point2/Point3/Vector3/
  UnitVector3`) + gaia `Aabb/Ray`; `VoxelGrid` simplified to **axis-aligned**
  (origin + spacing), dropping the now-incomplete `Isometry3` pose (oriented grids
  are a follow-up pending a rigid-transform primitive with `transform`/`inverse`);
  the projector's pose-rotation check was removed. **Full workspace builds; 97 tests
  pass** (all crates incl. live GPU), clippy `-D warnings` clean, fmt clean. The
  previously-blocked dose kernel-superposition engine (H-013b) is now built and
  verified. *Evidence tier: verified — whole-workspace build + 97 tests green.*

### (historical) BLOCKER — concurrent foundation refactor

- **G-14 (integration, BLOCKED — concurrent leto geometry relocation):** Mid-session
  the shared **leto** submodule advanced (peer/concurrent work) and its `geometry`
  module (`Vector3`/`Point3`/`Isometry3`/`UnitQuaternion`/…) is no longer present at
  leto's current HEAD (`git ls-files crates/leto/src/geometry` is empty; earlier this
  session gaia built 927 tests against `leto::geometry`). The types are not yet
  relocated to a discoverable home, so **gaia fails to compile** (86 errors,
  `unresolved import leto::geometry`), and every Helios crate that depends on
  `helios-math` (which re-exports gaia geometry) transitively fails to build —
  including at the last green commit `2ce36787` (the foundation shifted under it).
  *Interpretation:* the Atlas stack is mid-migration to **gaia-native geometry**
  (geometry moving out of leto into gaia), the end-state the earlier feedback
  intended. *Action (discipline):* do NOT fix leto/gaia's in-flight relocation
  (peer's active, cross-stack work; unknown target), do NOT revert the shared
  submodule, do NOT commit broken/unverified Helios code. **Deferred item H-013b
  (dose kernel superposition, `dose_convolution_x` + `exponential_deposition_kernel`)
  is written in `crates/helios-solver/src/dose.rs` with exact analytical oracles
  (delta-kernel identity, normalized-kernel interior conservation, physical build-up)
  but is UNVERIFIED — it cannot build until the geometry foundation settles.**
  *Unblock:* when gaia's native geometry lands, update `helios-math` to re-export all
  geometry from gaia (H-003c), then verify + commit H-013b. *Evidence tier:
  reproduced (leto HEAD has no geometry; gaia 86-error build failure).*
  *Mitigation (H-055):* `helios-math`'s geometry vocabulary is now behind a default
  `geometry` feature and `helios-physics` consumes it with `default-features=false`,
  so `helios-quantities`, `helios-math` (scalar seam) and `helios-physics` **build/test
  independently** of the churning geometry stack (`cargo nextest run -p helios-quantities
  -p helios-physics`). Only geometry-dependent crates (`helios-domain`/`-solver`,
  whole-workspace `cargo build`) remain blocked until the foundation settles.

- **G-15 (imaging accuracy):** *Partially addressed (H-030, H-033).* MVCT
  reconstruction (parallel-beam FBP) validated by a forward→reconstruct round-trip on a
  disk phantom, now *quantified* with `helios-analysis::image_quality` metrics
  (interior-ROI accuracy within 15% of μ₀, background suppression, disk/air contrast
  >0.85, CNR >1), and *quantum noise* (H-033b: `Var(τ')≈e^{τ}/N₀` validated vs
  analytical photon statistics; end-to-end noisy-recon noise scales with flux).
  **Remaining:** statistical reconstruction (OS-SEM/MLEM) and validation vs *published
  TomoTherapy MVCT data*; SIRT iterative reconstruction landed (H-030c, converges to its
  forward model, robust to noise/sparse-angle). The DICOM real-input path now ingests
  both a single slice
  (H-004b) and a full multi-slice **series** → 3-D HU `Volume` (H-004c:
  `load_ct_series` via `ritk-dicom`), so a real CT/MVCT study can drive the pipeline —
  clinical *dataset* validation still needs a licensed reference dataset. *Evidence tier: analytical/round-trip + synthetic-phantom
  metrics + real DICOM parse (synthetic round-trip through the ritk-dicom provider) — published-data
  comparison pending.*

### Physics / numerics

- **G-1 (physics):** *Closed through H-011 and H-011b.* Photon attenuation **relations**
  implemented and analytically verified in `helios-physics`: Beer–Lambert
  transmission, half-value layer, `μ = (μ/ρ)·ρ`, and first-order HU→density CT
  calibration (property/value-semantic tests: `T(HVL)=½`, `T(0)=1`,
  water/air/bone calibration points, f32 genericity). H-011b adds the selected
  NIST dry-air, liquid-water, and cortical-bone mass-attenuation knots over
  10 keV–20 MeV with an explicitly bounded log-linear interpolation contract.
  The five table value, boundary, interpolation, and invalid-domain tests pass
  on the final head. An electron-transport model remains a separate algorithm
  item, not a mass-attenuation table residual. *Evidence tier: analytical
  relations plus primary-source table-value tests.*
- **G-2 (numerics):** ~~No `Scalar` seam.~~ **CLOSED (H-003).** `helios-math`
  establishes `Scalar = eunomia::RealField` (the Atlas numeric SSOT) as the Helios
  compute seam and re-exports the leto linear-algebra substrate. `helios-quantities`
  constants remain `f64` literals by design and are converted by callers. The seam
  is exercised natively (`f32`/`f64`) by the first compute kernels as they land.
- **G-3 (accuracy):** *Partially closed (H-032).* The **validation machinery** now
  exists: `helios-analysis` implements the cumulative DVH (Dx/Vx/mean) and the 3D
  gamma index (Low, global normalization) + pass rate, with analytical oracles
  (identical→γ=0, criterion-scaled γ, uniform-DVH step, ramp quantiles). **Still
  open:** the dose-engine/projector *reference solutions* to validate (need
  H-013) and clinical comparison vs VoLO/TOPAS/GATE/EGSnrc (H-042). *Update:* the
  **MVCT forward projector** (`helios-solver::forward_project_ray`, H-011c) now
  produces line-integral projections (∫μ dl), analytically verified (uniform slab
  τ=μ·L, affine-field midpoint-exact). The dose engine's **primary-transport stage**
  (H-013a, `primary_fluence_parallel_x`) now produces the analytical exponential
  depth curve `Ψ₀·exp(−μx)`; the remaining stage is kernel superposition → dose
  (H-013b). Clinical comparison vs VoLO/TOPAS/GATE/EGSnrc (H-042) still pending real
  inputs.
  *Evidence tier: analytical (metrics + projector + primary transport verified) —
  full dose engine + clinical inputs pending.*
- **G-13 (numerics, units):** ~~Projector optical depth was 10× too large.~~
  **CLOSED (H-013a):** `forward_project_ray` mixed `μ` [cm⁻¹] with mm path length;
  now converts mm→cm for a dimensionless `τ`. Units contract documented (μ volumes
  in cm⁻¹, grid in mm). *Evidence tier: analytical (τ = μ·L_cm verified).*
- **G-4 (numerics):** Reduction-order sensitivity for future GPU vs CPU differential
  tests not yet characterized; epsilon bounds must be derived per reduction depth.
  The delivered projector differential (`GpuProjector`, H-043b) asserts a 1e-3
  relative bound whose derivation is not recorded; no owning item. Re-open on any
  change to the projector kernel or that bound.

### Architecture / integration

- **G-5 (integration):** Atlas crate *APIs* partially exercised. **eunomia**
  (`RealField`/`FloatElement`/`NumericElement`) and **leto** (`Vector3`, `Point3`,
  `Isometry3`, `Translation3`, `UnitQuaternion`/`Unit`, `Array3` C-contiguous +
  `as_slice`) verified against real usage and building in-tree (H-003, H-004).
  `ritk-io` (DICOM/MVCT), `gaia` (MLC geometry), moirai, coeus, consus surfaces
  remain unverified; **hephaestus** `ComputeDevice` seam (GAT `Buffer<T: Pod>`,
  `alloc_zeroed`/`upload`/`download`/`write_buffer` with `themis::PlacementHint`)
  read and scoped for H-010 (not yet built — heavy wgpu compile + GPU-device
  availability are the gating risks). Symbol existence must be confirmed via
  `cargo doc`/source before each first use (anti-hallucination). → H-004b, H-005,
  H-010+.
- **G-10 (integration, upstream co-evolution):** leto's **default** features pull
  `mnemosyne` at a rev pinned to `themis ^0.8`, which conflicts with themis HEAD
  `0.9.17` — a version skew in the Atlas stack's transitive git graph. *Workaround
  applied:* Helios consumes leto with `default-features = false, features=["std"]`,
  deferring mnemosyne placement to the layer that needs it (themis/mnemosyne
  integration, later sprint). *Upstream item:* leto's pinned mnemosyne rev (or
  mnemosyne's themis bound) should be advanced to themis 0.9.x so the default
  feature set resolves. File against the leto/mnemosyne repos when that layer is
  built. *Evidence tier: reproduced (cargo resolution error), worked around.*
- **G-6 (build hygiene):** ~~Helios target-dir sharing.~~ **CLOSED.** Helios
  automatically routes its build through the shared `D:/atlas/target` via the
  inherited `repos/.cargo/config.toml` (`[build] target-dir`); Cargo discovers it by
  walking up from the package dir. Verified: `cargo doc` emitted to
  `D:/atlas/target/doc` and no per-`helios` `target/` exists. No action needed;
  backlog H-006 closed.
- **G-7 (toolchain):** Helios 0.1.0 declares Rust 1.95, matching the merged
  provider graph. `rust-toolchain.toml` remains `stable` rather than an exact
  channel pin; the configured Rust 1.95 package gates are the current evidence.

- **G-11 (integration, geometry ownership):** Geometry primitives (`Aabb`, `Ray`,
  intersection, meshes, CSG) are owned by **gaia**, not Helios. gaia already has
  `Aabb<T: Scalar>` (over `leto::Point3`) and a validated-`UnitVector3` `Ray` with
  `intersect_aabb`. *Update (this session):* gaia's leto/eunomia migration is now
  **finalized and green** — gaia builds across all targets, **927 tests pass**,
  doctests pass, fmt clean; `Ray`/`Aabb` are committed and re-exported from `gaia`'s
  crate root (commits `b058eb0`, `ecd4060`). The source blocker is **resolved**.
  *Action taken earlier:* removed the duplicate `Ray`/`Aabb` from `helios-math`
  (upstream ownership). **Remaining (consumption wiring, H-003b):** the migration
  lives on gaia's `refactor/migrate-to-leto-geometry` branch, not yet merged to
  gaia's default branch — merging is a `refactor!` breaking change that also affects
  kwavers (co-evolution). **Update: consumption wired (H-050).** Helios now `[patch]`-
  redirects `leto`/`eunomia`/`gaia` git sources to the local synchronized checkout
  (one consistent source) and `helios-math` re-exports `gaia::{Aabb, Ray}`; a bridge
  test (gaia `Ray` ∩ gaia `Aabb` through Helios) passes. **G-11 is effectively
  closed** for local development — the projector (H-011c) is unblocked. Remaining
  release step: merge gaia migration to its default branch + update kwavers, then
  drop the patch. *Evidence tier: verified — Helios builds + 60 tests with local
  gaia geometry.*

- **G-12 (integration, GPU backend blocked):** `helios-gpu` on `hephaestus-wgpu` is
  blocked on the Atlas stack's leto/hephaestus dependency convergence — the same
  migration the goal flags ("gaia will need to move to leto/hephaestus"). Evidence:
  hephaestus's workspace consumes `leto`/`mnemosyne`/`themis` via **local path deps**
  with the `mnemosyne-memory` feature and a pinned `themis` rev, i.e. the same
  leto→mnemosyne→themis cluster that failed resolution in G-10, now compounded by a
  heavy `wgpu` build. Consuming `hephaestus-wgpu` as a git dep would not resolve
  cleanly against the current stack. *Decision:* do not force the GPU backend now;
  author every engine as a CPU reference first (`helios-solver`) so the GPU path
  (H-010) is a differential drop-in once the stack stabilizes. The
  `hephaestus_core::ComputeDevice` seam and `hephaestus-wgpu` op surface
  (`WgpuDevice::try_default`, `unary/scalar_elementwise_strided`, `reduction`) are
  already scoped for that increment.
  *Update (this session):* hephaestus is **verified green locally** — the workspace
  builds, `hephaestus-core` (21 tests) and `hephaestus-wgpu` (109 tests) pass, fmt
  clean, 0 code clippy warnings. Crucially the **wgpu GPU contract tests pass, so a
  usable GPU adapter exists in this environment** (upload/download round-trips,
  strided-elementwise-vs-CPU, sparse spmv/spmm all green). The source repo is not
  broken. **Remaining:** the git-dep *version-alignment* skew (hephaestus uses local
  path deps to the leto/mnemosyne/themis cluster) means Helios must consume it via a
  local `[patch]`/path (synchronized checkout), same wiring as G-11.
  *Update (H-010): CLOSED.* `helios-gpu` dispatches a real GPU kernel —
  `beam_transmission_into` computes `exp(-τ)` on the GPU (hephaestus-wgpu
  `NegOp`+`ExpOp`); a differential test vs CPU `f32::exp` passes on the live adapter.
  Wiring: replicated hephaestus's mnemosyne/moirai/hermes `[patch]` set so the
  leto→mnemosyne(git 1e014d25)→themis ^0.8 skew resolves to the local consistent
  cluster; hephaestus-wgpu consumed with default features (its `linalg` uses
  `leto-ops` ungated). *Evidence tier: verified — Helios GPU kernel runs + matches
  CPU (67 tests).* Remaining: throughput benchmark vs VoLO pending. (H-010b fused HU→μ
  kernel delivered 2026-07-02 via the hephaestus ADR-0004 authored-kernel
  seam — consumer-side `GpuAttenuationMapper`, differential vs solver 9/9.)

### Testing / tooling

- **G-8 (coverage):** No `cargo-llvm-cov` run yet; >80% core-logic coverage target
  unmeasured. Applies from first `[minor]`. → measure after H-003.

- **G-31 (process tooling, bounded-runner tags of dead runners):** a run whose runner is killed from outside leaves a tag with no end file, and `scripts/atlas_bounded_runner.py overdue` (`overdue_tags`, which reads only the end file and the deadline) lists it for good: 117 tags at atlas `6c1b720414659bba7913805e167f54da1ba43aa5`, among them `1796349267667780700-15844` (a runner ended by `taskkill` during the helios#240 review). Its `runner_pid` 15844 now belongs to an unrelated `bash` process started 2026-12-04 05:26 -05:00, about 8.5 hours after the tag (20:54 the day before), so a kill by recorded PID would hit that process.
  The atlas item ATLAS-BOUNDED-RUNNER plans an identity-checked kill of live overdue runners and a retention policy for closed tags; neither closes the tag of a runner that is gone. Needed in the runner: a reap that finds the runner dead by PID absence or a different creation time and writes the `.end.json` by exclusive create with outcome `runner-dead`, keeping the store append-only. Re-open trigger: `overdue` lists no tag whose runner is dead. The atlas board has no item for it.

- **G-32 (process tooling, overlay-free tests of an export):** atlas `6c1b720414659bba7913805e167f54da1ba43aa5` has no command-line entry that runs `cargo nextest` on a `git archive` export outside the stack overlay: `run_outside_the_overlay` (`scripts/lockfile.py:211`) is a library function whose callers run the lock check, the lock sweep, `metadata` and the published-drift check, and `overlay_stripped_configs` (`scripts/atlas_build_source.py:871`) serves build-identity records. Reviewers therefore run an export under the stack config, where a first-party `[patch]` can reach the run; for the helios#240 graph `cargo metadata` showed eunomia 0.12.1, hyperion-transport 0.3.0 and libm 0.2.16 from the registry, so no result was affected. Re-open trigger: a committed command runs the nextest of a revision export through the generator's overlay-free `--config`. The atlas board has no item for it.

## Integrated-workflow status

- **Integrated imaging-delivery workflow (clinical-realism gate): demonstrated end-to-end
  on synthetic/self-consistent data (H-041).** `helios-simulation/tests/end_to_end.rs`
  runs a shared μ through both branches (Radon→FBP→registration; helical MLC delivery→
  divergent-fan dose→scatter→DVH/gamma) with self-consistency oracles. What remains for
  the *clinical* therapy gate is orthogonal and environment-blocked: a licensed CT/plan
  dataset and an external MC reference engine (G-16), plus the anisotropic CC kernel
  (H-020g). The workflow *plumbing* across all layers is verified.

## Concurrent-agent status

- **RESOLVED (next cycle).** The peer `mnemosyne-arena` breakage that blocked `helios-gpu`
  and the moirai consumption last cycle has been reconciled by the peer (new mnemosyne
  commits landed; the crate compiles). The full workspace builds green again, and the
  moirai consumption (H-021b) was re-applied and verified — `simulate_helical_sinogram`
  dispatches per-projection work through moirai's `Adaptive` policy. Kept per the
  concurrent-agent discipline: the peer crate was never touched; the change was designed,
  reverted to stay green while blocked, then re-landed once upstream compiled.

