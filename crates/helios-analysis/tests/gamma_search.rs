//! Compare the shared search with an exhaustive world-space calculation.

use aequitas::systems::si::{
    quantities::{AbsorbedDose, Length},
    units::Millimeter,
};
use helios_analysis::{gamma_index_3d, gamma_index_3d_local};
use helios_domain::{Volume, VoxelGrid};
use helios_math::{Point3, ShippedScalar, UnitQuaternion, Vector3};
use helios_quantities::HeliosError;

fn verify_search<T: ShippedScalar>() {
    let zero = T::from_count(0);
    let one = T::from_count(1);
    let quarter = T::from_count_reciprocal(4);
    let criterion = T::from_count_reciprocal(8);
    let normalization = T::from_count(3);
    let dta = Length::from_unit::<Millimeter>(T::from_count(2));
    let radius = Length::from_unit::<Millimeter>(T::from_count(21) * criterion);
    let dta_squared = dta.in_unit::<Millimeter>() * dta.in_unit::<Millimeter>();
    let radius_squared = radius.in_unit::<Millimeter>() * radius.in_unit::<Millimeter>();
    let rotation = UnitQuaternion::try_from_rotation_columns(
        Vector3::new(zero, one, zero),
        Vector3::new(-one, zero, zero),
        Vector3::new(zero, zero, one),
        T::EPSILON * T::from_count(16),
    )
    .expect("right-handed basis");

    for shift in [zero, T::from_count(1 << 24)] {
        let grid = VoxelGrid::oriented(
            [5, 4, 4],
            [one, T::from_count(6) * quarter, T::from_count(2)]
                .map(Length::from_unit::<Millimeter>),
            Point3::new(shift, -shift, shift),
            rotation,
        )
        .expect("valid grid");
        let reference = Volume::from_shape_fn(grid, |[i, j, k]| {
            T::from_count((i + 3 * j + 5 * k) % 11 + 2) * quarter
        });
        let evaluated = Volume::from_shape_fn(grid, |[i, j, k]| {
            if [i, j, k] == [0, 3, 1] {
                T::nan()
            } else {
                T::from_count((i + 4 * j + 5 * k) % 13 + 2) * quarter
            }
        });
        for local in [false, true] {
            let actual = if local {
                gamma_index_3d_local(
                    &reference,
                    &evaluated,
                    criterion,
                    dta,
                    AbsorbedDose::from_base(one),
                    radius,
                )
            } else {
                gamma_index_3d(
                    &reference,
                    &evaluated,
                    criterion,
                    dta,
                    AbsorbedDose::from_base(normalization),
                    radius,
                )
            }
            .expect("valid gamma criteria");
            let expected = Volume::from_shape_fn(grid, |[i, j, k]| {
                let dose = reference.get(i, j, k).expect("reference voxel");
                if local && dose < one {
                    return zero;
                }
                let delta = criterion * if local { dose } else { normalization };
                let inverse_delta_squared = (delta * delta).recip();
                let reference_point = grid.voxel_center(i, j, k);
                let mut minimum = T::infinity();
                // The radius is 2.625 mm and the spacings are 1, 1.5, and 2 mm.
                // Visit the original conservative index box in full, even for
                // the translated grid where rounding can alter sphere membership.
                for ei in 0_usize..5 {
                    for ej in 0_usize..4 {
                        for ek in 0_usize..4 {
                            if ei.abs_diff(i) > 3 || ej.abs_diff(j) > 2 || ek.abs_diff(k) > 2 {
                                continue;
                            }
                            let candidate = grid.voxel_center(ei, ej, ek);
                            let squared_distance = (candidate - reference_point).norm_squared();
                            if squared_distance <= radius_squared {
                                let difference =
                                    evaluated.get(ei, ej, ek).expect("candidate voxel") - dose;
                                let value = squared_distance * dta_squared.recip()
                                    + difference * difference * inverse_delta_squared;
                                minimum = minimum.min_scalar(value);
                            }
                        }
                    }
                }
                minimum.sqrt()
            });
            assert_eq!(actual.as_slice(), expected.as_slice());
        }
    }
}

#[test]
fn pruned_search_agrees_with_exhaustive_search_in_f32() {
    verify_search::<f32>();
}

#[test]
fn pruned_search_agrees_with_exhaustive_search_in_f64() {
    verify_search::<f64>();
}

#[test]
fn unrepresentable_search_radius_returns_an_error() {
    let grid = VoxelGrid::axis_aligned(
        [2; 3],
        [Length::from_unit::<Millimeter>(1.0_f64); 3],
        Point3::new(0.0, 0.0, 0.0),
    )
    .expect("valid grid");
    let dose = Volume::from_shape_fn(grid, |_| 1.0);
    let dta = Length::from_unit::<Millimeter>(2.0);
    let radius = Length::from_unit::<Millimeter>(1e30);
    for result in [
        gamma_index_3d(
            &dose,
            &dose,
            0.03,
            dta,
            AbsorbedDose::from_base(1.0),
            radius,
        ),
        gamma_index_3d_local(
            &dose,
            &dose,
            0.03,
            dta,
            AbsorbedDose::from_base(0.5),
            radius,
        ),
    ] {
        assert!(matches!(
            result,
            Err(HeliosError::InvalidDomainValue {
                field: "gamma::search_radius",
                ..
            })
        ));
    }
}
