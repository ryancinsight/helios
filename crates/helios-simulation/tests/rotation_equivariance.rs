//! End-to-end 90/180/270-degree gantry rotation-equivariance tests for
//! [`accumulate_delivered_dose_anisotropic`] (#276).

use aequitas::systems::si::{
    quantities::{Angle, EnergyPerArea, Length},
    units::{Centimeter, Millimeter, Radian},
};
use eunomia::assert_relative_eq;
use helios_domain::{Volume, VoxelGrid};
use helios_math::Point3;
use helios_simulation::{
    accumulate_delivered_dose_anisotropic, BeamGeometry, CollapsedCone, DeliveryFrame,
};

fn uniform_cube(mu_val: f64) -> Volume<f64> {
    let grid = VoxelGrid::axis_aligned(
        [9, 9, 9],
        [Length::from_unit::<Millimeter>(2.0); 3],
        Point3::new(0.0, 0.0, 0.0),
    )
    .expect("valid cube grid");
    Volume::from_shape_fn(grid, |_| mu_val)
}

fn central_frame(gantry_angle_rad: f64) -> DeliveryFrame<f64> {
    DeliveryFrame {
        projection: 0,
        gantry_angle_rad: Angle::from_unit::<Radian>(gantry_angle_rad),
        couch: Length::from_unit::<Millimeter>(8.0),
        leaf_fluence: vec![EnergyPerArea::from_base(1.0)],
    }
}

#[test]
fn anisotropic_delivered_dose_is_equivariant_at_quarter_turns() {
    let mu = uniform_cube(0.05);
    let geom = BeamGeometry::Parallel {
        standoff: Length::from_unit::<Millimeter>(500.0),
    };
    let cone = CollapsedCone::forward_peaked(
        Length::from_unit::<Centimeter>(0.1),
        Length::from_unit::<Centimeter>(1.0),
        Length::from_unit::<Centimeter>(0.3),
        Length::from_unit::<Centimeter>(0.2),
        3,
        3,
        2,
    );
    let leaf_width = Length::from_unit::<Millimeter>(2.0);
    let step = Length::from_unit::<Millimeter>(0.25);

    let d0 = accumulate_delivered_dose_anisotropic(
        &[central_frame(0.0)],
        &mu,
        geom,
        leaf_width,
        step,
        &cone,
    )
    .expect("gantry 0 dose succeeds");

    let pi = std::f64::consts::PI;
    for (turn, angle) in [(1usize, pi * 0.5), (2, pi), (3, pi * 1.5)] {
        let dose = accumulate_delivered_dose_anisotropic(
            &[central_frame(angle)],
            &mu,
            geom,
            leaf_width,
            step,
            &cone,
        )
        .expect("quarter-turn dose succeeds");

        assert_relative_eq!(dose.sum(), d0.sum(), max_relative = 1e-12);
        for i in 0..9 {
            for j in 0..9 {
                let (bi, bj) = match turn {
                    1 => (j, 8 - i),
                    2 => (8 - i, 8 - j),
                    _ => (8 - j, i),
                };
                for k in 0..9 {
                    let got = dose.get(i, j, k).expect("in bounds");
                    let want = d0.get(bi, bj, k).expect("in bounds");
                    assert_relative_eq!(got, want, epsilon = 1e-12);
                }
            }
        }
    }
}
