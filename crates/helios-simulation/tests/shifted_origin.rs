//! Shifted-origin invariance tests for helical beam geometry (#275).
//!
//! Verifies that `simulate_helical_sinogram`, `accumulate_delivered_dose`,
//! `accumulate_delivered_dose_anisotropic`, and `frame_portal_fluence` treat
//! `couch` relative to `grid.origin().z` (`z = origin.z + couch`), matching the
//! origin-zero run on an oblique heterogeneous phantom across positive and
//! negative `z` origins.

use aequitas::systems::si::{
    quantities::{Angle, Dimensionless, EnergyPerArea, Length, Time},
    units::{Centimeter, Millimeter, Radian, Second},
};
use eunomia::assert_relative_eq;
use helios_domain::{HelicalDelivery, Volume, VoxelGrid};
use helios_math::Point3;
use helios_simulation::{
    accumulate_delivered_dose, accumulate_delivered_dose_anisotropic, frame_portal_fluence,
    simulate_helical_sinogram, BeamGeometry, CollapsedCone, DeliveryFrame,
};

fn heterogeneous_phantom(origin: Point3<f64>) -> Volume<f64> {
    let grid =
        VoxelGrid::axis_aligned([9, 9, 9], [Length::from_unit::<Millimeter>(2.0); 3], origin)
            .expect("valid shifted grid");
    Volume::from_shape_fn(grid, |[i, j, k]| {
        let base = 0.03 + 0.004 * i as f64 + 0.003 * j as f64 + 0.002 * k as f64;
        if (2..=4).contains(&i) && (3..=5).contains(&j) && (4..=6).contains(&k) {
            base + 0.08 // asymmetric bone-like insert
        } else {
            base
        }
    })
}

fn oblique_frame(couch_mm: f64) -> DeliveryFrame<f64> {
    DeliveryFrame {
        projection: 0,
        gantry_angle_rad: Angle::from_unit::<Radian>(0.4),
        couch: Length::from_unit::<Millimeter>(couch_mm),
        leaf_fluence: vec![1.0, 0.5, 1.5]
            .into_iter()
            .map(EnergyPerArea::from_base)
            .collect(),
    }
}

fn assert_volumes_match(got: &Volume<f64>, want: &Volume<f64>, eps: f64) {
    assert_relative_eq!(got.sum(), want.sum(), epsilon = eps);
    let [nx, ny, nz] = want.grid().dims();
    for i in 0..nx {
        for j in 0..ny {
            for k in 0..nz {
                assert_relative_eq!(
                    got.get(i, j, k).expect("in bounds"),
                    want.get(i, j, k).expect("in bounds"),
                    epsilon = eps
                );
            }
        }
    }
}

#[test]
fn shifted_origin_matches_origin_zero_across_simulation_paths() {
    let leaf_width = Length::from_unit::<Millimeter>(2.0);
    let step = Length::from_unit::<Millimeter>(0.25);
    let standoff = Length::from_unit::<Millimeter>(500.0);
    let parallel = BeamGeometry::Parallel { standoff };
    let fan = BeamGeometry::PointSource {
        source_axis: Length::from_unit::<Millimeter>(850.0),
    };
    let cone = CollapsedCone::forward_peaked(
        Length::from_unit::<Centimeter>(0.1),
        Length::from_unit::<Centimeter>(0.8),
        Length::from_unit::<Centimeter>(0.3),
        Length::from_unit::<Centimeter>(0.2),
        2,
        2,
        1,
    );
    let delivery = HelicalDelivery::new(
        4,
        Length::from_unit::<Millimeter>(25.0),
        Dimensionless::from_base(0.2),
        Time::from_unit::<Second>(10.0),
        Angle::from_unit::<Radian>(0.3),
        Length::from_unit::<Millimeter>(6.0),
    )
    .expect("valid helical delivery");
    let frames = [oblique_frame(8.0)];

    let mu0 = heterogeneous_phantom(Point3::new(0.0, 0.0, 0.0));
    let sino0 = simulate_helical_sinogram(&delivery, &mu0, 4, standoff, step).expect("sino0");
    let dose0_par =
        accumulate_delivered_dose(&frames, &mu0, parallel, leaf_width, step).expect("dose0 par");
    let dose0_fan =
        accumulate_delivered_dose(&frames, &mu0, fan, leaf_width, step).expect("dose0 fan");
    let aniso0 =
        accumulate_delivered_dose_anisotropic(&frames, &mu0, parallel, leaf_width, step, &cone)
            .expect("aniso0");
    let portal0 =
        frame_portal_fluence(&frames[0], &mu0, parallel, leaf_width, step).expect("portal0");

    assert!(dose0_par.sum() > 0.0);
    assert!(sino0[0].optical_depth.into_base() > 0.0);

    for origin in [
        Point3::new(0.0, 0.0, 100.0),
        Point3::new(0.0, 0.0, -150.0),
        Point3::new(0.0, 0.0, 1200.0),
        Point3::new(25.0, -40.0, 100.0),
    ] {
        let mu = heterogeneous_phantom(origin);
        let sino = simulate_helical_sinogram(&delivery, &mu, 4, standoff, step).expect("sino");
        for (a, b) in sino.iter().zip(&sino0) {
            assert_relative_eq!(
                a.optical_depth.into_base(),
                b.optical_depth.into_base(),
                epsilon = 1e-11
            );
            assert_relative_eq!(
                a.transmission.into_base(),
                b.transmission.into_base(),
                epsilon = 1e-11
            );
        }

        let dose_par =
            accumulate_delivered_dose(&frames, &mu, parallel, leaf_width, step).expect("dose par");
        assert_volumes_match(&dose_par, &dose0_par, 1e-11);

        let dose_fan =
            accumulate_delivered_dose(&frames, &mu, fan, leaf_width, step).expect("dose fan");
        assert_volumes_match(&dose_fan, &dose0_fan, 1e-11);

        let aniso =
            accumulate_delivered_dose_anisotropic(&frames, &mu, parallel, leaf_width, step, &cone)
                .expect("aniso");
        assert_volumes_match(&aniso, &aniso0, 1e-11);

        let portal =
            frame_portal_fluence(&frames[0], &mu, parallel, leaf_width, step).expect("portal");
        for (a, b) in portal.iter().zip(&portal0) {
            assert_relative_eq!(*a.as_base(), *b.as_base(), epsilon = 1e-11);
        }
    }
}

#[test]
fn frame_outside_volume_z_extent_follows_documented_miss_contract() {
    let mu = heterogeneous_phantom(Point3::new(0.0, 0.0, 100.0));
    let standoff = Length::from_unit::<Millimeter>(500.0);
    let geom = BeamGeometry::Parallel { standoff };
    let leaf_width = Length::from_unit::<Millimeter>(2.0);
    let step = Length::from_unit::<Millimeter>(0.25);
    let outside = oblique_frame(500.0);

    let dose =
        accumulate_delivered_dose(std::slice::from_ref(&outside), &mu, geom, leaf_width, step)
            .expect("miss returns Ok");
    assert_relative_eq!(dose.sum(), 0.0, epsilon = 1e-15);

    let portal = frame_portal_fluence(&outside, &mu, geom, leaf_width, step).expect("miss Ok");
    for (exit, incident) in portal.iter().zip(&outside.leaf_fluence) {
        assert_relative_eq!(*exit.as_base(), *incident.as_base(), epsilon = 1e-15);
    }

    let delivery = HelicalDelivery::new(
        4,
        Length::from_unit::<Millimeter>(25.0),
        Dimensionless::from_base(0.2),
        Time::from_unit::<Second>(10.0),
        Angle::from_unit::<Radian>(0.0),
        Length::from_unit::<Millimeter>(500.0),
    )
    .expect("valid delivery");
    let sino = simulate_helical_sinogram(&delivery, &mu, 2, standoff, step).expect("miss Ok");
    for p in &sino {
        assert_relative_eq!(p.optical_depth.into_base(), 0.0, epsilon = 1e-15);
        assert_relative_eq!(p.transmission.into_base(), 1.0, epsilon = 1e-15);
    }
}
