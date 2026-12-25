// SPDX-License-Identifier: GPL-3.0-or-later

//! Transfer weights from one triangle, limit influences and pose the target.
use contour_math::{mesh, Affine};
use contour_weights::seam::Surface;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = [[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]];
    let corners = mesh::validate(&source, &[0, 1, 2])?;
    let weights = vec![vec![(0, 1.)], vec![(1, 1.)], vec![(2, 1.)]];
    let surface = Surface::new(&source, vec![[0., 0., 1.]; 3], corners.to_vec(), weights, 0.1, 0.5);

    let target = [0.25, 0.25, 0.0];
    let hit = surface.under(target, [0., 0., 1.]).ok_or("no source triangle within reach")?;
    assert!(hit.faces);
    let mut kept = Vec::new();
    let loss = contour_skin::heaviest(hit.weights.get().iter().copied(), 2, &mut kept);
    assert_eq!(loss, 0.25);
    let mut bytes = [0; 2];
    contour_skin::bytes(&kept, &mut bytes);
    assert_eq!(bytes, [170, 85]);

    let lifted = Affine { t: [0., 0., 3.], ..Affine::IDENTITY };
    let moved = contour_skin::posed(target, &kept, |bone| (bone == 1).then_some((lifted.m, lifted.t)));
    assert_eq!(moved, [0.25, 0.25, 1.0]);
    println!("Packed {bytes:?}, discarded {loss}, moved to {moved:?}");
    Ok(())
}
