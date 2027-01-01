# Helios Backlog (strategic board)

[Atlas v1 dependency backlog and release checklist](docs/atlas-v1-handoffs.md)


## Radiation segment transport [patch] — complete

TERMA and primary fluence now share the checked attenuation conversion. The ray march supplies the Aequitas segment length used by the Hyperion optical-depth law.

<a id="helios-stable-qualification"></a>
## HELIOS-STABLE-QUALIFICATION — helios stable-release qualification [patch] — todo
- priority: verification; milestone: M-release; basis: [reviewed main](https://github.com/ryancinsight/helios/tree/640b7f9b638a548532ffbd60b1c93d8c0700d1b7).
- Outcome: Qualify the supported Rust and Python research workflow from CT ingest through projection, delivery, dose, and analysis, with a reproducible registry and wheel install. Retain the [release authority decisions](docs/adr/0021-release-scope-1-0.md) on the public surface and dose evidence tier.
- Acceptance: [stable-release checklist](CHECKLIST.md#stable-release-checklist) and [crate checkpoints](CHECKLIST.md#crate-checkpoints). The HDF5 reader qualification is complete through [PR #239](https://github.com/ryancinsight/helios/pull/239).
- Implementation sequence, reproduced gaps, and acceptance fixtures are in the [v1.0 qualification plan](docs/v1-qualification.md).

### Versioned sprints through v1.0.0

Each minor series starts at `.0` and advances one sprint at a time through
`.9`. Add `.10`, `.11`, and further sprints in the same series when a gate
needs another increment. The next minor opens only after the last sprint
passes that series' exit. Prepare independent work in parallel where its
inputs are ready. The sprint number identifies repository/cohort progress.
Actual published package versions follow [crate checkpoints](CHECKLIST.md#crate-checkpoints):
compatible fixes advance `z`, public additions and intentional pre-1.0
breaks take an eligible minor (with migration for breaks), and evidence-only
sprints can use the current artifacts. A package that needs a new public
contract during a numbered patch sprint ships at its next valid package
minor. No published versions are reused. Worktree, merge, and release
evidence attach to the [numbered checklist](CHECKLIST.md#numbered-sprint-checklist).

#### v0.1 history and v0.2 starting point

| Checkpoints | Recorded basis |
| --- | --- |
| `v0.1.0` | First Rust crate cohort, including the native RITK CT provider. [Cohort evidence](gap_audit.md#aequitas-04-and-native-ct-release) |
| `v0.1.1`, `v0.1.2`, `v0.1.3`, `v0.1.4`, `v0.1.5`, `v0.1.6`, `v0.1.7`, `v0.1.8`, `v0.1.9` and later 0.1 patches | Historical positions. The reviewed repository release record establishes `v0.1.0` and then `v0.2.0`. Active planning starts from the later cohort. |
| `v0.2.0` | Aequitas 0.5 provider cohort. Eleven cached archives have matching checksums and source revisions. |
| `v0.2.1` | Package-level Domain and Solver updates with matching cached receipts. Imaging 0.3.0 is separately source-tagged. [Reviewed baseline](docs/v1-qualification.md#reviewed-baseline) |

The tables name crate owners without the `helios-` prefix. **Release** means
the repository workflows and packaging, and **Docs** means the book,
checklist, ADRs, and evidence index.

<a id="sprint-series-v02"></a>
#### v0.2 — reconcile the active release cohort

| Sprint | Owners | Deliverable | Exit |
| --- | --- | --- | --- |
| `v0.2.2` | Release, Domain, Solver | H-AEQUITAS-050 archive inventory. Include allocator and reconcile Domain/Solver 0.2.1. | Each cached archive checksum, normalized manifest, embedded SHA, and source tag agrees. |
| `v0.2.3` | Imaging, Domain, Math, Planning | H-121 typed clean consumer and Imaging 0.3.0 registry reconciliation. | Record exact live index outcome for Imaging. Reproduce HU, HDF5, registration, and gradient with the available cohort. One Aequitas/Eunomia/Leto graph, no Chrono or retired charset. |
| `v0.2.4` | Release, Allocator | H-145 dispatch/tag selection repair. | Two non-quantities packages show their own SemVer decision; mismatched version and unknown package fail before publish. Pending cohort still derives package checks. |
| `v0.2.5` | Python, Release | Reconcile source tags, Cargo package, installed CI wheel and live PyPI listing separately. | Record upstream PyPI status and any published wheel hashes. A build-only artifact is recorded at that tier. |
| `v0.2.6` | Solver | H-124 sampled libm error bound and target assumptions. Review [#240](https://github.com/ryancinsight/helios/pull/240). | Precision-specific oracle rejects changed bounds; report the observed target/build and range. |
| `v0.2.7` | Solver | H-125 remove the uncontrolled absolute comparison floor. Review [#241](https://github.com/ryancinsight/helios/pull/241) after H-124. | Retain intended near-zero behavior and demonstrate a previously hidden discrepancy fails. |
| `v0.2.8` | Analysis | H-133/H-134 ROI statements and discriminating f32/f64 fixtures. | Offset invariance and invalid samples match intended outcomes; run negative controls in each precision. |
| `v0.2.9` | Release, Docs | Qualify the baseline and record open version discrepancies and exact PR evidence. | Frozen input cohort resolves and installs; close or explicitly scope any discrepancy under its actual release status. |

<a id="sprint-series-v03"></a>
#### v0.3 — bound projection and validate imaging geometry

| Sprint | Owners | Deliverable | Exit |
| --- | --- | --- | --- |
| `v0.3.0` | Solver, Imaging, Simulation, Quantities | Decide H-132 fallible contract and inventory Radon, SIRT, acquisition, dose, and portal callers. | Document typed invalid input, miss and zero-length contact separately. Build a failing fixture for each affected path. |
| `v0.3.1` | Solver, Math | Implement H-132/H-130 checked counts and a supported interval/work ceiling. | f32/f64 reject ±0, negatives, NaN, infinity, subnormal and over-budget inputs; 16 mm / 5 mm still gives four samples. |
| `v0.3.2` | Solver, Physics, Quantities | H-148 use checked attenuation samples and optical-depth accumulation for the physical projector. | A negative sample followed by positive samples cannot masquerade as a valid integral. Positive, zero, and geometric-miss cases retain their intended values. |
| `v0.3.3` | Simulation, Imaging | H-140 propagate ray and delivery errors through acquisition, portal, dose and reconstruction. | Zero SAD and invalid leaf geometry error even in an empty/closed batch. A valid miss transmits full portal fluence and contributes zero deposition. |
| `v0.3.4` | Imaging, Domain | H-144 reject physically incompatible registration grids before SSD/NCC delegation. | Origin, spacing, orientation and shape mismatches reject independently; a known integer shift retains its sign. |
| `v0.3.5` | Solver, Math, Domain | H-011d exact cell traversal under ADR 0019. | Eight cases in both precisions preserve half-line clipping, cell ties and 20 mm node versus 22 mm cell support on the 11-node fixture. |
| `v0.3.6` | Imaging, Solver | H-021c typed fan rows with full-chord and signed offset conventions. | Match analytic box and mapped parallel rays for opposed signed offsets, and recover parallel geometry at large SAD with offset fixed. |
| `v0.3.7` | Solver, Imaging, Math | H-131/H-139 hoist repeated conversions and retain checked indices. | Valid coordinates and f32/f64 values survive boundary cases; instrument conversion counts or allocation before claiming improvement. |
| `v0.3.8` | Imaging, Simulation | Replay Imaging 0.3.0 source behavior and reconcile H-113 on published Apollo/RITK. | Single offset forward, uniform half-turn FBP, limited-angle SIRT, and asymmetric pose cases pass; report SIRT residuals and adjoint diagnostic. |
| `v0.3.9` | Release, Solver, Imaging, Simulation | Qualify the supported projection and registration surface. | Record changed crate versions and API migration, check locked downstream callers, and attach geometry/error fixtures. |

<a id="sprint-series-v04"></a>
#### v0.4 — calibrate dose and qualify metrics

| Sprint | Owners | Deliverable | Exit |
| --- | --- | --- | --- |
| `v0.4.0` | Solver, Physics, Simulation, Analysis, Quantities | H-141/H-146 specify physical boundaries and supported model. | Document incident fluence, areal loss, energy transfer, receiving dose and geometry/mass dependencies with SI unit derivation. |
| `v0.4.1` | Solver, Domain | Split areal loss and validate destination pose and fluence transactionally. | 2 J/m² and τ=0.32 preserve the areal loss as such; invalid weight or output grid leaves the buffer unchanged. |
| `v0.4.2` | Physics, Quantities | Verify Hyperion coefficient and Proteus density contracts, and pin the water reference. | Distinguish mass attenuation and mass energy absorption with values from the documented 1 MeV water source; an intentional coefficient swap fails. |
| `v0.4.3` | Solver, Simulation | Calibrated primary/deposition path and known-scale fixture. | Finite-bin water calculation and calibrated delivery agree with independently derived values; invalid calibration fails before update. |
| `v0.4.4` | Solver, Simulation | Qualify the supported scatter policy and receiving-voxel normalization. | Interior and boundary energy accounting distinguish modeled loss/spill, and changing spacing or voxel mass produces the expected outcome. |
| `v0.4.5` | Analysis | H-146 calibrated DVH boundary and explicit empty ROI. | Known quantiles, volume fraction and units, plus empty and non-finite ROI cases, give documented results in both precisions. |
| `v0.4.6` | Analysis | H-146 gamma sample count and finite search/normalization handling. | Zero eligible samples has an explicit outcome. A known pass, fail and ignored voxel separate correctly; extreme supported bounds cannot overflow. |
| `v0.4.7` | Analysis, xtask | H-135/H-136/H-137 numerical conversion and ROI timing evidence. | Compare ROI/DVH/gamma on old/new implementations and both precisions. Report fixed-host ROI allocation and wall time. |
| `v0.4.8` | Solver, Simulation, Analysis | H-112/H-042 independent comparison or bounded evidence decision. | Pinned geometry, material/source, scoring and normalization; residuals and uncertainty on matched inputs; a bad scale/pose fails. |
| `v0.4.9` | Release, Analysis, Simulation | Qualify the research dose and metric scope. | Signed evidence decision, supported limits and one known-scale delivery-to-DVH replay on the selected package set. |

<a id="sprint-series-v05"></a>
#### v0.5 — produce dose influence and qualify inverse planning

| Sprint | Owners | Deliverable | Exit |
| --- | --- | --- | --- |
| `v0.5.0` | Planning, Simulation, Solver | Define H-114 effective post-MLC fluence parameter, row ordering and units. | Demonstrate what linearity covers using the leakage fixture; freeze the voxel/beamlet indexing oracle. |
| `v0.5.1` | Planning, Quantities | H-142 checked dimensions and capacity. | Overflow, zero size under the agreed policy, and long/short weights, targets and residuals get deterministic errors before allocation. |
| `v0.5.2` | Planning | Qualify native numerical inputs, projected updates and convergence policy. | Short-target probe rejects, bad steps and non-finite inputs produce attributable errors, valid nonnegative results match a small closed form. |
| `v0.5.3` | Planning | Qualify Coeus gradients, error parity and supported feature combinations. | Analytical and finite-difference gradients agree at pinned tolerances; default and autodiff builds exercise their documented contracts. |
| `v0.5.4` | Simulation, Solver | Produce calibrated influence for deterministic beamlet bases. | ID/order checked against direct delivery and valid zero fluence gives the expected baseline. |
| `v0.5.5` | Planning, Simulation, Analysis | Compose influence and optimize a supported target and ROI. | Basis and mixed input dose match direct simulation. Objective, units and physical ROI landmarks agree. |
| `v0.5.6` | Planning, Allocator, xtask | Record dense construction copies and per-iteration allocations. | Four optimizer work buffers remain iteration-independent. Peak bytes include conversion copies and Coeus tensor storage. |
| `v0.5.7` | Planning, Simulation | Bound supported workloads before allocation. | Exercise capacity edge cases and a representative memory case; qualify a blocked/operator path only if the selected problem size needs it. |
| `v0.5.8` | Planning, Python, Docs | Check migration, thin native/Python validation mapping and examples. | Standalone Rust planning example and the existing Python optimizer produce agreed values and reject matched invalid inputs. |
| `v0.5.9` | Release, Planning, Simulation | Qualify the inverse-planning cohort. | Exact registry/package features, deterministic replay and measured peak memory support the documented problem-size scope. |

<a id="sprint-series-v06"></a>
#### v0.6 — preserve CT, RTSTRUCT and archive geometry

| Sprint | Owners | Deliverable | Exit |
| --- | --- | --- | --- |
| `v0.6.0` | Domain, Analysis | Define supported input objects, identity, transfer syntax and frame/patient coordinate contracts. | Classify classic CT/MVCT, RTSTRUCT, and unsupported input explicitly; identify provider and fixture licenses. |
| `v0.6.1` | Domain | Validate classic image/frame admission with RITK. | SOP class, single-frame policy, signed stored bits and finite HU rescale pass positive/negative fixtures. |
| `v0.6.2` | Domain | H-143 enforce homogeneous study/series/frame identity during assembly. | Same-geometry mixed ID slices and duplicates reject; shuffled valid slices preserve expected HU order. |
| `v0.6.3` | Domain, Math | Patient-space landmarks and oblique geometry. | Axis permutation and anisotropic spacing produce independently checked LPS landmarks; rejected irregular stack has a specific reason. |
| `v0.6.4` | Domain, Release | Confirm a released typed RITK RTSTRUCT interface for H-115. | Pin provider archive and demonstrate that ROI, image and frame references survive parse. A provider hold remains visible at series exit. |
| `v0.6.5` | Domain, Analysis | Interpret typed contour/reference subset. | Closed planar and XOR fixtures preserve topology; mixed or unsupported topology and broken references reject under the documented policy. |
| `v0.6.6` | Analysis, Domain | H-032d contour rasterization into an oriented grid. | Analytic hole volume and asymmetric landmarks agree with an independent rasterizer at stated voxelization tolerance. |
| `v0.6.7` | Domain, Analysis | H-115 supported RTSTRUCT round trip through RITK. | Reopened objects preserve ROI identifiers, references and supported contour semantics when read by a second reader. |
| `v0.6.8` | Domain, Simulation | Replay licensed CT/RTSTRUCT and canonical Consus archives with registry providers. | Record license/checksum; preserve expected HU, frame/pose and archive bytes, and reject unsupported HDF5 descriptors before reading payload. |
| `v0.6.9` | Release, Domain, Analysis | Qualify the interop feature matrix and provider scope. | Clean default/DICOM/storage/combined Rust replays, published RITK support or an approved scope change, and matching package receipts. |

<a id="sprint-series-v07"></a>
#### v0.7 — qualify installed Python workflows

| Sprint | Owners | Deliverable | Exit |
| --- | --- | --- | --- |
| `v0.7.0` | Python, Release | Define supported workflow, wheel identities, CPython floor and ABI. | Freeze approved export list, passed-through units, array/copy policy, and errors in the packaging matrix. |
| `v0.7.1` | Python, Planning, Physics | Align existing Python exports with checked Rust input contracts. | Installed wheel rejects mismatched shape, invalid step and invalid physics inputs with the intended exception classes. |
| `v0.7.2` | Python, Docs | H-118/H-118a reconcile signatures, stubs, docstrings and PEP 561 package data. | Clean strict type check resolves all shipped signatures and rejects a deliberately wrong input type. |
| `v0.7.3` | Python, Domain, Simulation | H-041c expose the agreed CT workflow through thin binding calls. | Licensed fixture values, errors, axes, and GIL/copy behavior match the Rust seam. |
| `v0.7.4` | Python, Analysis, Planning | Differential replay against the Rust workflow. | Match imported CT landmarks and selected downstream values and errors; corrupt a fixture to verify rejection. |
| `v0.7.5` | Python, Release | Native wheel install matrix. | Fresh Python environments exercise the CPython floor and a current supported runtime on each advertised wheel target. |
| `v0.7.6` | Python, Release | Verify wheel and sdist metadata and ABI. | Inspect wheel tags, dynamic version, `helios` import, typing files and content hashes; replay build/install from sdist on a supported host. |
| `v0.7.7` | Release, Python | Rehearse independent PyPI selection and Trusted Publishing transfer. | Exact release artifact flows through tag/package/hash checks; mismatch prevents promotion. |
| `v0.7.8` | Python, Docs | Installed-user examples and migration. | Run sample code outside the checkout; verify changed error, unit and array contracts against approved docs. |
| `v0.7.9` | Release, Python | Qualify Python distribution readiness. | Reviewed archive and wheel/SHA records, clean installs with intended provider identity, and declared support boundaries. |

<a id="sprint-series-v08"></a>
#### v0.8 — qualify acceleration and performance

| Sprint | Owners | Deliverable | Exit |
| --- | --- | --- | --- |
| `v0.8.0` | GPU, Solver, Simulation | Define supported CPU/WGPU capabilities and Hephaestus ownership. | Matrix states f32/device/grid constraints, dispatch policy and unsupported branches. |
| `v0.8.1` | GPU, Solver, Math | H-147 host-side resource/count admission. | Accepted finite count at the agreed boundary and above-limit rejection before dispatch prove integer and precision limits. |
| `v0.8.2` | GPU, Quantities | Align invalid-step, non-finite attenuation and invalid-ray outcomes. | Bounded host-only fixtures prove admission behavior without requiring a device. |
| `v0.8.3` | GPU, Solver | Live projection differential with analytical chords. | Axis-aligned central and oblique rays, forward half-line, near faces and misses match documented CPU values and tolerance. |
| `v0.8.4` | GPU, Physics | Live attenuation map and transmission differential. | Clamp/density conversion, one energy coefficient and exponential response reproduce values with documented f32 error. |
| `v0.8.5` | GPU, Simulation | Exercise CPU-only and explicit fallback dispatch. | Oriented grid, absent adapter and unsupported precision produce documented CPU selection or typed error. |
| `v0.8.6` | GPU, Release | Qualify the advertised live adapter matrix. | Exact adapter/backend/driver plus GPU Nextest receipts identify what executed. Skipped or unavailable devices remain unqualified. |
| `v0.8.7` | xtask, Release | H-120 reconcile and partition the benchmark instrument. | The expected ABBA/BAAB order, fixed settings, failure verdict and CI smoke inventory agree. |
| `v0.8.8` | Solver, GPU, Analysis, Planning, xtask | Run replicated benchmarks and measure memory. | Fixed-host dose/projection, transfer/resident GPU, DVH and optimizer measurements include wall time and peak host/device bytes. |
| `v0.8.9` | Release, GPU, Solver | Qualify CPU/WGPU package and performance claims. | Same-instrument comparisons satisfy recorded budgets; any backend absent from the passed matrix is outside the approved claim. |

<a id="sprint-series-v09"></a>
#### v0.9 — rehearse the stable candidate

| Sprint | Owners | Deliverable | Exit |
| --- | --- | --- | --- |
| `v0.9.0` | All crates, Release | Draft package/API/feature freeze. Recheck H-003b and reconcile consumer-owned scope. | Every supported entry point, provider identity, file/unit contract and exclusion has an owner and acceptance path. |
| `v0.9.1` | Domain, Imaging, Python | Recheck historical input/archive/package compatibility. | Exercise selected v0.1/v0.2-era DICOM/HDF5 inputs and documented transition behavior through clean consumers. |
| `v0.9.2` | Domain, Solver, Simulation, Analysis, Planning | Exact integrated CT-to-plan replay. | Pinned fixture yields geometry, dose, ROI/DVH and optimization results with independent evidence and failing controls. |
| `v0.9.3` | Release, Math, Quantities, Allocator | Lock/provider and reverse-consumer qualification. | Standalone consumers agree on provider versions and public type identities. Program-owned allocator remains opt-in. |
| `v0.9.4` | Docs, xtask | H-110/H-111/H-116 book claims, executable examples and figures. | Build, links and non-vacuous sample tests pass, and every cited public API resolves. |
| `v0.9.5` | All crates, Release | Supported feature, compiler and platform matrix. | Recorded default/reduced/all-feature combinations, adopted MSRVs, and Rust/Python/GPU support match actual CI and live tests. |
| `v0.9.6` | Release, All crates | Rust packaging and dependency ordering rehearsal. | Normalized package manifests, per-crate SemVer, dry-run selection, and archive identity pass; verify dev-only edges separately. |
| `v0.9.7` | Python, Release | Rehearse stable wheel/sdist and release documentation promotion. | Protected workflow routes valid distributions and rejects bad tags/metadata; installed artifacts reproduce the accepted fixture. |
| `v0.9.8` | Release, Docs | H-117 board closure and recovery drill. | Simulate partial publication and a replacement patch; record dependent holds and immutable artifact evidence. |
| `v0.9.9` | Release, All crates | Decide beta readiness and freeze criteria. | Agree the supported scope, H-112 evidence tier, open-item disposition, migration and exact artifact replays; resolve in-scope correctness blockers. |

<a id="sprint-series-v10"></a>
#### v1.0 — qualify prereleases and promote stable

| Sprint | Owners | Deliverable | Exit |
| --- | --- | --- | --- |
| `v1.0.0-beta.1` | Release, All crates | Freeze supported Rust/Python contracts under ADR 0021 and exercise downstream migration. | Reviewed scope, updated consumers, and exact beta fixtures pass. Additional beta numbers absorb fixes needed for readiness. |
| `v1.0.0-rc.1` | Release, All crates | Independently replay the frozen candidate. | Full gates and archived evidence at the exact RC, zero open correctness blockers in scope. Use the next RC for changes that need requalification. |
| `v1.0.0` | Release, All crates | Promote the approved cohort dependency-first. | Crates.io/PyPI checksums, tags, hosted documentation, provider identities and clean installed tests agree. |

The next claim is `v0.2.2`. When needed, extend a series with a named fix,
owner, prerequisite and discriminating test. For example, `v0.6.10` would
replay the exact RTSTRUCT provider/reader gate if it remained open after
`v0.6.9`. A failing exit carries forward to the additional sprint.

Proposed follow-ons after stable qualification include statistical
reconstruction (H-030b), advanced registration (H-044c), and the full
zero-copy NumPy surface (H-040b). The freeze review decides their status.

### Qualification follow-ups

<a id="H-140"></a>
## H-140 — Reject invalid beamlet geometry at shared callers [major] — todo

- Status: todo
- Basis: [reviewed source and evidence](docs/v1-qualification.md#reviewed-baseline)
- Priority: correctness
- Milestone: M-imaging. Target: `v0.3.3`. Needs: H-132 and H-148.
- Scope: `helios-simulation` delivery/acquisition/dose/portal. Validate the request at entry, then keep malformed rays distinct from geometric misses through the shared beamlet seam.
- Acceptance: zero SAD on a central leaf returns a typed error in portal and dose. Cover invalid pitch, angle, couch, fluence and empty batch with invalid configuration. A valid miss preserves incident portal fluence and deposits zero.

<a id="H-141"></a>
## H-141 — Separate primary areal loss from calibrated absorbed dose [major] — todo

- Status: todo
- Basis: [reviewed source and evidence](docs/v1-qualification.md#reviewed-baseline)
- Priority: correctness
- Milestone: M-dose-engine. Target: `v0.4.0`–`v0.4.4`. Needs: H-132, H-140, published provider capabilities confirmed.
- Scope: `helios-solver`, `helios-physics`, `helios-simulation`, `helios-analysis`. Distinguish raw loss from calibrated dose, validate geometry/inputs/finite updates, and preserve transactional caller output on rejected deposition.
- Acceptance: the 2 J/m², τ=0.32 case preserves the areal loss in its own type; the calibrated water fixture passes an independent coefficient/units oracle; NaN weight and wrong output pose/shape leave the destination untouched. H-112 follows this boundary.

<a id="H-142"></a>
## H-142 — Check inverse-planning dimensions and numerical inputs [major] — todo

- Status: todo
- Basis: [reviewed source and evidence](docs/v1-qualification.md#reviewed-baseline)
- Priority: correctness
- Milestone: M-dose-engine. Target: `v0.5.1`–`v0.5.3` for Rust, `v0.7.1` for installed Python. Needs: none for the input repair; blocks H-114 integration.
- Scope: `helios-planning` hand/Coeus paths and the thin Python wrapper. Check products before allocation, reject wrong-length/invalid inputs and agree on finite values and iteration semantics.
- Acceptance: the two-voxel short-prescription probe returns an error; long/short transpose inputs, overflowing shapes, and invalid step fail deterministically. Valid results match hand and Coeus oracles and preserve the existing dense allocation test.

<a id="H-143"></a>
## H-143 — Retain classic CT series and frame identity [minor] — todo

- Status: todo
- Basis: [reviewed source and evidence](docs/v1-qualification.md#reviewed-baseline)
- Priority: correctness
- Milestone: M-interop. Target: `v0.6.1`–`v0.6.3`. Needs: released RITK typed attribute access. Blocks H-115 identity mapping.
- Scope: `helios-domain` CT frame and series assembly. Check SOP class/instance, frame count, study/series/frame consistency, duplicates, geometry, and finite HU. Explicitly decline unsupported enhanced input until qualified.
- Acceptance: two parseable slices with identical geometry but different series or frames no longer stack. Check positive oblique LPS/HU values, shuffled slices, duplicate identities and coordinates, and unsupported objects.

<a id="H-144"></a>
## H-144 — Validate grid agreement for translation registration [major] — todo

- Status: todo
- Basis: [reviewed source and evidence](docs/v1-qualification.md#reviewed-baseline)
- Priority: correctness
- Milestone: M-imaging. Target: `v0.3.4`, replay at `v0.3.8`. Needs: none.
- Scope: `helios-imaging` supplies only the fixed dimensions to RITK. Define equal-grid admission or explicit resampling at the Helios boundary while retaining provider metric errors.
- Acceptance: equal element count with different dimensions, spacing, origin, or orientation fails with an attributable grid error for SSD and NCC. A valid known shift and the existing nonfinite/undefined-metric cases retain their outcomes.

<a id="H-145"></a>
## H-145 — Gate the actual package selected for release [patch] — todo

- Status: todo
- Basis: [reviewed source and evidence](docs/v1-qualification.md#reviewed-baseline)
- Priority: correctness
- Milestone: M-release. Target: `v0.2.4` dispatch/tag repair, full replay at `v0.9.6`.
- Scope: direct Rust release currently calls SemVer for a literal `helios-quantities`. Retain the pending path's dynamic gate and use one validated package/version selection for the direct gate and dry-run. Cover the independent allocator and prove the PyPI tag routes separately.
- Acceptance: two non-quantities selections resolve their own exact baseline and semver verdict, a mismatch/unknown package fails before publication, and a dispatch dry-run produces package-qualified evidence. No distribution upload is necessary to run the gate test.

<a id="H-146"></a>
## H-146 — Define invalid and empty dose metrics outcomes [major] — todo

- Status: todo
- Basis: [reviewed source and evidence](docs/v1-qualification.md#reviewed-baseline)
- Priority: correctness
- Milestone: M-dose-engine. Target: `v0.4.5`–`v0.4.6`. Needs: H-141 for the calibrated input type. Blocks H-112 acceptance runs.
- Scope: `helios-analysis` DVH and gamma. Handle empty ROI, invalid values/geometry/normalization and no evaluated gamma samples at the reporting boundary; leave existing legitimate metric values intact.
- Acceptance: an empty DVH and zero eligible gamma samples have explicit results without panic or a reported passing comparison. Invalid finite-range products and search bounds cannot overflow. Compare known pass/fail and excluded-voxel cases in both precisions.

<a id="H-147"></a>
## H-147 — Bound the device ray march and qualify live backends [minor] — todo

- Status: todo
- Basis: [reviewed source and evidence](docs/v1-qualification.md#reviewed-baseline)
- Priority: correctness
- Milestone: M-release. Target: `v0.8.1`–`v0.8.6`. Needs: H-132 and the released Hephaestus contract.
- Scope: locked Hephaestus 0.30 checks positive `step` and f32-exact dimensions but the WGSL computes `u32(ceil(len / step))` separately. Establish a shared safe workload and numeric limit before executing a device kernel.
- Acceptance: oversized requests fail in a host-side test with no dispatch. Normal axis-aligned f32 fixtures pass on an identified WGPU adapter with CPU differentials. Rotated geometry fails before upload or uses explicitly selected CPU execution.

<a id="H-148"></a>
## H-148 — Validate physical attenuation before projection reduction [major] — todo

- Status: todo
- Basis: [bounded attenuation probe](docs/v1-qualification.md#reproduced-contract-gaps)
- Priority: correctness
- Milestone: M-imaging. Target: `v0.3.2`. Needs: H-132 checked plan and error contract. Blocks H-140 propagation.
- Scope: solver physical projector. Reuse the Hyperion-backed sample/optical-depth boundary shared by deposition and parallel primary fluence. Preserve a separate mathematical path if an existing caller needs signed scalar integration.
- Acceptance: the signed slab with samples −0.2 and +0.4 cm⁻¹, each over 2 mm, returns an attributable error instead of τ=0.04; finite valid contributions and geometric misses preserve the stated contract in both precisions.

<a id="H-AEQUITAS-050"></a>
## H-AEQUITAS-050 — Publish the shared physics providers [major]

- Status: todo
- Priority: correctness
- Milestone: M-release
- Target: reconcile the shipped 0.2.0 cohort during `v0.2.2`–`v0.2.9`. Local registry
  receipts cover the 11 archives. Attach the exact hosted checks and fresh
  typed-consumer evidence before closing the item.
- acceptance: [ADR 0022](docs/adr/0022-published-physics-provider-boundary.md),
  exact hosted checks, 11 archive receipts, and a fresh typed consumer.

## M-dose-engine: delivered dose carries independent evidence — needs: M-imaging
- exit: the dose boundary demonstrates absolute calibration and unit correctness for supported paths; H-112 passes or the authority records a bounded decision; H-114 wires `DoseInfluence` from simulation to planning.
## M-imaging: the projector is exact and provider-delegated — needs: none
- exit: ADR 0019 cases 1-8 pass in f32/f64, fan rays match the parallel projector within the roundoff bound, no declared provider stays locally substituted.
## M-interop: clinical and scripting boundaries are typed — needs: none
- exit: DICOM-RT I/O round-trips structure sets, the Python surface is typed with PEP 561 metadata, the native DICOM graph stays free of the retired charset and Chrono dependencies.
## M-book: the book's claims resolve against the tree — needs: none
- exit: zero unresolved chapter-body paths, `mdbook test` executes a non-zero test count, the figure tree matches the SUMMARY.
## M-board: hygiene and locks are green — needs: none
- exit: no stale statuses or duplicate IDs, the benchmark runner is partitioned within the file target, the locked workspace compiles against one coherent provider graph.
## M-release: stable transport-and-dose release (authority-gated) — needs: M-dose-engine, M-imaging, M-interop, M-book, M-board
- exit: `cargo semver-checks`, publish dry-run, `cargo doc`, full nextest/doctest green, zero open correctness items. Veto: release authority sets the API-freeze contents; never forces `publish = true` without it.
## M-ecosystem: consumer-owned coupling (harmonia, asclepius) — needs: M-release
- exit: consumer receipts on their own boards; does not gate 1.0.
- ladder: [ADR 0021](docs/adr/0021-release-scope-1-0.md); every open item below carries exactly one `milestone:`.

Single source of cross-session strategy. Each item carries a stable ID, a
change-class tag, a status, an owner, and a claimed scope. Triage order: correctness
gaps → architecture drift → missing tests → docs → PM cleanup.

Status: `todo` · `in-progress` · `review` · `done`

## Current integration slice — 2026-07-14

| ID | Item | Class | Status | Owner | Scope |
|----|------|-------|--------|-------|-------|
| H-099 | Type inverse-planning DVH floor/ceiling and gEUD reference doses with Aequitas `AbsorbedDose`, type public DVH gEUD volume-effect parameters as `Dimensionless`, retain scalar extraction only at Coeus/Asclepius boundaries, remove stale RustSec advisory ignores, and refresh the locked direct dependency edge. | [arch] [major] | done | Codex | `Cargo.lock`, `crates/{helios-analysis,helios-planning}/**`, callers, `deny.toml`, `.github/workflows/ci.yml`, ADR 0017 and PM artifacts |
| H-101 | Type the public Compton photon-energy inputs as Aequitas `Energy<T>`, preserve the validated MeV Python boundary, and reverify the provider graph and value-semantic gates after rebasing PR #34 onto current `main`. | [arch] [major] | done | Codex | `crates/helios-physics/**`, `crates/helios-physics/examples/compton_physics.rs`, `crates/helios-python/src/lib.rs`, `docs/adr/0010-compton-energy-quantity.md`, PM artifacts |
| H-097 | Type the public `helios-imaging` Radon geometry contract with Aequitas `Angle<T>` and `Length<T>` for sinogram angles, detector offsets, source distance, and ray step; keep scalar extraction at trigonometry, mesh, and filter boundaries, refresh the stale locked provider graph, and document that no complex or imaginary unit applies. | [arch] [major] | done | Codex | `crates/helios-imaging/**`, imaging callers/examples, `Cargo.lock`, `docs/adr/0016-radon-geometry-quantities.md`, PM artifacts |
| H-098 | Repair the phase-replicated benchmark gate and standalone provider graph: materialize candidate and historical-baseline path dependencies at workspace `.`, require locked metadata and benchmark commands, remove job-level error masking, and verify the merged Gaia/Asclepius Eunomia-0.8 graph at the exact Helios head. | [patch] | done | Codex | `.github/workflows/ci.yml`, `Cargo.toml`, `Cargo.lock`, `gap_audit.md`, `CHECKLIST.md`, `backlog.md` |
  - Follow-up (2026-09-21): every dependency-resolving Cargo invocation in the hosted CI workflow now carries `--locked`, including Clippy, nextest, doctests, rustdoc, figure checks, Python wheel builds and benchmark smoke.
| H-094 | Type the `helios-gpu::GpuAttenuationMapper` mass-attenuation and water-density constructor inputs with Aequitas; keep cm-based extraction at the fused GPU formula boundary and migrate tests/examples. | [arch] [major] | done | Codex | `crates/helios-gpu/**`, `docs/adr/0013-gpu-attenuation-quantities.md`, PM artifacts |
| H-095 | Type public scatter/deposition ranges, voxel sampling pitches, and spectral weights with Aequitas; convert to solver-native centimetre/millimetre scalars only at formula and mesh boundaries, and preserve real-only Eunomia scalar execution. | [arch] [major] | done | Codex | `crates/helios-solver/src/{dose,scatter,oriented_scatter}.rs`, `crates/helios-simulation/src/dose_accumulation.rs`, callers, ADR and PM artifacts |
| H-096 | Type `helios-simulation::HelicalProjection` optical-depth and transmission outcomes as Aequitas `Dimensionless`; preserve Hyperion `OpticalDepth` as the transport-law boundary and migrate value assertions without changing dense-field scalar storage. | [arch] [major] | done | Codex | `crates/helios-simulation/src/acquisition.rs`, callers/tests, PM artifacts; `gap_audit.md` remains peer-dirty and is excluded until reconciliation |
| H-061 | Compile and audit the three runnable examples against the synchronized Atlas graph; keep the mdBook chapter layout forward-compatible; remove Helios's direct dicom-rs `ndarray` feature activation. | [patch] | done | Codex | `Cargo.toml`, `Cargo.lock`, `crates/*/examples/**`, `docs/book/**`, PM artifacts |
| H-062 | Reduce repeated DVH threshold-query work without changing the sorted-sample contract; compare linear and binary-bound query paths with value-semantic boundary coverage. | [patch] | done | Codex | `crates/helios-analysis/src/dvh.rs`, `crates/helios-analysis/benches/**`, `CHECKLIST.md`, `gap_audit.md`, `CHANGELOG.md` |
| H-063 | Align Helios's direct DICOM dependency with the `ritk-dicom` provider graph so one `dicom-core` type crosses the consumer boundary; verify the workspace examples and DICOM feature path. | [patch] | done | Codex | `Cargo.toml`, `Cargo.lock`, `crates/helios-domain/src/dicom.rs`, `CHECKLIST.md`, `gap_audit.md`, `CHANGELOG.md` |
| H-064 | Move all Helios DICOM parsing, attribute access, decoding, and synthetic-input verification behind `ritk-dicom`; remove the direct `dicom-rs` consumer dependency and preserve the real slice/series value contracts. | [arch] | done | Codex | `Cargo.toml`, `crates/helios-domain/**`, `ARCHITECTURE.md`, `README.md`, `SPRINT_2.md`, PM artifacts |
| H-065 | Advance Helios's reproducible provider graph to Moirai 0.3.0 after the upstream retirement of the unowned NUMA iterator; compile every example against the resolved graph. | [patch] | done | Codex | `Cargo.lock`, `CHECKLIST.md`, `gap_audit.md`, `CHANGELOG.md` |
| H-066 | Remove Helios's unused direct `num-traits` dependency while preserving provider-owned transitive requirements; verify the locked workspace graph. | [patch] | done | Codex `/root` stale-peer takeover | `Cargo.toml`, `backlog.md`, `CHECKLIST.md`, `gap_audit.md`, `CHANGELOG.md` |
| H-067 | Refresh the reproducibility lock to merged `apollo-fft` 0.25.0, Eunomia 0.4.0, Leto 0.38.2, and Hephaestus 0.17.0; remove the obsolete transitive `num-complex` package; verify the complete locked workspace without source or manifest compatibility changes. | [patch] | done | Codex `/root` stale-peer takeover | `Cargo.lock`, `backlog.md`, `CHECKLIST.md`, `gap_audit.md`, `CHANGELOG.md` |
| H-068 | Back validated energy and voxel-spacing newtypes with Aequitas quantities while preserving Helios-specific validation and public display units; keep Hounsfield units local as a calibrated non-SI scale. | [arch] | done | Codex `/root` | `Cargo.toml`, `Cargo.lock`, `crates/helios-quantities/**`, `docs/adr/**`, PM artifacts |
| H-071 | Replace the tautological same-run benchmark check with Atlas's phase-replicated Criterion gate pinned to merge `9bfb722`; run native tests through the committed Nextest budget and delete the copied Python classifier. | [arch] [patch] | done | Codex `/root` | `.github/workflows/ci.yml`, `.github/scripts/check_regressions.py`, `README.md`, PM artifacts |
| H-072 | Upgrade the thin Python boundary to PyO3 0.29.0, close RUSTSEC-2025-0020 plus RUSTSEC-2026-0177 without moving domain logic into the binding crate, and enforce value-semantic tests against the built extension. | [patch] | done | Codex `/root` | `Cargo.toml`, `Cargo.lock`, `crates/helios-python/**`, `.github/workflows/ci.yml`, PM artifacts |
| H-073 | Use the native RITK Specific Character Set decoder and remove the RUSTSEC-2021-0153 hold. | [patch] | done | Codex | `Cargo.lock`, `deny.toml`, `.github/workflows/ci.yml` |
| H-074 | Align the direct Aequitas and Proteus revisions with the merged temperature-response provider graph so Helios and Hephaestus resolve one Aequitas source identity. | [patch] | done | Codex | `Cargo.toml`, `Cargo.lock`, PM artifacts |
| H-076 | Replace Helios-owned gEUD/TCP/NTCP equations and the duplicate Coeus gEUD tape with Asclepius-owned laws; store the DVH response sample as Aequitas doses, preserve zero-copy evaluation, migrate callers to typed failures, and verify the planning gradient plus delivered-dose workflow. | [arch] [major] | done | Codex `/root` | `Cargo.toml`, `crates/helios-analysis/**`, `crates/helios-planning/**`, `crates/helios-simulation/tests/**`, architecture and PM artifacts |
| H-078 | Adopt Tyche's versioned normal-sampling stream, remove local patch masking, and pin the quantum-noise replay vector to an explicit algorithm. | [arch] [major] | done | Codex `/root` | `Cargo.toml`, `Cargo.lock`, `crates/helios-imaging/src/noise.rs`, ADR and PM artifacts |
| H-079 | Repair the merged H-078 hosted gate by formatting the full workspace, aligning provider checkout with the lock graph, and materializing the historical baseline's Tyche path dependency. | [patch] | done | Codex `/root` | `.github/workflows/ci.yml`, workspace examples, PM artifacts |
| H-080 | Replace Helios-owned photon coefficient, NIST-table, projection-law, and raw non-mutating Beer–Lambert paths with direct Hyperion contracts; retain HU calibration, Compton source models, grid traversal, dose deposition, imaging, and delivery in Helios. Acceptance: deleted local owners have zero residue; invalid coefficient/optical-depth inputs return typed provider errors; CPU/GPU transmission differentials use Hyperion as the reference; focused crates pass format, warning-denied Clippy, Nextest, doctest, Rustdoc, and examples. | [arch] [major] | done | Codex `/root` | `Cargo.toml`, `Cargo.lock`, `crates/helios-{physics,solver,imaging,simulation,gpu}/**`, root architecture and PM artifacts |
| H-081 | Move mutating ray TERMA deposition onto Hyperion optical-depth/transmission while preserving transactional failure semantics and a no-per-segment-allocation hot path. Acceptance: invalid sampled attenuation leaves the dose volume unchanged; energy conservation and step-size invariance remain green; all dose-accumulation callers propagate the typed transport error. | [arch] [major] | done | Codex `/root` | `crates/helios-solver/src/deposition.rs`, `crates/helios-simulation/src/dose_accumulation.rs`, callers, tests, docs |
| H-082 | Align hosted path-dependency materialization and `Cargo.lock` with Atlas graph `4a69a6a`, which contains the published Aequitas, Proteus, Asclepius, Leto, Hephaestus, and Eunomia revisions required by H-080. Acceptance: a clean checkout resolves the committed provider graph under `--locked`; locked Rust and built-wheel Python jobs pass at one correction head. Evidence: clean all-target compilation passed; hosted run `29882508040` passed both lanes at `22bea48`. | [patch] | done | Codex `/root` | `Cargo.lock`, `.github/workflows/ci.yml`, `CHECKLIST.md`, `backlog.md`, `CHANGELOG.md` |
| H-083 | Recover the stale book-expansion worktree without publishing nonexistent Helios APIs; retain only source-grounded documentation, validate the mdBook and generated parity index, and prove the legacy-surface allowlist against the scanner. | [patch] | done | Codex `/root/architecture_audit` stale-peer takeover | `docs/book/**`, `parity_artefacts/INDEX.md`, `xtask/legacy_surface.allowlist`, PM artifacts |
| H-084 | Repair the hosted provider checkout after H-080 introduced Hyperion beyond the pinned Atlas snapshot; pin every CI lane to the current Atlas revision containing the Hyperion gitlink and pass the complete hosted matrix. Evidence: PR #18 run `29945796230` passed Rust, Python, and replicated benchmark lanes. | [patch] | done | Codex `/root/architecture_audit` | `.github/workflows/ci.yml`, PM artifacts |
| H-085 | Enforce the committed runtime budget for every Criterion binary: one-iteration smoke execution terminates at 60 seconds and each full measurement terminates at 300 seconds, while retaining the existing benchmark IDs, workloads, baselines, counterbalancing, and classifier. Evidence: exact-head run `29955993829` passed Rust, Python, 60-second smoke, 300-second full measurements, and replicated classification. | [patch] | done | Codex `/root/architecture_audit` | `.github/workflows/ci.yml`, benchmark PM artifacts |
| H-086 | Publish the source-backed mdBook through the repository's GitHub Pages site; build `docs/book` with the pinned mdBook release, upload the configured static output, deploy only from `main`, declare the `/helios/` project-site base path, and link the published book from the README. | [patch] | done | Codex `/root` | `.github/workflows/book-pages.yml`, `docs/book/book.toml`, `README.md`, PM artifacts |
| H-087 | Materialise the deterministic figure set for the `docs/book/` mdbook: commit seven hand-authored SVGs (photon attenuation, CT calibration, Radon sinogram profile, DVH curve, dose heatmap, MLC leaf-open sinogram, architecture stack) under `docs/book/figures/`, link them from `SUMMARY.md` / `README.md` / example chapters, add `xtask prebook` that verifies + SHA-256-hashes the figure set into a `MANIFEST.json` (byte-deterministic across runs), and add Appendix F cross-link to `repos/parity_artefacts/INDEX.md`. | [patch] | done | Codex `/root` | `docs/book/{figures,SUMMARY.md,README.md,examples/*.md}`, `xtask/{src/main.rs,src/prebook.rs,Cargo.toml}`, `repos/parity_artefacts/INDEX.md`, PM artifacts |
| H-088 | Add `prebook check-figures` subcommand that byte-scans `docs/book/SUMMARY.md` + `docs/book/README.md` for `figures/*.svg` references and asserts each one is listed in `super::prebook::FIGURE_SPECS`. Drift (orphan docs refs, or spec entries with no docs caller) exits non-zero; SSOT_IN_SYNC exits 0. Closes the SSOT drift risk H-087 review flagged by failing CI when a docs figure link is added without a matching FIGURE_SPECS entry (or vice versa). | [minor] | done | Codex `/root` | `xtask/src/{main.rs,check_figures.rs}` |

| H-086 | Publish the source-backed mdBook through the repository's GitHub Pages site; build `docs/book` with the pinned mdBook release, upload the configured static output, deploy only from `main`, declare the `/helios/` project-site base path, and link the published book from the README. | [patch] | done | Codex `/root` | `.github/workflows/book-pages.yml`, `docs/book/book.toml`, `README.md`, PM artifacts |
| H-089 | Replace raw scalar DVH dose results and thresholds with Aequitas `AbsorbedDose<T>` while retaining dimensionless fractions, indices, probabilities, and scalar dense-field storage. Migrate all analysis/simulation callers and book examples; preserve nearest-rank, masked, NaN, Asclepius-law, and end-to-end value semantics. | [arch] [major] | done | Codex | `crates/helios-analysis/**`, `crates/helios-simulation/**`, `docs/adr/0006-dvh-dose-quantities.md`, `docs/book/**`, PM artifacts |
| H-090 | Type gamma distance-to-agreement and search radius as Aequitas `Length<T>`, global/local dose criteria and pass-rate thresholds as `AbsorbedDose<T>`, and migrate every analysis/simulation caller and book snippet. Preserve Low gamma values, local/global normalization, grid identity, and scalar pass-rate semantics. | [arch] [major] | done | Codex | `crates/helios-analysis/**`, `crates/helios-simulation/**`, `docs/adr/0007-gamma-physical-criteria.md`, `docs/book/**`, PM artifacts |
| H-091 | Carry Aequitas `EnergyPerArea<T>` through helical delivery, portal fluence, and delivered-dose geometry; type couch position, leaf width, sampling step, standoff, and point-source axis as `Length<T>`. Convert to the millimetre-based voxel/ray kernel only at the numerical boundary and preserve scalar dense-volume storage. Verify closed-leaf zero, attenuation monotonicity, fluence linearity, geometry limits, f32 instantiation, all examples, and the end-to-end delivery workflow. | [arch] [major] | done | Codex | `crates/helios-simulation/**`, `docs/adr/0008-delivery-physical-quantities.md`, `docs/book/**`, PM artifacts |
| H-092 | Partition image-quality APIs by physical semantic: retain raw scalar MVCT intensity metrics, add Aequitas `AbsorbedDose<T>` ROI statistics and volume RMSE for dose-specific callers, and migrate the clinical validation example. Acceptance: shared value kernels, typed dose mean/std/RMSE, dimensionless contrast/CNR, f32 tests, docs, and focused analysis gates. | [arch] [minor] | done | Codex | `crates/helios-analysis/**`, `crates/helios-simulation/examples/validation_clinical.rs`, `docs/adr/0009-image-quality-physical-semantics.md`, PM artifacts |
| H-093 | Restore the omitted Aequitas helical-delivery and collimation commits on current `main`: keep `HelicalDelivery` geometry/time/angle/velocity and `FieldAperture` penumbra typed at public boundaries, migrate current callers, and refresh the audit with exact local evidence. | [arch] [major] | done | Codex | `crates/helios-domain/src/{helical,collimation}.rs`, `crates/helios-simulation/**`, PM artifacts |
| H-100 | Route Helios GPU-resident buffers through the provider-owned Themis placement contract; remove default/current-tier allocation calls without introducing a local placement vocabulary, preserve Melinoe as Moirai-owned transitively, and retain the exact lock edge. | [arch] [minor] | done 2026-08-05 (local source slice; hosted/locked graph pending overlay reconciliation) | Codex | `Cargo.toml`, `Cargo.lock`, `crates/helios-gpu/{Cargo.toml,src/{attenuation,projection,transmission}.rs}`, PM artifacts |
| H-101 | Add a `book_*.rs` Helios GPU example that exercises the Themis-backed placement seam through the `helios-gpu` API surface without changing solver/domain behavior. | [patch] | done 2026-08-07 | current session | `crates/helios-gpu/examples/book_gpu_placement_hint.rs`, `backlog.md`, `CHECKLIST.md` |
| H-102 | Repair the Helios Pages caller so source, example, manifest, and lockfile changes rebuild the book; install the pinned `mdbook-linkcheck2` renderer in the same hosted build. | [patch] | done 2026-08-16 | current session | `.github/workflows/book-pages.yml`, `backlog.md`, `gap_audit.md` |
| H-103 | Convert source-backed Helios book snippets into checked `mdbook test` samples, or mark non-runnable explanatory fragments as non-code while retaining runnable crate examples as the executable documentation surface. | [patch] | done 2026-10-29 | MuseCode | `docs/book/**`, `crates/*/examples/**`, `.github/workflows/book-pages.yml`, PM artifacts |
| H-103a | Add one self-contained executable Rust analytical oracle to the book and verify the mdBook test gate; broader text-fence conversion remains H-103. | [patch] | done | Codex | `docs/book/examples/compton_physics.md`, PM artifacts |
| H-118a | Ship PEP 561 typing metadata for the five-function `helios` PyO3 module: a typed stub, `py.typed`, package inclusion, and a missing-docs lint floor. | [patch] | in-progress | Codex | `crates/helios-python/**`, PM artifacts; milestone: M-interop. |
| H-120 | Restore the Atlas oversized-file ratchet by partitioning the replicated benchmark runner into cohesive schedule, checkout, and measurement modules without changing its schedule, budgets, process invocations, or verdict semantics. | [patch] | review | Codex `/root/fit` | `xtask/src/bench_replicated.rs`, `xtask/src/bench_replicated/**`, `backlog.md`; milestone: M-board. |
| H-121 | Repair the standalone provider lock graph exposed by the merged H-098 `--locked` CI gate: align Apollo and Hermes package revisions so the locked workspace compiles against one coherent API graph, then rerun the hosted lint and test jobs. | [patch] | in-progress | Codex `/root` | `Cargo.lock`, `backlog.md`, provider-graph evidence; milestone: M-board. |

## Sprint 1 — Foundation

| ID | Item | Class | Status | Owner | Scope |
|----|------|-------|--------|-------|-------|
| H-001 | Workspace skeleton + Foundation artifacts (README, ARCHITECTURE, PM files) | [arch] | done | claude-helios | `Cargo.toml`, root `*.md`, `.config/` |
| H-002 | `helios-quantities`: typed errors, physical constants, validating newtypes | [minor] | done | claude-helios | `crates/helios-quantities/**` |
| H-003 | `helios-math`: `Scalar` seam (= `eunomia::RealField`) + leto linear-algebra substrate re-export | [minor] | done | claude-helios | `crates/helios-math/**` |
| H-003b | Consume gaia `Aabb`/`Ray` in `helios-math` (re-export as Helios geometry). Blocked on gaia's leto-geometry migration landing on its default branch (G-11). | [minor] | blocked | — | `crates/helios-math/**` |
| H-004 | `helios-domain`: `VoxelGrid` (index↔world via leto `Isometry3`) + `Volume<T>` trilinear sampling over leto `Array3` | [minor] | done | claude-helios | `crates/helios-domain/**` |
| H-004b | `helios-domain::load_ct_slice` (feature `dicom`): single-slice DICOM CT/MVCT → HU `Volume` via `ritk-dicom` (parse + rescale-calibrated decode) + geometry (Rows/Columns/PixelSpacing/ImagePositionPatient). Validated by synthetic DICOM through the provider’s public parser. **Mandatory ritk integration now consumed.** | [minor] | done | claude-helios | `crates/helios-domain/**`, `crates/helios-quantities/**` |
| H-004c | `helios-domain::load_ct_series`: multi-slice DICOM **series** stacking → 3-D HU `Volume` (parse+decode each slice, validate identical in-plane geometry, sort by `ImagePositionPatient` z, derive uniform Δz). Shared `read_slice`/`scatter_slice` with `load_ct_slice`. Verified by a shuffled 3-slice synthetic round-trip + empty/non-uniform error paths. | [minor] | done | claude-helios | `crates/helios-domain/**` |
| H-004d | `helios-domain`: `CtVolume`/`MvctVolume` HU-semantic newtypes + `ImageOrientationPatient` → oriented grid pose (pairs with H-003d oriented `VoxelGrid`). The Helios consumer uses RITK’s provider-owned named tag; RITK PR #149 merged 2026-08-14 as ab46f9f12f25, an ancestor of the locked ritk rev 91ca0fd6dd0d. | [minor] | done | Codex | `crates/helios-domain/**`, `backlog.md`, `gap_audit.md`, `checklist.md` |
| H-005 | Superseded by H-020b's binary-MLC `LeafOpenTimeSinogram`/`MlcModel` and H-020k's gaia-backed `FieldAperture`/delivery collimation; roadmap reconciled and the formatter gate restored. | [patch] | done | Codex | `README.md`, `backlog.md`, `gap_audit.md`, `CHANGELOG.md`, `crates/helios-{math,solver}/src/**` |
| H-006 | ~~Shared `CARGO_TARGET_DIR`~~ — resolved: inherited from `repos/.cargo/config.toml` (shared `D:/atlas/target`) | [patch] | done | claude-helios | — |

## Sprint 2 — GPU foundation

| ID | Item | Class | Status | Owner | Scope |
|----|------|-------|--------|-------|-------|
| H-010 | `helios-gpu`: dispatch over `hephaestus_core::ComputeDevice` + hephaestus-wgpu. **Done** — `beam_transmission_into` (GPU `exp(-τ)` via NegOp+ExpOp) differentially validated vs CPU on a live adapter; `default_device`. | [minor] | done | claude-helios | `crates/helios-gpu/**` |
| H-010b | `helios-gpu`: GPU HU→μ kernel. **Done** — `GpuAttenuationMapper` authored over the hephaestus ADR-0004 kernel seam (`KernelInterface`+`KernelSource<Wgsl>`, runtime scale/offset params, fused `max(fma(scale,hu,offset),0)`); differentially validated vs the closed form and vs `helios-solver::attenuation_map` (9/9 helios-gpu tests on live adapter). No substrate fork needed — the blocking dependency (custom op seam) shipped upstream. The projector is `GpuProjector`, delivered under H-043b; the throughput bench rides existing benches. | [minor] | done | claude-seam | `crates/helios-gpu/**` |
| H-011 | `helios-physics`: photon attenuation relations — `LinearAttenuation`/`MassAttenuation`, Beer–Lambert, HVL, HU→density calibration | [minor] | done | claude-helios | `crates/helios-physics/**` |
| H-011b | `helios-physics`: NIST X-ray μ/ρ data tables (energy-indexed, per material) loaded into `MassAttenuation`. **Done** — dry-air, liquid-water, and cortical-bone values at 28 common 10 keV–20 MeV knots; bounded native-precision log-linear interpolation excludes their edge rows and makes no XCOM-output claim. | [minor] | done | Codex | `crates/helios-physics/**`, `backlog.md`, `CHECKLIST.md`, `gap_audit.md`, `CHANGELOG.md` |
| H-011d2 | `helios-physics`: Klein–Nishina Compton + Thomson cross-sections; `compton_mass_attenuation`/`electrons_per_gram` (μ/ρ derived from σ_KN, validated vs NIST water) | [minor] | done | claude-helios | `crates/helios-physics/**` |
| H-011d3 | `helios-physics`: KN differential cross-section + energy-transfer σ_tr (quadrature, self-validated vs closed-form total); `compton_mass_energy_transfer` kerma coefficient (validated vs NIST water μ_tr/ρ at 1 MeV) | [minor] | done | claude-helios | `crates/helios-physics/**` |
| H-055 | Decouple numeric/physics from geometry: `helios-math` `geometry` feature (default on); `helios-physics` builds without it. Keeps physics buildable during geometry-stack churn (G-14). | [arch] | done | claude-helios | `crates/helios-math/**`, `crates/helios-physics/**` |
| H-011c | `helios-solver::forward_project_ray`: ray-march optical depth ∫μ dl of a gaia `Ray` through a μ `Volume` (clip to grid `Aabb`, midpoint trilinear sampling). MVCT forward-projection / dose ray-trace core. | [minor] | done | claude-helios | `crates/helios-solver/**` |
| H-011d | `helios-solver::{cell_path, radiological_path}`: exact cell-constant radiological path (ADR 0019) beside the trilinear march. Split: oriented-grid march landed in `966e21b` (H-003d); parallel sinogram in `e7f6ab2` (H-030a); fan sinogram is H-021c. See [block](#H-011d). | [minor] | todo | — | `crates/helios-solver/**`; milestone: M-imaging. |
| H-012b | `helios-solver`: HU→μ attenuation-map engine (CPU reference; differential oracle for the GPU kernel) | [minor] | done | claude-helios | `crates/helios-solver/**` |
| H-013a | `helios-solver::primary_fluence_parallel_x`: primary-transport stage — Beer–Lambert attenuated fluence Ψ=Ψ₀·exp(−∫μ dl), +x parallel beam. Also fixed projector optical-depth units (mm→cm). | [minor] | done | claude-helios | `crates/helios-solver/**` |
| H-013b | `helios-solver`: dose = TERMA ⊛ kernel (collapsed-cone). `dose_convolution_x` + `exponential_deposition_kernel` — exact oracles (delta identity, normalized-kernel interior conservation, physical build-up). **Verified** (G-14 resolved). | [minor] | done | claude-helios | `crates/helios-solver/**` |
| H-003c | `helios-math` re-exports adapted to the new `leto::geometry` API (Point2/Point3/Vector3/UnitVector3) + gaia Aabb/Ray; `VoxelGrid` simplified to axis-aligned. Restored full-workspace build. | [minor] | done | claude-helios | `crates/helios-math/**`, `crates/helios-domain/**` |
| H-003d | Oriented `VoxelGrid` over the merged Leto `Isometry3` and checked `UnitQuaternion` rotation columns. The CPU projector/deposition clip in local index space; HDF5 persists rotation columns; GPU rejects unsupported poses before upload. DICOM parsing remains H-004d after RITK publishes its named orientation tag. | [minor] | done | Codex | `crates/helios-{domain,math,solver,gpu}/**`, workspace release metadata |

## Sprint 3 — Delivery

| ID | Item | Class | Status | Owner | Scope |
|----|------|-------|--------|-------|-------|
| H-020 | `helios-domain`: helical delivery kinematics (gantry rotation + couch velocity + pitch/time synchronization) — `HelicalDelivery<T>` | [minor] | done | claude-helios | `crates/helios-domain/**` |
| H-020b | `helios-domain`: binary-MLC `LeafOpenTimeSinogram` + `MlcModel` (leakage/transmission + tongue-and-groove effective fluence) | [minor] | done | claude-helios | `crates/helios-domain/**` |
| H-020c | `helios-simulation::simulate_helical_delivery`: integrated MLC + helical kinematics → time-ordered `DeliveryFrame` sequence (machine state + effective per-leaf fluence). | [minor] | done | claude-helios | `crates/helios-simulation/**` |
| H-020d | Per-leaf beamlet ray-trace: `helios-solver::deposit_ray_terma` (primary-energy terma deposition, exact `w·(1−e^{−τ})` conservation oracle) + `helios-simulation::accumulate_delivered_dose` (per-frame per-leaf beamlets → dose `Volume`). Closes the delivery→dose loop feeding DVH/gamma. | [major] | done | claude-helios | `crates/helios-solver/**`, `crates/helios-simulation/**`, `crates/helios-domain/**` |
| H-020e | Lateral scatter kernel: `helios-solver::scatter_superposition` — separable 3-D convolution of the delivered terma with normalized centred deposition kernels (`symmetric_deposition_kernel`), producing lateral penumbra + build-up. Identity-kernel differential vs the primary reference; interior energy conservation. | [major] | done | claude-helios | `crates/helios-solver/**`, `crates/helios-simulation/**` |
| H-020f | Divergent point-source fan: `BeamGeometry::{Parallel, PointSource}` seam in `accumulate_delivered_dose` — beamlets diverge from a focal spot (true TomoTherapy fan) instead of running parallel. Verified: reduces to parallel as SAD→∞; off-axis beamlet sweeps multiple detector rows (divergence). | [minor] | done | claude-helios | `crates/helios-simulation/**` |
| H-020g | Inverse-square fluence falloff along the divergent fan: `deposit_ray_terma_diverging` scales per-segment terma by `(SAD/r)²` from the focal spot; `BeamGeometry::PointSource` uses it. Verified: reduces to no-falloff as SAD→∞; steepens the entry/exit dose ratio. | [minor] | done | claude-helios | `crates/helios-solver/**`, `crates/helios-simulation/**` |
| H-020h | Anisotropic beam-aligned scatter: `forward_peaked_kernel` (asymmetric up/downstream ranges, Σ=1, zero-offset index returned) + `anisotropic_scatter_superposition` (forward-peaked along the beam axis, symmetric lateral) on a generalized `convolve_axis_at` (true convolution — the correlation/convolution direction bug was caught by the anisotropy oracle and fixed). Verified: exact reduction to the symmetric superposition for equal ranges, downstream > upstream from a point source, lateral symmetry, interior conservation, f32 + axis selectability. Poly-energetic spectra + rotated (per-gantry) cone axes + gaia per-leaf collimation remain (H-020i). | [minor] | done | claude-helios | `crates/helios-solver/**` |
| H-020i | Rotated (per-gantry-angle) anisotropic cone axes: `oriented_forward_scatter` (helios-solver) convolves the forward-peaked kernel along an **arbitrary** unit direction via trilinear gather (primitive `directional_convolve`), and `accumulate_delivered_dose_anisotropic` (helios-simulation, `CollapsedCone` config) scatters each frame's terma along that frame's gantry direction before summing — forward-peaked physics follows the rotating beam. Verified: axis-aligned reduction to `anisotropic_scatter_superposition`/`scatter_superposition`, oblique downstream>upstream + lateral symmetry, interior conservation, forward-peaking shifts the delivered-dose beam-axis centroid downstream, f32. Poly-energetic kernel spectra + per-leaf gaia collimation remain (H-020j). | [major] | done | claude-helios | `crates/helios-solver/**`, `crates/helios-simulation/**` |
| H-020j | Poly-energetic collapsed-cone kernel spectra: `poly_forward_peaked_kernel` (helios-solver, energy-fluence-weighted convex combination of monoenergetic `forward_peaked_kernel`s, `SpectralComponent`) + `CollapsedCone::poly_forward_peaked` (helios-simulation) — beam hardening reaches delivered dose. Verified: single-component reduction to monoenergetic (kernel 1e-15, delivered dose 1e-13), weight scale-invariance + Σ=1, harder spectrum → higher downstream/upstream ratio and downstream centroid shift, degenerate identity, f32. Per-leaf gaia MLC collimation remains (H-020k). | [minor] | done | claude-helios | `crates/helios-solver/**`, `crates/helios-simulation/**` |
| H-033c | End-to-end per-structure plan evaluation: integration test drives helical delivery → anisotropic dose → masked PTV/OAR DVH → gEUD/TCP/NTCP with clinical-plausibility oracles (target hotter than OAR, PTV TCP>0.5, OAR NTCP<0.5). Demonstrates H-033/H-033b over real delivered dose. | [minor] | done | claude-helios | `crates/helios-simulation/tests/**` |
| H-033b | `helios-analysis::Dvh`: per-structure outcome methods over one zero-copy sorted sample. H-076 later made the sample dimensionally typed and replaced the local response functions with direct Asclepius evaluation. | [minor] | done | claude-helios | `crates/helios-analysis/**` |
| H-033 | Initial Helios radiobiology laws and verification. Superseded by H-076, which deleted the duplicate equations after Asclepius became their Atlas owner. | [minor] | done | claude-helios | `crates/helios-analysis/**`, `crates/helios-planning/**` |
| H-031d | Generalized-EUD planning objective on the Coeus tape. H-076 retained the objective and replaced its local gEUD graph with `asclepius-coeus`; analytical-value and finite-difference-gradient tests remain the consumer oracle. | [minor] | done | claude-helios | `crates/helios-planning/**` |
| H-041c | End-to-end demonstration + coverage of the beam-following poly-energetic dose: `tomotherapy_workflow` example upgraded to `accumulate_delivered_dose_anisotropic` + `CollapsedCone::poly_forward_peaked` (dose render inspected — centrally-concentrated, smooth penumbra); integration test `beam_following_poly_energetic_dose_end_to_end` (non-negativity, energy conservation dose≤terma & >85% retained, positive DVH, 3%/2 mm gamma against a 2%-low comparison field — peak γ = 2/3 exactly, 100% pass — plus a 6%-low negative control asserted to fail). | [minor] | done | claude-helios | `crates/helios-simulation/{examples,tests}/**` |
| H-020k | Collimator field aperture over gaia `Aabb`: `helios-domain::FieldAperture` (jaw-shaped open field + geometric edge penumbra via box SDF; `contains` delegates to `Aabb::contains_point`) + `helios-simulation::collimate_frames` (scales per-leaf fluence by aperture transmission at the leaf collimator coordinate). Verified: transmission oracles (centre/edge/penumbra/monotone/f32/typed errors) + field-shaping consumer (narrow aperture blocks edge leaves, 50% on the edge, machine state preserved, never increases fluence). Consumes gaia geometry. | [minor] | done | claude-helios | `crates/helios-domain/**`, `crates/helios-simulation/**` |
| H-021 | `helios-simulation::simulate_helical_sinogram`: time-dependent helical MVCT acquisition — gantry rotation + couch translation drive the forward projector per projection (helix). CPU reference; moirai orchestration = H-021b. | [minor] | done | claude-helios | `crates/helios-simulation/**` |
| H-021b | `helios-simulation::simulate_helical_sinogram`: moirai-parallel per-projection dispatch via `map_collect_index_with::<Adaptive>` — the mandated moirai orchestration seam. Index-ordered collect → identical to sequential (verified deterministic at 256 projections). Peer `mnemosyne-arena` breakage that blocked it last cycle is resolved; full workspace green. Fan/cone detector rows + motion remain. | [minor] | done | claude-helios | `crates/helios-simulation/**` |
| H-021c | Fan-beam detector-row sinogram: one point source per projection angle, many detector rays (the H-021b remainder; split from H-011d). See [block](#H-021c). | [minor] | todo | — | `crates/helios-imaging/**`; milestone: M-imaging. |
| H-047 | `helios-analysis::{spherical_mask, box_mask}`: geometric ROI mask predicates (sphere/box over a `VoxelGrid`) feeding `Dvh::from_volume_masked` — per-structure DVH on analytic ROIs. Verified: radius/box selection, masked-DVH mean, f32. | [minor] | done | claude-helios | `crates/helios-analysis/**` |
| H-048 | Performance/consolidation pass: `Volume::as_slice` zero-copy accessor (layout contract documented); `scatter::convolve_axis` rewritten to strided slice iteration — **8.3×/7.4× speedup at 32³/64³, bitwise-identical** (criterion baseline in `validation_reports/2026-07-02-…`); `save_volume_hdf5` field serialization via the slice view; `MM_PER_CM` consolidated from 5 duplicate consts to one SSOT in `helios-quantities::constants`. | [patch] | done | claude-helios | `crates/helios-{core,domain,solver,imaging}/**` |
| H-046 | `helios-domain::{save_volume_hdf5, load_volume_hdf5}` (feature `storage`): consus HDF5 archive of a `Volume` (data + grid geometry) — **mandated consus component consumed** (consus-core/hdf5/io, pure Rust, `[patch]`ed to local checkout). Verified: bitwise f64 round-trip, standard-HDF5 signature, f32 exactness through the f64 archive, missing/garbage error paths. Adds `HeliosError::Storage`. | [minor] | done | claude-helios | `crates/helios-domain/**`, `crates/helios-quantities/**`, `Cargo.toml` |
| H-022 | Superseded by delivered H-020b: binary-MLC leakage/transmission/tongue-and-groove effective fluence lives in `LeafOpenTimeSinogram`/`MlcModel`; no duplicate model remains. | [minor] | done | Codex | `crates/helios-domain/src/mlc.rs` |

## Sprint 4 — Planning & imaging

| ID | Item | Class | Status | Owner | Scope |
|----|------|-------|--------|-------|-------|
| H-030a | `helios-imaging::parallel_beam_radon` + `Sinogram`: MVCT forward projection (parallel-beam Radon). Validated vs analytical disk sinogram. | [minor] | done | claude-helios | `crates/helios-imaging/**` |
| H-030 | `helios-imaging::filtered_back_projection`: MVCT reconstruction (Ram-Lak FBP). Round-trip recovers disk μ (centre within 15%, background ~0). | [minor] | done | claude-helios | `crates/helios-imaging/**` |
| H-030c | `helios-imaging::sirt_reconstruction`: SIRT iterative reconstruction (normalized `x ← max(0, x + λ C⁻¹ Aᵀ R⁻¹(b − Ax))`) — robust to noise/sparse-angle where FBP streaks. Shared `back_project_rows` extracted (FBP + SIRT, no duplication). Verified: converges to its forward model (interior mean within 15% of μ₀), monotone error decrease, zero→zero, f32. | [minor] | done | claude-helios | `crates/helios-imaging/**` |
| H-045 | `helios-simulation::frame_portal_fluence`: portal (EPID) exit dosimetry — per-leaf transmitted fluence `Ψ_leaf·exp(−τ_leaf)` for a delivery frame (delivery-verification image). Shares the `beamlet_ray`/`gantry_basis` geometry with dose accumulation. Verified: full transmission at μ=0, Beer–Lambert attenuation, closed-leaf 0, darkening with μ, f32. | [minor] | done | claude-helios | `crates/helios-simulation/**` |
| H-030b | `helios-imaging`: OS-SEM/MLEM statistical reconstruction + IGRT registration workflows (via ritk). *(noise/contrast = H-033/b; SIRT = H-030c; registration = H-044/b; portal dosimetry = H-045 — all done.)* | [major] | todo | — | `crates/helios-imaging/**` |
| H-031 | `helios-planning::optimize_beam_weights`: projected-gradient inverse planning (½‖Ax−d‖², x≥0) + `DoseInfluence`. Convex-convergence oracles. | [minor] | done | claude-helios | `crates/helios-planning/**` |
| H-031b | coeus-autodiff gradient backend. **Designed + root-caused this cycle:** module written (`objective_gradient_autodiff`: Var/matmul/sub/mul/sum tape, ½-scaled grad, differential test vs the exact hand gradient; parked in session scratchpad `autodiff.rs.parked`), coeus `[patch]` block + `DoseInfluence::rows()` landed. **Unblocked apollo-side:** stripped the vestigial `leto/ndarray-compat` workspace request that broke leto-ops downstream via feature unification (apollo commit f1ddf7a). **Concrete blocker:** peer WIP in `moirai-core` (staged `dtype/` deletion + `mod security` with no `security.rs`) does not compile; coeus-autograd → MoiraiBackend pulls it. **RE-LANDED + VERIFIED** once the peer committed moirai-core green (2451715): `objective_gradient_autodiff` (feature `autodiff`) — coeus tape gradient matches the exact hand gradient within 1e-12, zero at the least-squares optimum, typed shape errors. **coeus consumed — all mandated Atlas components now in use** (apollo transitively via coeus-autograd). | [major] | done | claude-helios | `crates/helios-planning/**`, `Cargo.toml` |
| H-031c | `helios-planning::{DvhPenalty, dvh_objective_gradient_autodiff, optimize_beam_weights_dvh}` (feature `autodiff`): non-quadratic one-sided DVH-penalty objective `w_u·Σrelu(floor−Ax)² + w_o·Σrelu(Ax−ceiling)²` with coeus tape gradient + projected GD. Verified: tape grad == hand sub-gradient (1e-12), zero inside the band, optimizer selects the OAR-sparing beamlet (target ≥ floor, OAR ≤ ceiling). The capability coeus was mandated for. | [minor] | done | claude-helios | `crates/helios-planning/**` |
| H-032 | `helios-analysis`: DVH (cumulative, Dx/Vx/mean) + 3D gamma index (Low, global norm) + pass rate | [minor] | done | claude-helios | `crates/helios-analysis/**` |
| H-032b | `helios-analysis::Dvh::from_volume_masked`: structure-masked (per-PTV/OAR) DVH via a voxel-mask predicate; `from_volume` consolidated as the unmasked case. Verified: target/OAR masks yield distinct means, single-voxel point DVH. | [minor] | done | claude-helios | `crates/helios-analysis/**` |
| H-032c | `helios-analysis::gamma_index_3d_local`: local-normalization gamma (`ΔD = criterion·D_r`) + low-dose cutoff (excludes points below threshold); shares one impl with the global variant. Verified: equals global for uniform dose, stricter in low-dose, cutoff exclusion. | [minor] | done | claude-helios | `crates/helios-analysis/**` |
| H-032d | `helios-analysis`: RT-struct ROI rasterization → DVH mask (via `ritk`), feeding `Dvh::from_volume_masked`; portal dosimetry | [minor] | todo | — | `crates/helios-analysis/**` |
| H-032e | `helios-analysis::Dvh::homogeneity_index`: ICRU-83 `HI = (D₂−D₉₈)/D₅₀` target plan-quality metric. Verified: 0 uniform, 1.92 ramp, zero-guarded. | [minor] | done | claude-helios | `crates/helios-analysis/**` |
| H-060 | Coverage % (G-17): **conclusively CI-only on this host.** `lld` unblocks the instrumented *link*; but source/region attribution is empty on `x86_64-pc-windows-gnu` for BOTH `cargo llvm-cov` (0 regions) and `grcov 0.10.5` (NaN%) from the same 145 profraw — a toolchain limitation. Obtain the % on `x86_64-pc-windows-msvc` or a Linux CI container. | [patch] | todo (CI) | — | CI/tooling |
| H-033 | `helios-analysis::image_quality`: MVCT quality metrics — reconstruction accuracy (`volume_rmse`, `volume_relative_l2_error`), noise (`roi_statistics` std), contrast (`michelson_contrast`) + CNR (`contrast_to_noise_ratio`). End-to-end recon-accuracy/contrast test in `helios-imaging` (FBP disk → metrics). | [minor] | done | claude-helios | `crates/helios-analysis/**`, `crates/helios-imaging/**` |
| H-033b | `helios-imaging::add_quantum_noise` — deterministic seeded MVCT quantum-noise model (`N=N₀e^{−τ}`, Poisson≈Gaussian draw, `τ'=−ln(N'/N₀)`) using Tyche's counter-addressed `StandardNormal` provider + `Sinogram::from_readings`/`map_readings`. Validated: pinned seed vector, `Var(τ')≈e^{τ}/N₀` vs analytical photon statistics, noise↑ with attenuation, high-flux→clean, determinism; end-to-end noisy-recon std↑ and flux-scaling. | [minor] | done | Codex | `crates/helios-imaging/**` |

## Sprint 5 — End-to-end

| ID | Item | Class | Status | Owner | Scope |
|----|------|-------|--------|-------|-------|
| H-040 | `helios-python`: thin PyO3 API (`import helios`) over physics/planning; abi3-py39 wheel (maturin); 13 value-semantic pytest equivalence tests. **Completes the 11-crate roster.** | [minor] | done | claude-helios | `crates/helios-python/**` |
| H-040b | `helios-python`: expose Volume / attenuation_map / forward_project_ray / filtered_back_projection via numpy zero-copy (`numpy`/`PyArray`); needs the geometry feature + array-buffer protocol | [minor] | todo | — | `crates/helios-python/**` |
| H-041 | End-to-end workflow validation: one integration test (`helios-simulation/tests/end_to_end.rs`) where a shared μ drives both the imaging branch (Radon→FBP→registration) and the therapy branch (helical MLC delivery→divergent-fan dose→scatter→DVH/gamma). Oracles are analytical: the gamma runs against a uniformly scaled comparison field whose peak gamma and pass rate are derived in closed form, with a 6%-low negative control that must fail (a dose-against-itself gamma is 100% by construction and validates nothing). | [minor] | done | claude-helios | `crates/helios-simulation/tests/**` |
| H-041b | Runnable example `helios-simulation/examples/tomotherapy_workflow.rs`: CT→μ→(Radon/FBP recon) + (helical MLC delivery→divergent-fan dose→scatter)→DVH/gamma, rendering `ct/mu/recon/dose.png` (Output & visual verification — inspected: phantom, FBP recovery, central rotational dose falloff). Prints recon μ +0.1% and the 3%/2 mm pass rate against a 2%-low comparison field alongside its 6%-low negative control (the example previously reported a dose-against-itself gamma, which is 100% by construction). | [minor] | done | claude-helios | `crates/helios-simulation/examples/**` |
| H-041c | Extend the example to consume a real DICOM series (`load_ct_series`, feature `dicom`) and expose it from Python (`helios-python`); commit a golden-image snapshot with a derived tolerance | [minor] | todo | — | `crates/helios-simulation/**`, `crates/helios-python/**` |
| H-044 | `helios-imaging::register_translation`: IGRT rigid whole-voxel translation registration (setup-error / couch-shift estimate, mean-SSD over overlap, exhaustive search). Verified: recovers a known applied shift exactly (±, zero), f32. | [minor] | done | claude-helios | `crates/helios-imaging/**` |
| H-044b | `helios-imaging::register_translation_ncc`: normalized-cross-correlation registration (robust on low-texture images — rejects zero-variance overlaps that make SSD ambiguous). Verified: recovers a known shift on the flat-background spike phantom where SSD is ambiguous, and on a textured phantom; f32. | [minor] | done | claude-helios | `crates/helios-imaging/**` |
| H-044c | `helios-imaging`: sub-voxel (interpolated-peak) translation refinement + rotation; deformable / mutual-information registration via `ritk-registration` (heavier burn build) | [major] | todo | — | `crates/helios-imaging/**` |
| H-042 | Validation report: gamma/DVH vs reference; MVCT image metrics | [minor] | todo | — | `validation_reports/**` |
| H-043 | Performance: GPU-vs-CPU scaling study — criterion benchmark of `beam_transmission_into` across sizes (`helios-gpu/benches/transmission_throughput.rs`) + quantitative report. Finding: the isolated transmission kernel is transfer-bound; GPU does not beat CPU at any tested size (RTX 5080 vs Core Ultra 9 285K). | [minor] | done | claude-helios | `crates/helios-gpu/benches/**`, `validation_reports/**` |
| H-043b | Performance: on-device pipeline. **Step 1 done** — upstreamed hephaestus `ExpNegOp` (fused `exp(−x)`, one dispatch, no intermediate buffer; hephaestus commit 669a9b3) and consumed it in `beam_transmission_into`: GPU +30% at 4M (373→485 Melem/s) but still transfer-bound at 0.66–0.73× CPU (report addendum). **Step 2 done — RESOLVED:** upstreamed hephaestus `ray_line_integrals` (volume ray-integral kernel, commits 792ccc3/9354260, 4 live-GPU oracles) and consumed it as `helios_gpu::GpuProjector` (μ resident on device, batched sinogram projection). Measured: **171×/371× vs single-thread CPU** at 90×128 / 360×256 sinograms on a 128³ volume (report `2026-07-02-gpu-projection-throughput.md`); per-ray differential vs `forward_project_ray` within 1e-3. | [major] | done | claude-helios | `crates/helios-gpu/**`, `crates/helios-solver/**` |

## Gap-audit slice — 2026-08-20 (owner: atlas-gap-audit)

Items filed by the read-only scope-vs-delivery audit recorded under
[`gap_audit.md`](gap_audit.md) "Finding 2026-08-20". All are `todo` and
unclaimed; none re-states or re-statuses another owner's item. IDs start at
H-110 because H-101 and H-086 are each duplicated on the board above (see
H-117).

| ID | Item | Class | Status | Owner | Scope |
|----|------|-------|--------|-------|-------|
| H-110 | Re-ground the book's factual claims against the tree and prevent recurrence. | [patch] | todo | — | `docs/book/**`, `xtask/src/check_figures.rs`; milestone: M-book. |
| H-111 | Make the mdBook sample gate non-vacuous. | [patch] | todo | — | `docs/book/**`, `.github/workflows/{ci,book-pages}.yml`; milestone: M-book. |
| H-112 | Establish a reference-engine or published-benchmark dose validation tier (G-16 closure path). | [major] | todo | — | `crates/helios-{solver,simulation,analysis}/**`, `validation_reports/**`; milestone: M-dose-engine. |
| H-113 | Resolve the declared-but-unconsumed Atlas provider set. Both Helios-local substitutions are resolved: the `apollo-fft` half (the FBP ramp filter now transforms in the frequency domain) and the `ritk-registration` half (IGRT translation registration now delegates to the provider). | [arch] [minor] | in-progress | — | `Cargo.toml`, `crates/helios-imaging/**`; milestone: M-imaging. |
| H-114 | Wire inverse planning to the dose engine: a `DoseInfluence` producer. | [minor] | todo | — | `crates/helios-{planning,simulation,solver}/**`; milestone: M-dose-engine. |
| H-115 | DICOM-RT object I/O and contour-based structure sets. | [minor] | todo | — | `crates/helios-domain/**`, `crates/helios-analysis/src/roi.rs`; milestone: M-interop. |
| H-116 | Reconcile the book figure tree with the 25-chapter SUMMARY. | [patch] | todo | — | `docs/book/figures/**`, `xtask/src/{prebook,check_figures}.rs`; milestone: M-book. |
| H-117 | Board and record hygiene: stale statuses, duplicate IDs, ADR numbering hole. | [patch] | todo | — | `backlog.md`, `CHANGELOG.md`, `docs/adr/**`, root `*.md`; milestone: M-board. |
| H-118 | Per-crate READMEs and a typed Python surface. | [patch] | todo | — | `crates/*/README.md`, `crates/helios-python/**`; milestone: M-interop. |

### H-110 — book factual re-grounding [patch]

- **Outcome:** every factual claim in `docs/book/` resolves against the tree at
  the same revision.
- **Scope:** the remaining chapters not corrected by the audit pass; a
  chapter-body figure/API reference check in `xtask`. **Non-goals:** rewriting
  pedagogy, adding chapters, changing any Rust source.
- **Acceptance oracle:** for each chapter, every named crate, module, function,
  type, and file path resolves in the tree; a scripted check over chapter bodies
  reports zero unresolved `crates/...` paths and zero references to absent
  items, and fails non-zero on a seeded false path.
- **Dependencies:** none. Overlaps H-111 (the gate that should have caught
  these) and H-116 (chapter-body scanning).
- **Already corrected by the audit pass, for context, not re-work:**
  `docs/book/memory.md` claimed a mnemosyne arena integration that has zero
  occurrences in the source; `docs/book/validation_phantoms.md` attributed
  oracle generators to `helios-analysis`, which exports only evaluation
  metrics; `docs/book/validation_regression.md` cited
  `helios-imaging/tests/radon_oracle.rs`, a file that does not exist (the crate
  has no `tests/` directory); `docs/book/validation_clinical.md` cited
  `MassAttenuation::water()`, which has zero occurrences, and framed TG-119 and
  TRS-398 as compliance rather than unimplemented targets.
- **Risk:** docs-only, reversible.

### H-111 — non-vacuous mdBook sample gate [patch]

- **Outcome:** `mdbook test docs/book` can fail on a broken sample.
- **Scope:** convert the illustrative `text` fences that are genuinely Rust into
  compiled ```rust doctests (hidden `# ` setup lines where needed), or delete
  the ones that no longer describe the API. **Non-goals:** adding new examples
  under `crates/*/examples`, changing library code to suit a snippet.
- **Acceptance oracle:** `mdbook test docs/book` reports a non-zero number of
  executed tests and fails when a sample is deliberately broken; the CI step and
  the Pages caller's `mdbook-test: true` then carry real evidence.
- **Evidence of the defect:** the book has 0 ```rust fences (73 bare, 69
  `text`, 4 `bash`), while `.github/workflows/ci.yml:65-66` and
  `.github/workflows/book-pages.yml:42` both run the gate.
- **Dependencies:** H-110 (fix the claims before compiling them). Supersedes
  the stale H-103, whose stated remedy already landed.
- **Risk:** docs and CI only.

### H-112 — reference-engine dose validation tier [major]

- **Outcome:** delivered dose carries an evidence tier above analytical
  self-consistency, or the absence is a recorded, bounded decision with the
  exact blocker.
- **Scope:** a reproducible comparison of the superposition engine against an
  independent oracle — published broad-beam central-axis depth-dose and
  off-axis profile data for a stated beam quality, or a Monte-Carlo transport
  reference — with tolerances derived from the reference's own stated
  uncertainty, not fitted to the result. **Non-goals:** claiming clinical
  validation of any kind; acquiring licensed patient data; loosening any
  existing analytical tolerance.
- **Acceptance oracle:** a committed test or bounded example reproduces the
  published curve within the derived bound and fails when the engine is
  perturbed by more than that bound; the report under `validation_reports/`
  names the reference, its section or table, and the derivation of the
  tolerance. Where the reference engine cannot run in this environment, the
  item closes as a recorded blocker naming what is missing — never as a
  fabricated pass.
- **Dependencies:** G-16 in `gap_audit.md`; a licensed dataset and an external
  MC engine are explicitly out of environment reach today, which is why the
  first increment should be published tabulated data rather than a live engine.
- **Safety note:** this closes a *simulation* evidence gap. It does not and
  must not be described as clinical or dosimetric commissioning.
- **Risk:** additive tests and reports; no production behaviour change.

### H-113 — declared-but-unconsumed Atlas providers [arch] [minor]

- **Outcome:** every entry in `[workspace.dependencies]` is either consumed by a
  member or removed, and no Helios-local implementation stands in for a provider
  that owns the capability.
- **Scope:** `ritk-core`, `ritk-io`, `ritk-registration`, `apollo` (`apollo-fft`),
  `hermes-simd`, `mnemosyne-core`, `consus-compression`. Decide per entry:
  adopt at the member that needs it, or delete the SSOT declaration.
  Substitution cases to adjudicate first, both now closed:
  `crates/helios-imaging/src/registration.rs` hand-rolled exhaustive SSD/NCC
  registration beside an unconsumed `ritk-registration` — the search is delegated
  to the provider and the typed error re-exported;
  `crates/helios-imaging/src/fbp.rs` convolved a spatial-domain Ram-Lak ramp
  beside an unconsumed `apollo-fft` — resolved in PR #114.
  **Non-goals:** adopting a provider whose capability Helios does not need;
  a wholesale imaging rewrite in one item.
- **Acceptance oracle:** a scripted check reports zero workspace dependency
  entries with no member consumer; each removal or adoption carries the reason
  in the commit or an ADR. FBP adoption additionally keeps the existing
  reconstruction accuracy assertions green and shows the FFT path matches the
  direct path within a derived bound.
- **Dependencies:** upstream ownership — a capability gap in `ritk-registration`
  or `apollo-fft` is closed upstream, not worked around here.
- **Risk:** `[arch]` because it moves ownership of two imaging capabilities.
- **Progress 2026-09-24 — the `apollo-fft` substitution is resolved.** The FBP
  ramp filter moved to `crates/helios-imaging/src/ramp.rs`, where the Ram-Lak
  convolution runs as a zero-padded linear transform through `apollo-fft`; the
  pad length (`N ≥ 3·n_off − 2`) is the exact length of the linear convolution,
  so no sample is touched by circular wrap-around and the transform path
  reproduces the spatial form rather than approximating it. The spatial
  convolution is retained as the reference the transform path is differentially
  tested against, and `filtered_back_projection`'s signature is unchanged (the
  filter runs in `f64` internally, so no bound widens at the public seam). A new
  `ramp_filter` bench target measures both paths per detector width and is
  registered in the shared `BENCHMARK_TARGETS` list. Remaining scope:
  `ritk-core`, `ritk-io`, `ritk-registration`, `hermes-simd`, `mnemosyne-core`,
  `consus-compression`.
- **Progress 2026-09-24 — the `ritk-registration` substitution is resolved.**
  `crates/helios-imaging/src/registration.rs` delegates the exhaustive
  integer-voxel search to `ritk-registration::classical::translation`
  (`MeanSquaredDifference` / `NormalizedCrossCorrelation`) over
  `Volume::as_slice()`, and re-exports the kernel's typed error; the two entry
  points now return `Result<[isize; 3], TranslationRegistrationError>` rather
  than a bare displacement, so a volume that cannot be scored is reported
  instead of silently yielding `[0, 0, 0]`. The sign convention, axis order,
  tie-breaking and metric definitions are unchanged, so the four exact-recovery
  oracles hold verbatim; three tests pin the delegated error surface. The
  adoption required the upstream manifest fix in ryancinsight/ritk#649, which
  drops four dependencies `ritk-registration`'s library never names and takes
  its library graph from 348 to 214 packages (−39%). Remaining scope:
  `ritk-core`, `ritk-io`, `hermes-simd`, `mnemosyne-core`, `consus-compression`.

### H-114 — DoseInfluence producer [minor]

- **Outcome:** the inverse-planning optimizer consumes a matrix produced by the
  Helios dose engine rather than only by callers.
- **Scope:** a beamlet-decomposition path that runs the existing terma plus
  superposition kernels per beamlet into a `DoseInfluence`, and an end-to-end
  test that optimizes weights against a dose the engine itself computed.
  **Non-goals:** leaf sequencing, VMAT, DAO, GPU acceleration of the
  decomposition.
- **Acceptance oracle:** value-semantic — for a known phantom and beamlet set,
  `A * x` reproduces the directly accumulated dose within a derived tolerance,
  and the optimized weights reduce the objective monotonically; the existing
  `dvh_optimization` example is rewired to the produced matrix.
- **Evidence of the gap:** `helios_planning::DoseInfluence::from_rows` has
  exactly two call sites, both outside the library
  (`crates/helios-planning/examples/dvh_optimization.rs:62`,
  `crates/helios-python/src/lib.rs:90`).
- **Dependencies:** none.
- **Risk:** additive; the optimizer contract is unchanged.

### H-115 — DICOM-RT objects and contour ROIs [minor]

- **Outcome:** structure sets, plans, and dose grids cross the DICOM boundary,
  so DVH and gamma can be evaluated over clinical contours rather than analytic
  masks only.
- **Scope:** `RTSTRUCT` contour import into an ROI mask, `RTDOSE` import/export
  over `Volume`, and `RTPLAN` beam geometry read — routed through `ritk-dicom`
  under the existing `dicom` feature. **Non-goals:** writing `RTPLAN`;
  supporting every SOP class; any claim of DICOM conformance.
- **Acceptance oracle:** a synthetic round-trip per object (build, write or
  read, reconstruct) recovers geometry and values exactly for integer data and
  within the stated rescale precision for scaled data; a contour-derived mask
  reproduces a known analytic region within one voxel.
- **Dependencies:** `ritk-dicom` capability — a missing tag or SOP class is
  closed upstream in ritk (upstream ownership), not parsed locally.
- **Risk:** feature-gated, additive.

### H-116 — book figure tree reconciliation [patch]

- **Outcome:** one figure numbering scheme, no orphan assets, and a gate that
  sees chapter bodies.
- **Scope:** delete or re-home the 12 unreferenced SVGs under
  `docs/book/figures/ch23`-`ch34` (a removed "Atlas migration" part); renumber
  `ch35`/`ch36`/`ch37` and their captions to chapters 23/24/25; extend
  `xtask/src/check_figures.rs` to scan chapter and example bodies, not only
  `SUMMARY.md` and `README.md`; reconcile `FIGURE_SPECS` (7 entries) with the 59
  committed chapter and appendix SVGs. **Non-goals:** redesigning the figures.
- **Acceptance oracle:** `cargo run -p xtask -- check-figures` reports zero
  orphan assets and zero orphan references across all book sources, and exits
  non-zero when a figure file is deleted without removing its reference.
- **Related decision to record:** `xtask/src/prebook.rs:12-15` declares the
  figure set `HandAuthored`. Data-bearing figures are required to be
  regenerated from the data by committed code; schematic diagrams are not.
  Split the two kinds in `FIGURE_SPECS` and state which rule each follows.
- **Dependencies:** none.
- **Risk:** docs and tooling only.

### H-117 — board and record hygiene [patch]

- **Outcome:** the board, CHANGELOG, ADR set, and repository root each state
  the current truth once.
- **Scope:**
  - H-003b is `blocked` on gaia's leto migration, but
    `crates/helios-math/src/lib.rs:76` already re-exports `gaia::{Aabb, Ray}`
    with a bridge test; `gap_audit.md` already calls G-11 effectively resolved.
    Re-status against the code.
  - H-103 is `todo` while its remedy landed and both workflows enable the gate;
    close it and let H-111 carry the real work. The `CHANGELOG.md` Unreleased
    entry stating the mdBook sample gate "remains disabled" contradicts
    `.github/workflows/ci.yml:65-66`.
  - Duplicate IDs: two different `H-101` rows and two `H-086` rows.
  - `docs/adr/` has no 0011; the record exists only on the unmerged commit
    `aa70fab`. Either land it or record the number as retired in the index.
  - Root carries `SPRINT_1.md` and `SPRINT_2.md`, duplicating the README sprint
    roadmap, plus the generated `parity_artefacts/INDEX.html`.
  **Non-goals:** re-statusing another owner's in-progress item; rewriting
  history.
- **Acceptance oracle:** no duplicate ID on the board; every `todo`/`blocked`
  row's blocker re-verified against the tree; the ADR index and `docs/adr/`
  agree; the repository root holds only the enumerable sanctioned set.
- **Dependencies:** none.
- **Risk:** PM artifacts only.

### H-118 — crate READMEs and a typed Python surface [patch]

- **Outcome:** each crate has a front page; the Python surface is typed.
- **Scope:** a README per member (10 of 11 are missing; only
  `crates/helios-python/README.md` exists), single-sourced against the
  crate-level `//!` overview so the two cannot drift; `py.typed` plus `.pyi`
  stubs for the 5 exported functions; `#![deny(missing_docs)]` on
  `crates/helios-python/src/lib.rs`, the one crate without it.
  **Non-goals:** the NumPy zero-copy surface, which stays H-040b.
- **Acceptance oracle:** `cargo package --list` shows a README for every
  publishable member; a regenerate-and-diff step proves README and crate docs
  agree; `mypy` resolves the `helios` module against the shipped stubs, and the
  wheel contains `py.typed`.
- **Dependencies:** none.
- **Risk:** docs and packaging metadata only.

## Projection specification slice — 2026-11-13

<a id="H-011d"></a>
### H-011d — exact cell-constant radiological path [minor]

- Status: todo; priority: feature; needs: none
- **Outcome:** voxel-exact `radiological_path` and per-cell `cell_path`
  lengths with values constant per cell, beside the unchanged trilinear
  `forward_project_ray` ([ADR 0019](docs/adr/0019-cell-constant-radiological-path.md)).
- **Scope:** a new `helios-solver` module. **Non-goals:** changing the march,
  `RayMarchPlan` or the GPU projector; Radon/SIRT/acquisition wiring.
- **Acceptance oracle:** ADR 0019 cases 1-8 in f32 and f64, under its derived
  bound: closed-form uniform, single-voxel and heterogeneous lengths; edge
  cases; pose invariance; trapezoid identity; nearest-cell march convergence.
- **Split:** oriented-grid march `966e21b` (H-003d); parallel sinogram
  `e7f6ab2` (H-030a); fan sinogram H-021c.
- **Next step:** claim; write oracle cases 1-3 before the traversal.

<a id="H-021c"></a>
### H-021c — fan-beam detector-row sinogram [minor]

- Status: todo; priority: feature; needs: none
- **Outcome:** a fan-beam sinogram `p(beta, gamma)` from a point source per
  gantry angle `beta`, one ray per detector angle `gamma` (H-021b remainder).
- **Scope:** `helios-imaging` beside `parallel_beam_radon`, with typed geometry
  (ADR 0016). **Non-goals:** cone-beam rows, couch motion, detector response.
- **Acceptance oracle:** each fan ray equals the `parallel_beam_radon` ray on
  the same line within the projector's roundoff bound (fan-to-parallel mapping
  derived in the item); a uniform box gives `mu * chord / 10`, with the chord
  computed by slab clipping.
- **Next step:** claim; derive the line mapping from `radon.rs`.

<a id="H-134"></a>
### H-134 — make two ROI tests discriminate in both precisions [patch]

- Status: todo; priority: verification; needs: none; basis: `84284a00e9e62b3e24ae4db6c1526c57dc034be4`; milestone: M-dose-engine
- **Outcome:** `overflowing_span_keeps_noise` fails under the anchor-not-halved mutant (wide branch `value * half - anchor`) through either of its two calls alone, and the adjacent-decimal test runs in f32 and f64 and fails in each when centering is removed, at offset 0.1.
- **Scope:** `crates/helios-analysis/tests/roi_translation.rs:260-274`. At the basis only the f32 call catches the mutant (pair `(-6q, 2q)`, `q = 2^125`: 1.7014117e38 where `4q` is 1.7014118e38); the f64 call (same pair, `q = 2^1021`) returns `4q` for the correct code and the mutant. Keep `(-6q, 2q)` for f32 and give f64 `(-7q, 3q)`: `5q` exactly unmutated, one ulp below mutated; f32 `(-7q, 3q)` gives `5q` for both, so the pair is a per-precision parameter, not one shared pair. `:69-80` is f32 only; its f64 analogue is bits `0x3fb999999999999a` and `...9b` (step `2^-56`), expected std `2^-57` = `0x3c60000000000000`; with the non-wide anchor (`:76`) replaced by zero, f64 gives `0x3c621a1851ff630b` and f32 `0x3190d0c3` at offset 0.1, and the expected bits at offset 0, so offset 0.1 must stay in both instances.
- **Acceptance oracle:** with `value * half - anchor` at `image_quality.rs:80`, `cargo nextest run -p helios-analysis -E 'test(overflowing_span_keeps_noise)'` fails with the f32 call removed and fails with the f64 call removed, and passes with the mutant absent; with `lower + span * half` at `:76` replaced by `zero`, `cargo nextest run -p helios-analysis -E 'test(adjacent_decimal)'` fails with the f32 instance removed and fails with the f64 instance removed, and passes unmutated. At the basis the f32-removed runs pass (the f64 call and instance do not discriminate or do not exist).
- **Next step:** claim; take `(-7q, 3q)` for f64 only, make the adjacent-decimal body generic over `ShippedScalar`, run the four mutated runs.

<a id="H-132"></a>
### H-132 — reject an invalid ray-march step before it sets the sample count [major]

- Status: todo; priority: correctness; needs: none; basis: `b226d6eaa445eba5322b2db487bfeda85a4469ca`; milestone: M-imaging
- **Outcome:** `forward_project_ray`, `parallel_beam_radon`, `deposit_ray_terma` and `deposit_ray_terma_diverging` reject a step that is not finite and strictly positive, or whose sample count is not representable as `usize`, through a typed error or a validated-step type; none marches a count the caller did not ask for. Every option changes a public signature (`forward_project_ray` returns `Option<T>`, `parallel_beam_radon` returns `Sinogram<T>`), so it needs an ADR and a migration note, and its count bound must not exceed the range over which `T::from_count` is exact (n <= 2^24 for f32, 2^53 for f64).
- **Scope:** `crates/helios-solver/src/projector.rs:46` computes `steps` as `ceil(length * step_mm.recip())` through a saturating `as usize`. By Rust's float-to-integer cast rules (NaN to 0, above `usize::MAX` to `usize::MAX`), step 0.0 and any step whose count exceeds `usize::MAX` give `usize::MAX` samples at `for i in 0..plan.steps()` (:162), an unbounded march, while -0.0, a negative step and NaN give one sample, a silent midpoint result. The FAIL-1 judge of helios#228 reproduced step 0.0, 1e-300, -0.0, -0.5 and NaN by compiling the :46 expression alone (rustc 1.97.0, length 20 mm). No entry point checks the step: `forward_project_ray` (:156), `parallel_beam_radon` (`radon.rs:105-127`), `deposition.rs:131` behind both deposit functions. Callers: `helios-simulation` (`acquisition.rs:128`, `portal.rs:55`, `dose_accumulation.rs:145-147`), `helios-gpu` (`projection.rs:213`, `benches/projection_throughput.rs:81`).
- **Acceptance oracle:** one value-semantic test per entry point and per step in {0.0, -0.0, -0.5, NaN, a subnormal, a step whose count exceeds `usize::MAX`}, in f32 and f64, each asserting the error variant with `matches!` (or the validated type's constructor error) and returning without marching; the existing projector, radon and deposition tests keep their expected values, with call sites adapted to the new signature. At the basis no such test can pass: `git grep -n -i -E 'invalid_?step|ValidatedStep|StepError' -- crates` prints nothing (positive control: `git grep -n 'InvalidValue' -- crates/helios-solver` prints `deposition.rs:480`).
- **Next step:** claim; draft the ADR choosing the typed error or the validated step type, read `helios-gpu/src/projection.rs:78-108` for the same step contract, then write the tests first.

<a id="H-130"></a>
### H-130 — remove the remaining bare conversions from the march plan [patch]

- Status: todo; priority: tightening; needs: H-132; basis: `eea6e3f775992f80059a645c079c340a9714ccb8`; milestone: M-imaging
- **Outcome:** `RayMarchPlan` converts counts and literals only through typed provider conversions: no `as`, no round trip through `f64`, and no literal converted on every call (`step_cm` runs once per ray and `midpoint_t` once per sample; the two constants are plan fields set in `from_interval`, or `Scalar` constants). The step validation belongs to H-132; this item is the only owner of the replacement at :46, after that validation, with `usize::try_from_rounded(x.ceil())` (eunomia 0.12.1 `IntegerTarget`, already locked).
- **Scope:** `crates/helios-solver/src/projector.rs`: :46 `.to_f64() as usize` (a float-to-count saturating cast through `f64`; `try_from_rounded` rounds ties to even and returns `NotANumber`, `Infinite` or `OutOfRange` (below 0 after rounding, or at or above 2^64), and `-0.0` gives `Ok(0)`; that error is the representability check H-132 requires, so it propagates into H-132's rejection and is never defaulted), :64 `from_f64(MM_PER_CM)`, :71 `from_f64(0.5)`, and the test cast at :229 `idx[0] as f64`.
- **Acceptance oracle:** deciding: no conversion helper lives outside eunomia; `step_cm` and `midpoint_t` convert no literal; the representability check at :46 is `try_from_rounded`'s error (one check, not two) and H-132's step table (0.0, -0.0, -0.5, NaN, a subnormal, a count above `usize::MAX`) passes unchanged, so a fallback (`unwrap_or(0).max(1)` gives a one-sample plan for step 1e-300 and `unwrap_or(usize::MAX)` an unbounded march) fails its subnormal and overflow rows when H-132 bounds the count after the conversion, and the one-check clause rejects it otherwise; `RayMarchPlan::from_interval(0, 16, 5).steps()` is 4 in f32 and f64 (16 × 0.2 = 3.2, `ceil` gives 4, rounding gives 3 and a 5.33 mm step longer than the 5 mm asked, against the documented `ceil(length / step_mm)` at :28-29), so a dropped `.ceil()` fails; no numeric `as` cast or `.to_f(32|64)()` remains in `projector.rs`: `git grep -n -E ' as (u8|u16|u32|u64|u128|usize|i8|i16|i32|i64|i128|isize|f32|f64)([^a-z0-9_]|$)|\.to_f(32|64)\(\)' -- crates/helios-solver/src/projector.rs` prints nothing (:46 and :229 at the basis, the second a test cast); `cargo nextest run -p helios-solver -E 'test(projector)'` passes in f32 and f64 unchanged. Form checks: `git grep -n -E '::from_(rounded|floor|truncated)\(' -- crates/helios-solver/src/projector.rs` prints nothing (the saturating siblings in the same trait: `usize::from_rounded(x.ceil())` sends NaN to 0 and `+inf` to `usize::MAX`, as the cast does; nothing at the basis either); `git grep -n 'try_from_rounded(' -- crates/helios-solver/src/projector.rs | grep -v 'ceil()'` prints nothing (without `.ceil()` it rounds 2.3 to 2; it also flags a correct call that rustfmt splits across lines, so the `from_interval(0, 16, 5)` row decides); `awk '/fn (step_cm|midpoint_t)\(/{p=1} p&&/from_(f32|f64|integer)\(|from_count(_reciprocal)?\([0-9]/{print FNR": "$0} p&&/^    }$/{p=0}' crates/helios-solver/src/projector.rs` prints nothing (:64 and :71 at the basis; it prints both for `T::from_count_reciprocal(2)` and `T::from_count(10).recip()`, which the scan on the next line passes); `git grep -n -E 'from_f(32|64)\(|from_integer\(' -- crates/helios-solver/src/projector.rs` prints nothing (:64 and :71 at the basis; it does not stop at `cfg(test)`).
- **Next step:** claim after H-132 merges; replace :46 with `usize::try_from_rounded(..ceil())` inside H-132's check; hold the `1/10` and `1/2` constants as plan fields set in `from_interval`, or take them from `Scalar` constants.

<a id="H-131"></a>
### H-131 — convert the grid index extent once, not per ray [patch]

- Status: todo; priority: tightening; needs: none; basis: `b226d6eaa445eba5322b2db487bfeda85a4469ca`; milestone: M-imaging
- **Outcome:** the grid-invariant extents `nx - 1`, `ny - 1`, `nz - 1` reach `ray_grid_interval` as `T` converted once at `VoxelGrid` construction, not once per ray across a sinogram.
- **Scope:** `crates/helios-solver/src/projector.rs:109-111`, `crates/helios-domain/src/grid.rs`. The placement predates helios#226; its cost was not measured.
- **Acceptance oracle:** `git grep -n -E 'from_count\((nx|ny|nz) - 1\)' -- crates/helios-solver/src/projector.rs` prints nothing (:109-111 at the basis), and the PR attaches a profile of one parallel-beam sinogram before and after.
- **Next step:** claim; profile the sinogram on the basis first, then move the conversion.

<a id="H-135"></a>
### H-135 — remove the literal and `as` conversions from `image_quality.rs`, `roi.rs` and the ROI test [patch]

- Status: todo; priority: tightening; needs: none; basis: `eea6e3f775992f80059a645c079c340a9714ccb8`; milestone: M-dose-engine
- **Outcome:** in `crates/helios-analysis/src` (except `dvh.rs` and `gamma.rs`, H-137) and `tests`, every count and every literal converted into `T` goes through `FloatElement::from_count`, `from_count_reciprocal` or `ZERO`/`ONE`, and no `from_f64`, `from_f32`, `from_integer` or numeric `as` cast remains on any path, in a helper or a macro either. A typed literal in concrete-type test code (`0.1_f32`, the `0.5` added to an `f64` element at `image_quality.rs:360`) stays.
- **Scope:** `image_quality.rs`: :67 `T::from_f64(0.5)`, :211 `(..) as f64` for an error field (`<f64 as FloatElement>::from_count`, eunomia 0.12.1 `convert/count.rs:110`; the cast is also under the workspace counted allow), :233 `T::from_f64(n as f64)`, and the test module (:356, :360, :408-427: literals and `METRIC_ULPS`); `roi.rs:111-121`; `tests/roi_translation.rs:21`. eunomia 0.12.1 has no `HALF`; `from_count_reciprocal(2)` is exactly 1/2 (`RealField: FloatElement`).
- **Acceptance oracle:** deciding: every converted count and literal in those files goes through the trait conversions, no conversion helper lives outside eunomia, and `cargo nextest run -p helios-analysis` passes in f32 and f64 with no expected value changed. Form check (text only; a helper that spells the cast another way, or a macro, is rejected by the deciding clause): `git grep -n -E 'from_f(32|64)\(|from_integer\(| as (u8|u16|u32|u64|u128|usize|i8|i16|i32|i64|i128|isize|f32|f64)\b' -- crates/helios-analysis/src crates/helios-analysis/tests ':!crates/helios-analysis/src/dvh.rs' ':!crates/helios-analysis/src/gamma.rs'` prints nothing (16 lines at the basis, none in `dvh.rs` or `gamma.rs`); it does not stop at `cfg(test)` and sees a new module.
- **Next step:** claim; replace the sites, then run both clauses.

<a id="H-136"></a>
### H-136 — time the ROI statistics against the old single pass [patch]

- Status: todo; priority: tightening; needs: none; basis: `eea6e3f775992f80059a645c079c340a9714ccb8`; milestone: M-dose-engine
- **Outcome:** a Criterion benchmark `roi_statistics` times two arms, `single_pass_reference` (the `roi_statistics_values` body at `ea487343c0ad`, which traversed the ROI once) and the production call, each passing its input and returning its result through `std::hint::black_box`. The ratio decides whether the three traversals (`values` folded once, then mapped twice) and the `wide` test inside the per-element closure (`image_quality.rs:78-84`) change.
- **Scope:** `crates/helios-analysis/benches/`, `crates/helios-analysis/Cargo.toml`, `.github/workflows/ci.yml` (the `BENCHMARK_TARGETS` list smokes each bench by name; `helios-analysis:dvh_queries` is its only `helios-analysis` entry); `image_quality.rs:40-113` changes only if the ratio and a profile attribute measured time to the traversals or the branch. No ROI benchmark exists.
- **Acceptance oracle:** deciding: medians with confidence intervals for both arms (f32 and f64, sizes across decades) in the delivering PR body, and `cargo bench -p helios-analysis --bench roi_statistics -- --test` exits 0 (`cargo test --benches` names no bench and already passes with `dvh_queries` alone), and `helios-analysis:roi_statistics` is a `BENCHMARK_TARGETS` entry (the anchored `ci.yml` grep below prints a line; without it hosted CI never smokes the bench). Form checks (the rest do not decide): `git grep -n -E '^[^/]*[^_[:alnum:]]roi_statistics\(' -- crates/helios-analysis/benches` prints a call line, `git grep -n -F 'single_pass_reference' -- crates/helios-analysis/benches` and `git grep -n -F 'black_box' -- crates/helios-analysis/benches/roi_statistics.rs` each print a line (all three print nothing at the basis); `git grep -n -B1 -A1 'name = "roi_statistics"' -- crates/helios-analysis/Cargo.toml` prints `[[bench]]`, `name = "roi_statistics"` and `harness = false` (nothing at the basis); `git grep -n -E '^\s+helios-analysis:roi_statistics$' -- .github/workflows/ci.yml` prints a line (nothing at the basis; same-form control on `dvh_queries` prints `.github/workflows/ci.yml:209`); control: `git grep -n -c 'Dvh' -- crates/helios-analysis/benches` prints `crates/helios-analysis/benches/dvh_queries.rs:3`.
- **Next step:** claim; write the bench with the old body as the reference arm, then decide on a change.

<a id="H-137"></a>
### H-137 — remove the literal and `as` conversions from `dvh.rs` and `gamma.rs` [patch]

- Status: todo; priority: tightening; needs: H-135; basis: `eea6e3f775992f80059a645c079c340a9714ccb8`; milestone: M-dose-engine
- **Outcome:** with H-135 landed, no `from_f64`, `from_f32`, `from_integer` or numeric `as` cast remains in `crates/helios-analysis/src` or `tests`, and `.to_f64()` remains only at `gamma.rs:27` (the error field, a conversion at ownership exit); counts and literals reach `T` through the trait conversions.
- **Scope:** `dvh.rs:96, 117` (`as f64` counts), `:131` (`(frac * n as f64).ceil() as usize`, a saturating float-to-count cast: `usize::try_from_rounded(x.ceil())`, eunomia 0.12.1; `dose_at_volume_fraction` keeps its signature, and a NaN `fraction`, which the cast turns silently into the maximum dose, propagates: the function returns `AbsorbedDose::from_base(fraction)` before the conversion, which keeps the signature, as `volume_fraction_at_dose` also special-cases a NaN input (`dvh.rs:105-112`); this is the assumption built on, and a typed `Result` return remains a [major] option for its own item), `:141-143` (decimal thresholds 0.02, 0.98, 0.5: `d2` and `d98` pick sample indices through `ceil(frac * n)`, so the replacement must keep the same index at every boundary the tests pin), test module `:283, :326, :350, :361, :362, :376, :395, :424`; `gamma.rs:145` (`ceil().to_f64() as usize`, `usize::try_from_rounded(x.ceil())`; its error returns `HeliosError::InvalidDomainValue { field: "gamma::search_radius", .. }` from `gamma_impl`, which already returns `Result<_, HeliosError>`), `:220` (counts), test module `:254, :447, :448, :460-463, :470`. The `.to_f64()` conversions out of `T`: `dvh.rs:58, 110` NaN tests (eunomia `NumericElement::is_nan`, `traits/numeric.rs:66`), `:64` sort key (eunomia 0.12.1 has no `T`-native `total_cmp`: order by `partial_cmp` with the NaN case through `is_nan`, or add `total_cmp` upstream), `:129` clamp (`T` ordering); `gamma.rs:27` stays.
- **Acceptance oracle:** deciding: every converted count and literal goes through the trait conversions, every count produced from a float (`dvh.rs:131`, `gamma.rs:145`) goes through `try_from_rounded` with no fallback: a NaN `fraction` returns a NaN dose (`dose_at_volume_fraction(NaN).into_base().is_nan()`), `dose_at_volume_fraction(0.013)` on the 100-voxel ramp of `linear_ramp_has_known_mean_and_quantiles` (dose = index, f64) is 98.0 (0.013 × 100 = 1.3, k = 2, `sorted[98]`; rounding gives k = 1 and 99.0, so a dropped `.ceil()` fails), and `gamma_index_3d` with `search_radius` 1e30 mm on 1 mm spacing returns `Err(HeliosError::InvalidDomainValue { field: "gamma::search_radius", .. })` by `matches!`, so `unwrap_or(0)`, a saturating sibling and a panic fail them (a NaN fraction then gives the hottest voxel or a panic, not NaN; radius 1e30 gives `Ok` with radius 0 or `usize::MAX`), no conversion helper lives outside eunomia, and `cargo nextest run -p helios-analysis` passes in f32 and f64 with no expected value changed. Form checks (text only): `git grep -n -E 'from_f(32|64)\(|from_integer\(| as (u8|u16|u32|u64|u128|usize|i8|i16|i32|i64|i128|isize|f32|f64)\b' -- crates/helios-analysis/src crates/helios-analysis/tests` prints nothing (24 lines in `dvh.rs` and `gamma.rs` at the basis, 40 in all); `git grep -n -E '::from_(rounded|floor|truncated)\(' -- crates/helios-analysis/src` prints nothing (the saturating siblings: `usize::from_rounded` returns the hottest voxel for a NaN fraction and `usize::MAX` for radius 1e30; nothing at the basis either); `git grep -n 'try_from_rounded(' -- crates/helios-analysis/src | grep -v 'ceil()'` prints nothing (without `.ceil()` a count of 2.3 becomes 2; it also flags a correct call that rustfmt splits across lines, so the 0.013 row decides at `dvh.rs:131`; at `gamma.rs:145` it is the only check, because dropping `.ceil()` there leaves the gamma values unchanged, derived); `git grep -n -E '\.to_f(32|64)\(\)' -- crates/helios-analysis/src` prints only `gamma.rs:27` (six lines at the basis: `dvh.rs` 58, 64, 110, 129 and `gamma.rs` 27, 145).
- **Next step:** claim after H-135 merges; replace the NaN tests, the clamp and the casts, and settle the sort key (`partial_cmp` or an upstream `total_cmp`).

<a id="H-139"></a>
### H-139 — convert the two floored sample indices through the checked conversion [patch]

- Status: todo; priority: tightening; needs: none; basis: `eea6e3f775992f80059a645c079c340a9714ccb8`; milestone: M-imaging
- **Outcome:** Convert both floored sample indices through `usize::try_from_rounded(floor)` from Eunomia's `IntegerTarget`. Preserve the existing `sample_trilinear` bounds and the back-projector’s closed detector support. Helios imaging 0.3.0 rejects non-finite acquisition coordinates and invalid reconstruction pitch before interpolation.
- **Scope:** the two sites; neither is in an item at the basis (`git grep -n -E 'volume\.rs|backproject' -- backlog.md` printed no line at the basis), and the scan `git grep -n -E '\.to_f(32|64)\(\) as [a-z0-9]+|\.(ceil|floor|round|trunc)\(\) as [a-z0-9]+' -- ':(glob)crates/*/src/**'` lists them beside the three sites H-130 (`projector.rs:46`) and H-137 (`dvh.rs:131`, `gamma.rs:145`) own: five lines at the basis, one owner each.
- **Acceptance oracle:** In f32 and f64, a point half a bin outside detector support contributes zero and the exact final detector contributes its measured value. A NaN angle fails acquisition and duplicate detector offsets fail reconstruction. The two volume-sampling boundary tests keep their existing integer-node, non-finite and out-of-range expectations. The cast scan `git grep -n -E ' as (usize|isize)\b' -- crates/helios-imaging/src/backproject.rs crates/helios-domain/src/volume.rs` must print nothing, and neither conversion may use a saturating fallback.
- **Next step:** Claim the two conversion sites and run the existing volume and imaging boundary regressions in both shipped widths.

<a id="H-149"></a>
### H-149 — state the ROI bound's symbols where they are used and wrap one Rustdoc line [patch]

- Status: todo; priority: verification; needs: none; basis: `af77459c19767897ec7ffe6aeec73d3b23c52f11`; milestone: M-dose-engine
- **Outcome:** the Rustdoc of `roi_statistics` and of the overflow test reads without a symbol that another item's doc defines, and the `roi_statistics` bound paragraph wraps like its neighbours. Comments only.
- **Scope:** `crates/helios-analysis/src/image_quality.rs:160-164`: line 161 is 91 characters, every other line of the `:152-164` block is 80 or fewer (doc lines outside the block also exceed 80: :129 has 81 and :267 has 95; they are not part of this item). `crates/helios-analysis/tests/roi_translation.rs:279-280`: "both samples have mean 0 at the anchor, so `m = 0`" uses `m`, which the `roi_statistics` Rustdoc defines as the mean minus the anchor (`image_quality.rs:154`), while the sentence links `derived_std_bound`, whose Rustdoc defines `kappa` and no `m`.
- **Acceptance oracle:** deciding: a reader of the test Rustdoc and the `derived_std_bound` Rustdoc alone finds `m` defined, and the `roi_statistics` bound paragraph has no line over 80 characters. Form checks, each run at the basis: `awk '/^\/\/\//{if(!d){n=0;d=1};n++;ln[n]=FNR;w[n]=length($0);next} /^#\[/{next} /^pub fn roi_statistics/{for(i=1;i<=n;i++) if(w[i]>80) print ln[i]": "w[i]} {d=0}' crates/helios-analysis/src/image_quality.rs` prints `161: 91` (nothing after the fix); `git grep -n -E 'so .m = 0.' -- crates/helios-analysis/tests` prints `roi_translation.rs:280` (nothing after); `git grep -n -E 'mean minus the anchor' -- crates/helios-analysis/tests/roi_translation.rs` prints nothing (a line after); `git grep -n -F 'kappa = 1' -- crates/helios-analysis/tests/roi_translation.rs` prints `:279` and still does after; `git grep -o -E '2\^(20|49)' -- crates/helios-analysis/src/image_quality.rs | wc -l` is 2 before and after; `git diff -U0 origin/main...HEAD -- crates | grep -E '^[+-][^+-]' | grep -v -E '^[+-][[:space:]]*//'` prints nothing (comments only). Tested on scratch variants of the basis: deleting the sentence leaves `161: 91` and no `mean minus the anchor` line; a changed figure gives 1 occurrence; an added attribute prints one line in the diff check; rewording the first words of the block leaves the awk output unchanged.
- **Next step:** claim; rewrap `:160-164` without changing a word, and define `m` in the test Rustdoc.

<a id="H-150"></a>
### H-150 — make the exp bound's docs state only what the code establishes [patch]

- Status: todo; priority: verification; needs: none; basis: `af77459c19767897ec7ffe6aeec73d3b23c52f11`; milestone: M-dose-engine
- **Outcome:** each numeric limit and each claim of pin strength in the `EXP_MAX_ULPS`, `kernel_total_error`, exhaustive-test and `f32_ulp_at` docs is true as written. Comments only.
- **Scope:** `crates/helios-solver/src/deposition.rs`. (a) `:250-251` and `:345` give the `f64` limit as `tau` below 708.4, but 1022 ln 2 = 708.396418532264 (Python `decimal`, 50 digits), so `tau` in (708.3965, 708.4) gives a subnormal result, which the validity range excludes; `x >= -708.396` at `:248` is right, so use 708.39. (b) `:246-248` calls `x >= -87.33654` equivalent to a normal `f32` result: over the reals it is not, because the last normal argument, -87.33654022216797 (bits 0xC2AEAC4F), is below -87.33654, so the limit is sufficient and not equivalent (as is the `f64` limit); as an `f32` constant `-87.33654_f32` is that same argument, so keep the real-number reading and do not change a constant. (c) `:276-277` says a different `libm` result fails the pin, but the assertions allow half a unit of the sixth printed decimal (`F32_EXP_SCAN_HALF_UNIT`), so a maximum that moves by less than 5e-7 passes. (d) `:271-272` says the test "adds" the slack "to its bounds"; the slack only prevents a false failure, and the bound holds because 0.910078 lies 0.09 ulp below 1, far above `2^-28`. (e) the `f32_ulp_at` doc (`:487-489`) says the ulp is taken at the exact result, but the code takes it at the `f64` reference, which understates the error only where the reference is exactly a power of two and the exact value lies below it.
- **Acceptance oracle:** deciding: every limit and claim in those docs holds against 126 ln 2 = 87.336544750553, 1022 ln 2 = 708.396418532264 and the last normal argument above (an upper limit on `tau` at or below the first two, a lower limit on `x` at or above their negatives or stated as sufficient). Form checks, each run at the basis: `git grep -n -F 708.4 -- crates/helios-solver/src/deposition.rs` prints `:251` and `:345` (nothing after, and "708.40" would still print); `git grep -n -E 'different .libm.$' -- crates/helios-solver/src/deposition.rs` prints `:276` (nothing after); `git grep -n -F 'Validity range' -- crates/helios-solver/src/deposition.rs` prints `:246` and still does after; `git diff -U0 origin/main...HEAD -- crates | grep -E '^[+-][^+-]' | grep -v -E '^[+-][[:space:]]*//'` prints nothing. Tested on scratch variants of the basis: "708.40" still prints the first check, renaming the validity range empties the third, and a constant edit prints two lines in the diff check.
- **Next step:** claim; correct (a) to (e) in place.

<a id="H-151"></a>
### H-151 — make the exhaustive f32 exp scan count a NaN and run it on a schedule [patch]

- Status: todo; priority: verification; needs: none; basis: `af77459c19767897ec7ffe6aeec73d3b23c52f11`; milestone: M-dose-engine
- **Outcome:** the scan behind the `EXP_MAX_ULPS` table cannot skip a NaN, and a scheduled hosted job re-runs it, so a `libm` bump or a second target re-measures the table. Two slices: (a) the NaN count, then (b) the job, whose elapsed time exists only after a hosted run of the merged workflow.
- **Scope:** `crates/helios-solver/src/deposition.rs:518-546`: `ExpScan::over` and `merge` fold with `f64::max`, which returns the other operand when one is NaN (rust-src 1.97.0 `library/core/src/num/f64.rs:1027-1030`), so a NaN difference is skipped while `arguments` counts it; the full run found no non-finite value, so no figure changes. `.config/nextest.toml:42-61`: the 15x slowdown behind the 300 s kill point is "recalled ... not re-measured", the 17.5 s one-thread time names no profile, and the scan is "Not wired into CI". `.github/workflows/`: `git grep -n -F exhaustive -- .github/workflows` prints nothing (rc 1) at the basis. Non-goal: an in-crate check of the `f64` claim, which needs an `exp` more precise than `f64` that the crate lacks (the doc says so).
- **Acceptance oracle:** (a) deciding: `ExpScan::over` on the single argument `f32::NAN.to_bits()` reports one non-finite value and the exhaustive test asserts zero, while the scan of `-0` reports zero. At the basis the NaN scan returns `{arguments: 1, max_ulps: 0.0, max_unit_roundoffs: 0.0}`, equal to the `-0` scan (reproduced by a judge's standalone rustc 1.97.0 binary, helios#251 review 1), and no non-finite count exists. A closing `max_ulps.is_finite()` assert and an `if d > max` fold both leave that result at 0 and finite, so neither reports the count. (b) deciding: a job under `schedule:` and `workflow_dispatch:` runs `cargo nextest run --locked -p helios-solver --profile exhaustive --run-ignored only`; a dispatched run on the default branch after landing reports one test run and passed inside the profile's 300 s; a follow-up commit replaces "recalled" in the `exhaustive` comment with that run's elapsed time and core count; no profile bound is raised. `git grep -n -F 'profile exhaustive' -- .github/workflows` prints nothing at the basis (rc 1) and a line after.
- **Next step:** claim; write the NaN case first, then the job with `workflow_dispatch:`.
