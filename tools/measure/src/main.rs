// SPDX-License-Identifier: GPL-3.0-or-later

use contour_math::{cells, triangles::Triangles, Vec3};
use contour_weights::{
    influence::blended,
    weld::{smooth, Shape},
    Weighted,
};
use std::hint::black_box;
use std::time::Instant;

fn measure<T>(name: &str, loops: usize, mut run: impl FnMut() -> T) {
    black_box(run());
    let mut samples = [0.0; 11];
    for time in &mut samples {
        let start = Instant::now();
        for _ in 0..loops {
            black_box(run());
        }
        *time = start.elapsed().as_secs_f64() * 1e6 / loops as f64;
    }
    samples.sort_by(f64::total_cmp);
    println!("{name:25} {:12.4} us", samples[samples.len() / 2]);
}

fn grid(side: u32) -> (Vec<Vec3>, Vec<u32>) {
    let v = (0..side * side).map(|i| [f64::from(i % side), f64::from(i / side), 0.0]).collect();
    let t = (0..side * side - side)
        .filter(|i| i % side + 1 < side)
        .flat_map(|i| [i, i + 1, i + side, i + 1, i + side + 1, i + side])
        .collect();
    (v, t)
}

fn main() {
    for n in [8, 512] {
        let pairs = (0..n).map(|i| ((i * 37) % n, ((i * 19) % 23 + 1) as f64)).collect::<Vec<_>>();
        let mut out = Vec::new();
        measure(&format!("heaviest {n} to 8"), if n == 8 { 50000 } else { 30 }, || {
            let loss = contour_skin::heaviest(black_box(pairs.iter().copied()), 8, &mut out);
            black_box(&out);
            loss
        });
        if n == 8 {
            measure("bytes 8", 50000, || {
                let mut b = [0; 8];
                contour_skin::bytes(black_box(&pairs), &mut b);
                b
            });
        }
    }
    let (v, t) = grid(8);
    let small = Shape::of(&[Weighted { positions: &v, indices: &t, normals: &[], weights: &[] }]).0;
    let initial = (0..v.len()).map(|i| blended([(i % 4, 1.)].into_iter())).collect::<Vec<_>>();
    measure("smooth 64 x 3", 40, || smooth(&small, black_box(&initial), 3));
    let (v, t) = grid(24);
    let shape = Shape::of(&[Weighted { positions: &v, indices: &t, normals: &[], weights: &[] }]).0;
    let weights = (0..v.len()).map(|i| blended([(i % 4, 1.)].into_iter())).collect::<Vec<_>>();
    measure("smooth 576 x 3", 12, || smooth(&shape, black_box(&weights), 3));
    let (v, t) = grid(100);
    let centres = t.as_chunks::<3>().0.iter().map(|tri| tri.map(|i| v[i as usize])).collect::<Vec<_>>();
    measure("tree 19602", 3, || Triangles::new(black_box(centres.clone())));
    let cells = cells::Cells::points(v.iter().map(|&p| cells::key(p, 1.)));
    measure("radius 40 grid", 2, || {
        let mut found = 0;
        cells.within(1., &v, [50., 50., 0.], 40., |_, _| found += 1);
        found
    });
    measure("brush 10000", 5, || contour_sculpt::falloff(&v, &t, 5050, 6.0));
    let surface =
        contour_delta_mush::Surface::new(&v, t.as_chunks::<3>().0, contour_delta_mush::Smoothing { reach: 0. });
    measure("normals 10000", 25, || surface.normals(black_box(&v)));
    #[cfg(feature = "reused-brush")]
    {
        let mut brush = contour_sculpt::Brush::new(&v, &t);
        measure("brush reused 10000", 500, || {
            let hits = brush.sample(black_box(5050), 6.);
            black_box(hits).len()
        });
    }
}
