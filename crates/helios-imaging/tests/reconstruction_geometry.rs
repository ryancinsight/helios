//! Public API contracts with closed-form sampling and normalization oracles.
use aequitas::systems::si::{
    quantities::{Angle, Length},
    units::{Millimeter, Radian},
};
use helios_domain::{Volume, VoxelGrid};
use helios_imaging::{
    filtered_back_projection, parallel_beam_radon, sirt_reconstruction, Sinogram,
};
use helios_math::{GeometryScalar, Point3, ShippedScalar};
use helios_quantities::HeliosError;

fn invalid<V>(v: Result<V, HeliosError>, field: &str) {
    assert!(
        matches!(v.err(),Some(HeliosError::InvalidDomainValue{field:f,..}) if f==field),
        "expected domain error for {field}"
    );
}

fn contracts<T: ShippedScalar + GeometryScalar>() {
    let cast = <T as helios_math::FloatElement>::from_f64;
    let mm = |x| Length::from_unit::<Millimeter>(cast(x));
    let rad = |x| Angle::from_unit::<Radian>(cast(x));
    let zero = cast(0.);
    let grid = VoxelGrid::axis_aligned([5, 5, 1], [mm(1.); 3], Point3::new(zero, zero, zero))
        .expect("grid");
    let unit = Volume::from_shape_fn(grid, |_| cast(1.));
    let angles = [rad(0.), rad(core::f64::consts::FRAC_PI_2)];
    let det = [mm(-1.), mm(0.), mm(1.)];
    let make = |views: &[Angle<T>], offsets: &[Length<T>]| {
        Sinogram::from_readings(
            views.to_vec(),
            offsets.to_vec(),
            vec![zero; views.len() * offsets.len()],
        )
    };
    let sirt = |sino: &Sinogram<T>| sirt_reconstruction(sino, &grid, mm(20.), mm(0.5), 1, cast(1.));
    for value in [f64::NAN, f64::NEG_INFINITY, f64::INFINITY] {
        invalid(make(&[rad(value)], &det), "sinogram.angle_rad");
        invalid(make(&angles, &[mm(value)]), "sinogram.offset_mm");
        invalid(
            parallel_beam_radon(&unit, &[rad(value)], &det, mm(20.), mm(0.5)),
            "sinogram.angle_rad",
        );
    }
    for (views, offsets) in [(&angles[..0], &det[..]), (&angles[..], &det[..0])] {
        invalid(make(views, offsets), "sinogram.dimensions");
        invalid(
            parallel_beam_radon(&unit, views, offsets, mm(20.), mm(0.5)),
            "sinogram.dimensions",
        );
    }
    for value in [0., -1., f64::NAN, f64::INFINITY] {
        invalid(
            parallel_beam_radon(&unit, &angles, &det, mm(20.), mm(value)),
            "radon.step_mm",
        );
        invalid(
            parallel_beam_radon(&unit, &angles, &det, mm(value), mm(0.5)),
            "radon.source_distance_mm",
        );
    }
    let single =
        parallel_beam_radon(&unit, &angles[..1], &det[..1], mm(20.), mm(0.5)).expect("single ray");
    assert!((single.get(0, 0) - cast(0.4)).abs() < cast(2e-6)); // 4 mm of unit attenuation.
    invalid(
        filtered_back_projection(&single, &grid),
        "reconstruction.detectors",
    );
    invalid(sirt(&single), "reconstruction.detectors");
    for (offsets, field) in [
        (vec![mm(0.), mm(0.)], "reconstruction.pitch_mm"),
        (
            vec![mm(-1.), mm(0.), mm(0.), mm(1.)],
            "reconstruction.offset_mm",
        ),
        (vec![mm(-1.), mm(0.), mm(1.1)], "reconstruction.offset_mm"),
        (vec![mm(-1.), mm(1.), mm(0.)], "reconstruction.offset_mm"),
    ] {
        let sino = parallel_beam_radon(&unit, &angles, &offsets, mm(20.), mm(0.5))
            .expect("independent rays");
        invalid(filtered_back_projection(&sino, &grid), field);
        invalid(sirt(&sino), field);
    }
    let limited = [rad(0.18), rad(0.33), rad(0.9)];
    for views in [
        &limited[..],
        &angles[..1],
        &[rad(0.), rad(core::f64::consts::PI)],
    ] {
        let sino = make(views, &det).expect("valid exposure list");
        invalid(
            filtered_back_projection(&sino, &grid),
            if views.len() == 1 {
                "fbp.angles"
            } else {
                "fbp.angle_rad"
            },
        );
        assert!(sirt(&sino).is_ok());
    }
    let sino = make(&angles, &det)
        .expect("valid acquisition")
        .map_readings(|_| cast(f64::NAN));
    invalid(
        filtered_back_projection(&sino, &grid),
        "reconstruction.reading",
    );
    invalid(sirt(&sino), "reconstruction.reading");
    // Two orthogonal rows with one unit sample at sino=0. At the centre only h[0]
    // contributes: π * Δs * 1/(4Δs²), with Δs = 0.1 cm.
    for offsets in [det, [det[2], det[1], det[0]]] {
        let sino = Sinogram::from_readings(
            vec![angles[1], angles[0]],
            offsets.to_vec(),
            vec![zero, cast(1.), zero, zero, cast(1.), zero],
        )
        .expect("calibrated rows");
        let volume = filtered_back_projection(&sino, &grid).expect("full half turn");
        assert!(
            (volume.get(2, 2, 0).expect("centre") - cast(core::f64::consts::PI * 2.5)).abs()
                < cast(2e-5)
        );
    }
    // One SIRT iteration on views single vertical view: chord = 0.4 cm,
    // column normalization = 1 inside footprint. Interpolate views ramp, including
    // both detector endpoints. The outside bins must stay zero.
    for reversed in [false, true] {
        let mut offsets = [mm(-1.), mm(1.)];
        let mut readings = [cast(0.8), cast(2.4)];
        if reversed {
            offsets.reverse();
            readings.reverse();
        }
        let sino = Sinogram::from_readings(vec![rad(0.)], offsets.to_vec(), readings.to_vec())
            .expect("valid ramp");
        let volume = sirt(&sino).expect("one-view update");
        for (i, expected) in [0., 2., 4., 6., 0.].into_iter().enumerate() {
            assert!((volume.get(i, 2, 0).expect("in grid") - cast(expected)).abs() < cast(2e-5));
        }
    }
}
#[test]
fn geometry_f32() {
    contracts::<f32>();
}
#[test]
fn geometry_f64() {
    contracts::<f64>();
}

#[test]
fn quarter_turn_permutation_preserves_the_signed_ray_data() {
    let mm = Length::<f64>::from_unit::<Millimeter>;
    let rad = Angle::<f64>::from_unit::<Radian>;
    let ds: Vec<_> = (-3..=3).map(f64::from).map(mm).collect();
    let grid =
        VoxelGrid::axis_aligned([5, 5, 1], [mm(0.5); 3], Point3::new(0., 0., 0.)).expect("grid");
    let make = |order: [u8; 4], flip: bool| {
        let mut a = Vec::new();
        let mut rows = Vec::new();
        for index in order {
            let theta = 0.25 + f64::from(index) * core::f64::consts::FRAC_PI_4;
            let reverse = flip && index % 2 == 0;
            a.push(rad(if reverse {
                theta + core::f64::consts::PI
            } else {
                theta
            }));
            for j in -3..=3 {
                let u =
                    f64::from(if reverse { -j } else { j }) - 0.3 * theta.cos() + 0.8 * theta.sin();
                rows.push((-u * u).exp());
            }
        }
        Sinogram::from_readings(a, ds.clone(), rows).expect("valid geometry")
    };
    let orig = filtered_back_projection(&make([0, 1, 2, 3], false), &grid).expect("complete");
    let perm = filtered_back_projection(&make([2, 0, 3, 1], true), &grid).expect("complete");
    for (&a, &b) in orig.as_slice().iter().zip(perm.as_slice()) {
        assert!((a - b).abs() < 1e-13);
    }
}

#[test]
fn reject_unrepresentable_filter_and_nonfinite_iteration() {
    let mm = Length::<f64>::from_unit::<Millimeter>;
    let rad = Angle::<f64>::from_unit::<Radian>;
    let angles = vec![rad(0.), rad(core::f64::consts::FRAC_PI_2)];
    let grid =
        VoxelGrid::axis_aligned([5, 5, 1], [mm(1.); 3], Point3::new(0., 0., 0.)).expect("grid");
    let narrow = Sinogram::from_readings(angles.clone(), vec![mm(0.), mm(1e-200)], vec![0.; 4])
        .expect("finite coordinates");
    invalid(filtered_back_projection(&narrow, &grid), "fbp.pitch_cm");
    let s = Sinogram::from_readings(angles, vec![mm(-1.), mm(1.)], vec![f64::MAX; 4])
        .expect("finite data");
    invalid(
        sirt_reconstruction(&s, &grid, mm(20.), mm(0.5), 1, 1.),
        "sirt.residual",
    );
    for relaxation in [0., 2., -1., f64::INFINITY, f64::NAN] {
        invalid(
            sirt_reconstruction(&s, &grid, mm(20.), mm(0.5), 0, relaxation),
            "sirt.relaxation",
        );
    }
    let grid = VoxelGrid::axis_aligned([5, 5, 1], [mm(1.); 3], Point3::new(f64::NAN, 0., 0.))
        .expect("grid constructor accepts nonfinite origin");
    invalid(filtered_back_projection(&s, &grid), "grid.extent_mm");
    let grid = VoxelGrid::axis_aligned([5, 5, 3], [mm(1.); 3], Point3::new(0., 0., 0.))
        .expect("multi-slice grid");
    invalid(
        filtered_back_projection(&s, &grid),
        "reconstruction.axial_grid",
    );
}
