//! Compare the shared search with an exhaustive world-space calculation.

use aequitas::systems::si::{
    quantities::{AbsorbedDose, Length},
    units::Millimeter,
};
use helios_analysis::{gamma_index_3d, gamma_index_3d_local, gamma_pass_rate};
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
            // The ordinary-scale oracle deliberately retains the previous
            // operation order. The stable scorer need not be bit-identical.
            for (&got, &want) in actual.as_slice().iter().zip(expected.as_slice()) {
                assert!(
                    (got - want).abs() <= T::EPSILON * T::from_count(32) * want.max_scalar(one)
                );
            }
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

// Dyadic fixtures have analytically exact normalized dose ratios. They
// exercise the public API rather than repeating the production scorer.
fn verify_numeric_range<T: ShippedScalar>(exponent: i32, top_exponent: i32) {
    let zero = T::from_count(0);
    let one = T::from_count(1);
    let two = T::from_count(2);
    let quarter = T::from_count_reciprocal(4);
    let criterion = T::from_count_reciprocal(32);
    let increment = T::from_count_reciprocal(128);
    let length = Length::from_unit::<Millimeter>(one);
    let grid = VoxelGrid::axis_aligned([1; 3], [length; 3], Point3::new(zero, zero, zero))
        .expect("valid grid");
    let check = |r: T, e: T, c: T, expected: T| {
        let reference = Volume::from_shape_fn(grid, |_| r);
        let evaluated = Volume::from_shape_fn(grid, |_| e);
        for result in [
            gamma_index_3d(
                &reference,
                &evaluated,
                c,
                length,
                AbsorbedDose::from_base(r),
                length,
            ),
            gamma_index_3d_local(
                &reference,
                &evaluated,
                c,
                length,
                AbsorbedDose::from_base(r),
                length,
            ),
        ] {
            let actual = result.expect("valid criteria").as_slice()[0];
            assert_eq!(actual, expected);
        }
    };
    for power in [-exponent, 0, exponent] {
        let scale = one.scale_binary(power);
        check(scale, scale * (one + increment), criterion, quarter);
        check(scale, scale, criterion, zero);
        // c*D underflows or overflows; the quotient itself is representable.
        check(scale, scale * two, scale, one.scale_binary(-power));
    }
    // Subtraction of finite opposite-sign operands overflows, but gamma is 2.
    let largest_power = one.scale_binary(top_exponent);
    check(largest_power, -largest_power, one, two);
}

#[test]
fn stable_dose_range_f32() {
    verify_numeric_range::<f32>(100, 127);
}

#[test]
fn stable_dose_range_f64() {
    verify_numeric_range::<f64>(700, 1023);
}

fn verify_spatial_range<T: ShippedScalar>(exponent: i32) {
    let zero = T::from_count(0);
    let one = T::from_count(1);
    let two = T::from_count(2);
    let half = T::from_count_reciprocal(2);
    let quarter = T::from_count_reciprocal(4);
    for power in [-exponent, 0, exponent] {
        let spacing = one.scale_binary(power);
        let step = Length::from_unit::<Millimeter>(spacing);
        let dta = Length::from_unit::<Millimeter>(spacing * two);
        let grid = VoxelGrid::axis_aligned([2, 1, 1], [step; 3], Point3::new(zero, zero, zero))
            .expect("valid grid");
        let reference = Volume::from_shape_fn(grid, |_| one);
        let evaluated = Volume::from_shape_fn(grid, |[i, _, _]| if i == 0 { two } else { one });
        for (radius, expected) in [
            (step, half),
            (
                Length::from_unit::<Millimeter>(spacing * half),
                T::from_count(4),
            ),
        ] {
            for result in [
                gamma_index_3d(
                    &reference,
                    &evaluated,
                    quarter,
                    dta,
                    AbsorbedDose::from_base(one),
                    radius,
                ),
                gamma_index_3d_local(
                    &reference,
                    &evaluated,
                    quarter,
                    dta,
                    AbsorbedDose::from_base(one),
                    radius,
                ),
            ] {
                let actual = result.expect("valid criteria").as_slice()[0];
                assert!((actual - expected).abs() <= T::EPSILON * T::from_count(16) * expected);
            }
        }
    }
}

#[test]
fn stable_spatial_range_f32() {
    verify_spatial_range::<f32>(100);
}

#[test]
fn stable_spatial_range_f64() {
    verify_spatial_range::<f64>(700);
}

#[test]
fn extreme_dose_pass_rate_and_invalid_candidates() {
    let unit = Length::from_unit::<Millimeter>(1.0_f32);
    let grid = VoxelGrid::axis_aligned([2, 1, 1], [unit; 3], Point3::new(0.0, 0.0, 0.0))
        .expect("valid grid");
    for scale in [1e-30_f32, 1.0, 1e21] {
        let reference = Volume::from_shape_fn(grid, |_| scale);
        for (ratio, expected_rate) in [(1.01, 0.5), (1.06, 0.0)] {
            // A NaN seed must not prevent discovering a finite neighbor, but
            // a distance-to-agreement term of one keeps that neighbor failing.
            let evaluated =
                Volume::from_shape_fn(
                    grid,
                    |[i, _, _]| {
                        if i == 0 {
                            scale * ratio
                        } else {
                            f32::NAN
                        }
                    },
                );
            let expected =
                f64::from((scale * ratio) - scale) / (f64::from(0.03_f32) * f64::from(scale));
            for result in [
                gamma_index_3d(
                    &reference,
                    &evaluated,
                    0.03,
                    unit,
                    AbsorbedDose::from_base(scale),
                    unit,
                ),
                gamma_index_3d_local(
                    &reference,
                    &evaluated,
                    0.03,
                    unit,
                    AbsorbedDose::from_base(scale),
                    unit,
                ),
            ] {
                let gamma = result.expect("valid criteria");
                assert!((f64::from(gamma.as_slice()[0]) - expected).abs() < 1e-6);
                assert!(gamma.as_slice()[1].is_finite() && gamma.as_slice()[1] > 1.0);
                assert_eq!(
                    gamma_pass_rate(&gamma, &reference, AbsorbedDose::from_base(scale)),
                    expected_rate
                );
            }
        }
        let invalid = Volume::from_shape_fn(grid, |_| f32::NAN);
        let gamma = gamma_index_3d(
            &reference,
            &invalid,
            0.03,
            unit,
            AbsorbedDose::from_base(scale),
            unit,
        )
        .expect("valid criteria");
        assert!(gamma.as_slice().iter().all(|value| *value == f32::INFINITY));
    }
}
