# helios Atlas v1 release handoffs

Atlas audited [`b5637053`](https://github.com/ryancinsight/helios/commit/b56370532290d3074cf3ed884b5c08a4cbb80b6a) on 2026-12-02. Default [`640b7f9b`](https://github.com/ryancinsight/helios/commit/640b7f9b638a548532ffbd60b1c93d8c0700d1b7) is a separate candidate (Merge pull request #239 from ryancinsight/docs/helios-h-hdf5-ieee-close). Compare its manifest changes before moving Atlas. Start with **Domain 0.2.x, imaging 0.3.x, own later minor ladder** and choose exact package candidate numbers through the local release plan.

[Atlas provider and consumer contracts](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/README.md#provider-changes-and-consumer-acceptance) · [Atlas patch sprint checklist](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md) · [Full crate dependency inventory](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/dependencies.tsv)

## Dependency backlog

- Incoming gates **F02, F07, F08, F09, F10, F11, F12, F13, F14, F18, F21, F22**. Inspect the actual dependency version, source and activated feature before changing a product path.
- Outgoing gates **F23**. Replay exact HDF5/IEEE and projection/dose acceptance; qualify enabled Asclepius/Coeus planning, target solver and artifact profiles. Carry forward only matching evidence from Helios #239.

- [x] [patch] Verify legacy and Burn audits against the shared Atlas policy and unchanged allowlists.

## Release checklist

- [ ] Select the next local patch or an existing artifact for evidence-only work. Record the source, resolved crate graph and acceptance target for projection geometry, RITK registration, archive admission and absolute dose.
- [ ] Close the required incoming gates for the selected crate and run the normal product path. Record native target/device, independent oracle and clean consumer evidence where required.
- [ ] Close the named outgoing handoffs. Record the reviewed artifact or Git revision, consumer lock, enabled feature and acceptance output. Repeat when a dependency or support claim changes.
- [ ] Close the next local minor gate with the compatible provider adoption and publish rehearsal where applicable. Record an individual row for each additional patch sprint and use the local release ledger for the package version.
- [ ] At beta freeze the supported crate, file, binding or application contracts. At RC rerun required consumer and platform paths against the exact release artifacts. Promote the stable line when its local and Atlas handoff exits pass.

## Atlas sprint checkpoints

Use these integration sprint numbers when recording cross-repo evidence. Add the actual local package version, exact revision and target in the same record. The member’s release ladder determines which local patch or minor carries each change.

| Atlas sprint | Deliverable or consumer proof |
| --- | --- |
| [v0.1.2](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v01x--establish-the-scope-exact-baseline-and-owners) | Check Atlas pin vs local release branch and record any source or manifest drift. |
| [v0.2.2](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v02x--freeze-the-first-provider-contracts) | Qualify Aequitas native dimension algebra and affine boundary conversions (F02). |
| [v0.3.2](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v03x--qualify-numerical-and-scientific-provider-increments) | Prove Athena LSQR/MINRES and rectangular operator contracts on the selected numerical cohort (F07). |
| [v0.3.3](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v03x--qualify-numerical-and-scientific-provider-increments) | Prove Hephaestus core/host queue, ownership and adapter contracts (F08). |
| [v0.3.4](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v03x--qualify-numerical-and-scientific-provider-increments) | Prove Apollo FFT, DCT/DST, NUFFT and SHT on enabled product features against references (F09). |
| [v0.3.5](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v03x--qualify-numerical-and-scientific-provider-increments) | Prove Horae rejection, convergence order and civil/elapsed time boundaries (F13). |
| [v0.3.6](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v03x--qualify-numerical-and-scientific-provider-increments) | Prove Proteus material ranges and Prometheus rate, conservation and integration laws (F14/F23). |
| [v0.3.7](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v03x--qualify-numerical-and-scientific-provider-increments) | Prove Gaia clipping/topology, unit and boundary identity through mesh consumers (F12). |
| [v0.4.2](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v04x--qualify-runtime-data-and-tensor-adoption) | Verify Consus archive filter order, format tolerance and malformed-input handling (F11). |
| [v0.4.3](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v04x--qualify-runtime-data-and-tensor-adoption) | Qualify the Coeus CPU package spine, autograd and physical typed migration (F10). |
| [v0.4.5](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v04x--qualify-runtime-data-and-tensor-adoption) | Verify the Asclepius law and Coeus adapter paths against the selected CPU cohort (F21). |
| [v0.4.7](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v04x--qualify-runtime-data-and-tensor-adoption) | Rehearse Tyche stream and retained-state replay through scheduler and persistence (F22). |
| [v0.5.8](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v05x--release-the-contracts-currently-holding-downstream-products) | Qualify RITK geometry, DICOM I/O and registration as separate upstream artifacts (F18). |
| [v0.6.0](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v06x--exercise-the-assembled-product-paths) | Run AsterSlice multi-series open, orientation, measurement, de-identification, export and reopen (F17/F18). |
| [v0.7.1](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v07x--qualify-cross-product-interoperability-and-distribution) | Dry-run the exact publishable package closure or rebuild the declared Git source from an external checkout. |
| [v0.9.3](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v09x--prepare-stable-candidates-and-the-graph-freeze) | Compare the supported public API and file compatibility against the local release baseline. |
| [v0.9.4](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v09x--prepare-stable-candidates-and-the-graph-freeze) | Install the declared artifacts independently and retain consumer feature, version and source evidence. |

## Crates at the audited pin

| Package | Version | Publication setting | Local required dependencies |
| --- | --- | --- | --- |
| [`helios-allocator`](https://github.com/ryancinsight/helios/blob/b56370532290d3074cf3ed884b5c08a4cbb80b6a/crates/helios-allocator/Cargo.toml) | 0.1.0 | publish permitted by manifest | — |
| [`helios-analysis`](https://github.com/ryancinsight/helios/blob/b56370532290d3074cf3ed884b5c08a4cbb80b6a/crates/helios-analysis/Cargo.toml) | 0.2.0 | publish permitted by manifest | `helios-domain`, `helios-math`, `helios-quantities` |
| [`helios-domain`](https://github.com/ryancinsight/helios/blob/b56370532290d3074cf3ed884b5c08a4cbb80b6a/crates/helios-domain/Cargo.toml) | 0.2.1 | publish permitted by manifest | `helios-math`, `helios-quantities` |
| [`helios-gpu`](https://github.com/ryancinsight/helios/blob/b56370532290d3074cf3ed884b5c08a4cbb80b6a/crates/helios-gpu/Cargo.toml) | 0.2.0 | publish permitted by manifest | `helios-domain`, `helios-math`, `helios-quantities` |
| [`helios-imaging`](https://github.com/ryancinsight/helios/blob/b56370532290d3074cf3ed884b5c08a4cbb80b6a/crates/helios-imaging/Cargo.toml) | 0.3.0 | publish permitted by manifest | `helios-domain`, `helios-math`, `helios-quantities`, `helios-solver` |
| [`helios-math`](https://github.com/ryancinsight/helios/blob/b56370532290d3074cf3ed884b5c08a4cbb80b6a/crates/helios-math/Cargo.toml) | 0.2.0 | publish permitted by manifest | `helios-quantities` |
| [`helios-physics`](https://github.com/ryancinsight/helios/blob/b56370532290d3074cf3ed884b5c08a4cbb80b6a/crates/helios-physics/Cargo.toml) | 0.2.0 | publish permitted by manifest | `helios-math`, `helios-quantities` |
| [`helios-planning`](https://github.com/ryancinsight/helios/blob/b56370532290d3074cf3ed884b5c08a4cbb80b6a/crates/helios-planning/Cargo.toml) | 0.2.0 | publish permitted by manifest | `helios-math`, `helios-quantities` |
| [`helios-python`](https://github.com/ryancinsight/helios/blob/b56370532290d3074cf3ed884b5c08a4cbb80b6a/crates/helios-python/Cargo.toml) | 0.2.0 | publish permitted by manifest | `helios-physics`, `helios-planning` |
| [`helios-quantities`](https://github.com/ryancinsight/helios/blob/b56370532290d3074cf3ed884b5c08a4cbb80b6a/crates/helios-quantities/Cargo.toml) | 0.2.0 | publish permitted by manifest | — |
| [`helios-simulation`](https://github.com/ryancinsight/helios/blob/b56370532290d3074cf3ed884b5c08a4cbb80b6a/crates/helios-simulation/Cargo.toml) | 0.2.0 | publish permitted by manifest | `helios-domain`, `helios-math`, `helios-physics`, `helios-quantities`, `helios-solver` |
| [`helios-solver`](https://github.com/ryancinsight/helios/blob/b56370532290d3074cf3ed884b5c08a4cbb80b6a/crates/helios-solver/Cargo.toml) | 0.2.1 | publish permitted by manifest | `helios-domain`, `helios-math`, `helios-physics`, `helios-quantities` |
| [`xtask`](https://github.com/ryancinsight/helios/blob/b56370532290d3074cf3ed884b5c08a4cbb80b6a/xtask/Cargo.toml) | 0.1.0 | publish=false | `helios-allocator` |
