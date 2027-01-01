//! Local catalog for the shared Atlas book checks.
use super::figures::{ExampleRef, FigureSpec};

/// Authoritative figure list — kept synchronised with `SUMMARY.md` and
/// `README.md` figure indexes by hand.
pub const FIGURE_SPECS: &[FigureSpec] = &[
    FigureSpec {
        name: "photon_attenuation_depth.svg",
        source_example: Some(ExampleRef {
            crate_name: "helios-physics",
            example_name: "photon_attenuation",
        }),
        summary: "Exponential transmission T(x) vs depth in water at 100 keV (mu = 0.171 cm^-1, depths 0..20 cm).",
    },
    FigureSpec {
        name: "ct_calibration_curve.svg",
        source_example: Some(ExampleRef {
            crate_name: "helios-physics",
            example_name: "photon_attenuation",
        }),
        summary: "Hounsfield-unit vs relative-electron-density calibration across six reference materials.",
    },
    FigureSpec {
        name: "radon_sinogram_disk.svg",
        source_example: Some(ExampleRef {
            crate_name: "helios-imaging",
            example_name: "radon_sinogram",
        }),
        summary: "Single-angle (theta = 0) chord profile for a 30 mm radius disk phantom.",
    },
    FigureSpec {
        name: "dvh_curve.svg",
        source_example: Some(ExampleRef {
            crate_name: "helios-analysis",
            example_name: "dvh_analysis",
        }),
        summary: "Differential DVH of the synthetic Gaussian dose phantom used in dvh_analysis.",
    },
    FigureSpec {
        name: "dose_slice_heatmap.svg",
        source_example: Some(ExampleRef {
            crate_name: "helios-simulation",
            example_name: "tomotherapy_workflow",
        }),
        summary: "Central-slice dose heatmap of the helical TomoTherapy workflow output.",
    },
    FigureSpec {
        name: "helical_mlc_fluence.svg",
        source_example: Some(ExampleRef {
            crate_name: "helios-simulation",
            example_name: "tomotherapy_workflow",
        }),
        summary: "21-leaf x 40-projection MLC leaf-open-time sinogram for the target aperture.",
    },
    FigureSpec {
        name: "architecture_stack.svg",
        source_example: None,
        summary: "Six-layer top-down Helios -> Atlas stack architecture diagram.",
    },
];
