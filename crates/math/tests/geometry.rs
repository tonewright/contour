// SPDX-License-Identifier: GPL-3.0-or-later

use contour_math::{
    mesh::{validate, MeshError},
    *,
};

#[test]
fn topology_diagnostics_identify_the_failing_coordinate_or_index() {
    let p = [[0.; 3]; 2];
    assert!(validate(&[], &[]).unwrap().is_empty());
    assert_eq!(validate(&p, &[0, 1, 1]), Ok(&[[0, 1, 1]][..]));
    assert_eq!(validate(&p, &[0, 1]), Err(MeshError::IncompleteTriangle { indices: 2 }));
    let problem = validate(&p, &[0, 1, 0, 1, 2, 1]).unwrap_err();
    assert_eq!(problem, MeshError::OutOfBounds { offset: 4, index: 2, vertices: 2 });
    assert!(problem.to_string().contains("vertex 2"));
    for x in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        assert_eq!(validate(&[p[0], [0., x, 0.]], &[]), Err(MeshError::NonFinite { vertex: 1, axis: 1 }));
    }
}

#[test]
fn affine_rows_preserve_exact_scales_pivots_and_translation_order() {
    let a = Affine::posed(NO_TURN, [1., 2., 3.], [4., 5., 6.]);
    let rows = a.rows();
    assert_eq!(rows, [[4., 0., 0., 1.], [0., 5., 0., 2.], [0., 0., 6., 3.]]);
    assert_eq!(Affine::from_rows(&rows), a);
    let p = [2., 4., 8.];
    assert_eq!(Affine::scaled(3., p).apply(p), p);
    assert_eq!(Affine::about(a.m, p, a.t).apply(p), a.t);
    assert_eq!(Affine::scaled(0., p).inverse(), None);
}

#[test]
fn rotations_recompose_and_follow_the_short_arc() {
    let z = [0., 0., 1.];
    let x = [1., 0., 0.];
    let cases = std::env::var("CONTOUR_CASES").map_or(256, |v| v.parse::<usize>().unwrap());
    assert!(cases > 0);
    for k in 0..cases {
        let angle = (k as f64 / cases as f64 - 0.5) * 5.0;
        let q = around(z, angle);
        let half = slerp(NO_TURN, q.map(|v| -v), 0.5);
        let product = mul(around(x, 0.37), q);
        let rebuilt = mul(swing(product, z), twist(product, z));
        let m = to_matrix(product);
        let assert_close = |a: Vec3, b: Vec3| assert!(norm(sub(a, b)) < 1e-12, "case {k} gave {a:?} and {b:?}");
        assert_close(mat_vec(&to_matrix(half), x), [(angle / 2.).cos(), (angle / 2.).sin(), 0.]);
        assert_close(mat_vec(&to_matrix(rebuilt), x), mat_vec(&m, x));
        assert_close(mat_vec(&to_matrix(conjugate(product)), mat_vec(&m, x)), x);
        assert_close(spin(&to_matrix(q)), scale(z, 2. * angle.sin()));
        assert_close(orthonormal(&m).unwrap()[2], m[2]);
    }
}

#[test]
fn projection_and_reflection_agree_with_their_matrix_forms() {
    let x = [1., 0., 0.];
    let y = [0., 1., 0.];
    let z = [0., 0., 1.];
    let m = from_columns(y, z, x);
    assert_eq!(mat_vec(&m, x), y);
    assert_eq!(reflect(x, x), mat_vec(&reflection(x), x));
    assert_eq!(on_segment(x, y, z), lerp(x, y, 0.5));
    assert_eq!(on_segment(x, x, y), x);
    assert!(orthonormal(&[x, x, y]).is_none());
    assert_eq!(cells::key_single([-0.5, 0., 1.], 1.), [-1, 0, 1]);
}
