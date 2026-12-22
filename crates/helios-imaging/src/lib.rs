//! Helios radiation-imaging layer.
//!
//! MVCT acquisition modeling and reconstruction. This module provides the
//! parallel-beam **Radon forward transform** ([`parallel_beam_radon`]) — the
//! sinogram of line integrals `p(θ, s) = ∫ μ dl` over projection angles `θ` and
//! signed detector offsets `s` — built on the `helios-solver` ray-march projector.
//! Reconstruction (filtered back-projection) consumes the same [`Sinogram`].
//!
//! Operates on an axis-aligned [`Volume`](helios_domain::Volume) slice; all types
//! are generic over the geometry scalar seam.
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod backproject;
mod fbp;
mod geometry;
mod noise;
mod radon;
mod ramp;
mod registration;
mod sirt;

pub use fbp::filtered_back_projection;
pub use noise::add_quantum_noise;
pub use radon::{parallel_beam_radon, Sinogram};
pub use ramp::{ram_lak_kernel, ramp_filter_rows, RampMethod, FFT_CROSSOVER};
pub use registration::{
    register_translation, register_translation_ncc, RegistrationError, TranslationRegistrationError,
};
pub use sirt::sirt_reconstruction;
