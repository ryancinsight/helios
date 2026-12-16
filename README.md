# Helios (Helios-rs)

A modular Rust workspace for **unified radiation-therapy simulation/planning and
radiation imaging**, built natively on the [Atlas](../..) technology stack.

Helios targets VoLO-class GPU-accelerated TomoTherapy — helical delivery with
binary-MLC modulation, couch translation, and MVCT guidance — alongside
high-fidelity radiation-imaging simulation (MVCT forward projection,
reconstruction, on-board kV/MV imaging, and IGRT workflows).

> **Status:** Foundation, delivery, and planning/imaging baselines are
> implemented. Active work spans the explicitly tracked physics, projection,
> reconstruction, PyO3, provider-integration, and clinical-validation gaps in
> [`backlog.md`](backlog.md) and [`gap_audit.md`](gap_audit.md).

## Architecture at a glance

```
helios-python                         PyO3 bindings (thin)
   │
helios-planning  helios-simulation  helios-imaging     application
   │                │                 │
helios-analysis   helios-solver ── helios-gpu           compute
   │                │
helios-physics ─────┘
   │
helios-domain                                           domain
   │
helios-math                                             numerics (Scalar seam)
   │
helios-quantities                                       foundation
```

Helios uses Horae 0.7 with Aequitas 0.11, Eunomia 0.13 and Leto 0.53.
Asclepius and its Coeus adapter share a Git revision until both 0.6 archives
are available. RITK DICOM comes from crates.io. Registration uses Git while
0.59 awaits publication. Verify both registry packages before releasing
the next Helios cohort. Hyperion owns photon/optical
coefficient validation and transport laws; Proteus owns material density;
Helios owns CT calibration, spatial projection, dose, imaging, and delivery.
Helios does not mirror or re-export either provider vocabulary. Full crate
responsibilities and the Atlas dependency map are in
[`ARCHITECTURE.md`](ARCHITECTURE.md).

## Building

```sh
# Rust 1.97, pinned in rust-toolchain.toml.
cargo build
cargo clippy --all-targets --all-features -- -D warnings
cargo nextest run          # test-time budget: 30 s slow / 60 s terminate
cargo test --doc           # doctests (nextest does not run these)
```

The workspace uses the shared Atlas test-time budget: a test that crosses 30 s is a
performance defect to profile and optimize, never a limit to raise.

## Documentation

- [Published Helios book](https://ryancinsight.github.io/helios/) — hosted mdBook site.
- [Book source](docs/book/) — Markdown chapters and local build configuration.

## Python bindings

The PyPI distribution is `helios-python`; the extension keeps the stable
`import helios` name. Install it after a tagged release with
`python -m pip install helios-python`. The binding layer remains a thin PyO3
boundary over the Rust physics and planning crates, and its value-semantic
tests run after the release wheel is installed.

Pull-request CI compares baseline and candidate Criterion reports through the
Atlas-owned phase-replicated gate pinned in
[ADR 0003](docs/adr/0003-atlas-benchmark-gate.md). It executes ABBA followed
by BAAB on one runner, holds the candidate benchmark instrument constant, and
fails closed on a reproduced family-wise regression or incomplete evidence.

## Sprint roadmap

1. **Sprint 1 — Foundation:** workspace skeleton, `helios-quantities`, `helios-math`
   seam, `helios-domain` (`VoxelGrid` + `Volume`), and provider-owned CT/MVCT
   DICOM ingest. *(implemented)*
2. **Sprint 2 — Physics & GPU foundation:** Hyperion-owned photon attenuation,
   hephaestus/Moirai execution, deterministic CPU dose and baseline imaging
   projection kernels, and GPU HU→μ conversion. The provider cutover deletes
   Helios's coefficient types, NIST tables, and Beer–Lambert implementation;
   Helios retains only consumer-specific calibration and spatial/dose kernels.
   *(provider cutover complete; exact and GPU spatial projection remain tracked
   as Helios integration work)*
3. **Sprint 3 — Delivery:** binary-MLC modeling, collimator aperture, helical
   TomoTherapy delivery, and beam-following collapsed-cone dose. *(implemented)*
4. **Sprint 4 — Planning & imaging:** Coeus planning objectives and dedicated
   imaging/reconstruction/registration. *(FBP/SIRT/registration baseline
   implemented; OS-SEM/MLEM remains tracked)*
5. **Sprint 5 — End-to-end:** workflow validation and basic PyO3 exposure.
   *(implemented baseline; NumPy zero-copy, real-DICOM Python exposure, GPU
   throughput study, and clinical-reference validation remain tracked)*

## Validation targets

- **Therapy:** gamma analysis (3%/2 mm), DVH agreement vs VoLO, and reference Monte
  Carlo (TOPAS, GATE, EGSnrc) on phantom/clinical cases.
- **Imaging:** MVCT reconstruction accuracy, noise, contrast, spatial resolution vs
  published TomoTherapy MVCT data.
- **Performance:** GPU scaling and timing competitive with VoLO-class throughput.
- **Software:** zero Clippy warnings on production paths, >80% core coverage,
  property-based testing, benchmarks with recorded baselines.

### Pre-push hook


Install the hooks once per clone:

```sh
git config core.hooksPath .githooks
```

Git never applies tracked hooks on its own, so this is a one-time step per
clone. The `pre-push` hook runs `scripts/lockfile.py --check`, which is the
same check CI runs. It matters most when working inside the Atlas stack: the
stack's `[patch]` overlay makes cargo resolve first-party dependencies to
local paths and write a `Cargo.lock` with every `source = "git+..."` line
stripped. That lock resolves fine under the overlay and fails every
`--locked` job in CI, so without the hook the corruption is invisible until a
runner reports it. Repair with `python3 scripts/lockfile.py --regenerate`.
## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.
