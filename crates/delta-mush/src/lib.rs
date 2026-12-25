// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Delta mush (Mancewicz, Derksen, Rijpkema and Wilson, *Delta Mush*, 2014): a posed mesh smoothed over its surface,
//! and each vertex's offset from its smoothed rest, carried in the smoothed surface's frame, laid back on it, which
//! gives back the volume blended skinning loses where a joint bends. The smoothing is implicit, one solve of
//! `(I + t·L)·s = p` over the mesh's graph Laplacian `L`, factored once a surface. Vertices at one point, as a seam
//! splits them, are smoothed as one. Nothing here knows about bones.

use std::collections::HashMap;

use contour_math::weld::near_key;
use contour_math::{add, cross, dot, inverse, mat_mul, norm, scale, sub, unit, Mat3, Vec3};
use contour_sparse::Cholesky;

/// How far a mesh is smoothed: about `reach` across, in the mesh's units, measured by its median edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Smoothing {
    /// Smoothing length in the same units as the positions. Zero disables smoothing.
    pub reach: f64,
}

/// A mesh's surface read for delta mush: its points welded, their neighbours over its triangles, and its smoothing
/// factored.
pub struct Surface {
    of: Vec<u32>,
    starts: Vec<u32>,
    around: Vec<u32>,
    triangles: Vec<[u32; 3]>,
    smoothing: Option<Cholesky>,
}

/// A rest of a [`Surface`]: each point's offset from its smoothed rest in that surface's frame.
pub struct Mush<'a> {
    surface: &'a Surface,
    towards: Vec<Option<u32>>,
    offsets: Vec<Option<Vec3>>,
}

type Frame = [Vec3; 3];

/// A [`Surface`] at a rest, read for the slopes of fields across it.
pub struct Slopes<'a> {
    surface: &'a Surface,
    at: Vec<Vec3>,
    inverses: Vec<Option<Mat3>>,
}

/// A field across a [`Slopes`]' surface, one value a vertex, read for its slope at a vertex.
pub struct Slope<'s, 'a> {
    slopes: &'s Slopes<'a>,
    by: Vec<Vec3>,
}

impl Surface {
    /// The surface of a mesh at `rest`, `triangles` indexing it, smoothed by `smoothing`.
    pub fn new(rest: &[Vec3], triangles: &[[u32; 3]], smoothing: Smoothing) -> Surface {
        let mut points: HashMap<contour_math::weld::Key, u32> = HashMap::with_capacity(rest.len());
        let of: Vec<u32> = rest
            .iter()
            .map(|&p| {
                let next = points.len() as u32;
                *points.entry(near_key(p)).or_insert(next)
            })
            .collect();
        let count = points.len();
        let triangles: Vec<[u32; 3]> = triangles
            .iter()
            .filter_map(|t| {
                let [Some(a), Some(b), Some(c)] = t.map(|v| of.get(v as usize).copied()) else { return None };
                (a != b && b != c && a != c).then_some([a, b, c])
            })
            .collect();
        let mut edges: Vec<(u32, u32)> =
            triangles.iter().flat_map(|&[a, b, c]| [(a, b), (b, a), (b, c), (c, b), (c, a), (a, c)]).collect();
        edges.sort_unstable();
        edges.dedup();
        let mut starts = vec![0u32; count + 1];
        edges.iter().for_each(|e| starts[e.0 as usize + 1] += 1);
        (0..count).for_each(|p| starts[p + 1] += starts[p]);
        let around = edges.iter().map(|e| e.1).collect();
        let mut surface = Surface { of, starts, around, triangles, smoothing: None };
        let at = surface.welded(rest);
        let mut lengths: Vec<f64> =
            edges.iter().filter(|e| e.0 < e.1).map(|e| norm(sub(at[e.0 as usize], at[e.1 as usize]))).collect();
        let middle = lengths.len() / 2;
        let edge = if lengths.is_empty() { 0.0 } else { *lengths.select_nth_unstable_by(middle, f64::total_cmp).1 };
        if edge > 0.0 && smoothing.reach != 0.0 {
            let t = (smoothing.reach / edge).powi(2);
            let mut lower: Vec<(usize, usize, f64)> =
                (0..count).map(|p| (p, p, 1.0 + t * surface.neighbours(p).len() as f64)).collect();
            lower.extend(edges.iter().filter(|e| e.0 > e.1).map(|e| (e.0 as usize, e.1 as usize, -t)));
            surface.smoothing = Cholesky::factor(count, &lower);
        }
        surface
    }

    /// The surface at `rest`, one position a vertex of the mesh, read for delta mush.
    ///
    /// # Panics
    /// Panics if the input length differs from the original vertex count.
    pub fn mush(&self, rest: &[Vec3]) -> Mush<'_> {
        let at = self.welded(rest);
        let smoothed = self.smoothed(&at);
        let normals = self.point_normals(&smoothed);
        let towards: Vec<Option<u32>> = (0..at.len()).map(|p| self.squarest(&smoothed, p, normals[p])).collect();
        let frame = |p: usize| Surface::frame(&smoothed, p, normals[p], towards[p]);
        let offsets =
            (0..at.len()).map(|p| frame(p).map(|f| f.map(|axis| dot(axis, sub(at[p], smoothed[p]))))).collect();
        Mush { surface: self, towards, offsets }
    }

    /// The surface's unit normal at each vertex of `at`, one position a vertex of the mesh, by its triangles' areas
    /// round its point; zero where it has none.
    ///
    /// # Panics
    /// Panics if the input length differs from the original vertex count.
    pub fn normals(&self, at: &[Vec3]) -> Vec<Vec3> {
        assert_eq!(at.len(), self.of.len(), "expected one position per rest vertex");
        let mut normals = if self.of.len() == self.starts.len() - 1 {
            self.point_normals(at)
        } else {
            self.point_normals(&self.welded(at))
        };
        for normal in &mut normals {
            *normal = unit(*normal).unwrap_or_default();
        }
        if normals.len() == at.len() {
            normals
        } else {
            self.of.iter().map(|&p| normals[p as usize]).collect()
        }
    }

    /// The surface at `rest` read for the slopes of fields across it.
    ///
    /// # Panics
    /// Panics if the input length differs from the original vertex count.
    pub fn slopes(&self, rest: &[Vec3]) -> Slopes<'_> {
        let at = self.welded(rest);
        let normals = self.point_normals(&at);
        let inverses = (0..at.len()).map(|p| self.spread(&at, p, normals[p])).collect();
        Slopes { surface: self, at, inverses }
    }

    fn spread(&self, at: &[Vec3], p: usize, normal: Vec3) -> Option<Mat3> {
        let n = unit(normal)?;
        let (mut spread, mut lengths) = ([[0.0; 3]; 3], 0.0);
        for &q in self.neighbours(p) {
            let e = sub(at[q as usize], at[p]);
            lengths += dot(e, e);
            (0..3).for_each(|r| (0..3).for_each(|c| spread[r][c] += e[r] * e[c]));
        }
        let mean = lengths / self.neighbours(p).len().max(1) as f64;
        (0..3).for_each(|r| (0..3).for_each(|c| spread[r][c] += mean * n[r] * n[c]));
        inverse(&spread)
    }

    fn welded(&self, positions: &[Vec3]) -> Vec<Vec3> {
        assert_eq!(positions.len(), self.of.len(), "expected one value per rest vertex");
        let count = self.starts.len() - 1;
        if count == positions.len() {
            return positions.to_vec();
        }
        let (mut sums, mut counts) = (vec![[0.0; 3]; count], vec![0u32; count]);
        for (&v, &p) in positions.iter().zip(&self.of) {
            sums[p as usize] = add(sums[p as usize], v);
            counts[p as usize] += 1;
        }
        for (sum, n) in sums.iter_mut().zip(counts) {
            *sum = scale(*sum, 1.0 / f64::from(n));
        }
        sums
    }

    fn neighbours(&self, p: usize) -> &[u32] {
        &self.around[self.starts[p] as usize..self.starts[p + 1] as usize]
    }

    fn smoothed(&self, at: &[Vec3]) -> Vec<Vec3> {
        self.smoothing.as_ref().map_or_else(|| at.to_vec(), |s| s.solve(at))
    }

    fn point_normals(&self, at: &[Vec3]) -> Vec<Vec3> {
        let mut normals = vec![[0.0; 3]; at.len()];
        for &[a, b, c] in &self.triangles {
            let (pa, pb, pc) = (at[a as usize], at[b as usize], at[c as usize]);
            let n = cross(sub(pb, pa), sub(pc, pa));
            [a, b, c].iter().for_each(|&v| normals[v as usize] = add(normals[v as usize], n));
        }
        normals
    }

    fn squarest(&self, at: &[Vec3], p: usize, normal: Vec3) -> Option<u32> {
        let n = unit(normal)?;
        let across = |&q: &u32| {
            let edge = sub(at[q as usize], at[p]);
            norm(sub(edge, scale(n, dot(n, edge))))
        };
        self.neighbours(p).iter().max_by(|a, b| across(a).total_cmp(&across(b))).copied()
    }

    fn frame(at: &[Vec3], p: usize, normal: Vec3, towards: Option<u32>) -> Option<Frame> {
        let n = unit(normal)?;
        let edge = sub(at[towards? as usize], at[p]);
        let t = unit(sub(edge, scale(n, dot(n, edge))))?;
        Some([t, cross(n, t), n])
    }
}

impl Mush<'_> {
    /// The mesh `posed`, one position a vertex, with the volume its skinning lost given back: a vertex no frame can be
    /// read for, by no triangle or a flat neighbourhood, stays where it was posed.
    ///
    /// # Panics
    /// Panics if the input length differs from the original vertex count.
    pub fn posed(&self, posed: &[Vec3]) -> Vec<Vec3> {
        let surface = self.surface;
        let at = surface.welded(posed);
        let smoothed = surface.smoothed(&at);
        let normals = surface.point_normals(&smoothed);
        let mushed: Vec<Vec3> = (0..at.len())
            .map(|p| match (Surface::frame(&smoothed, p, normals[p], self.towards[p]), self.offsets[p]) {
                (Some(f), Some(o)) => (0..3).fold(smoothed[p], |sum, k| add(sum, scale(f[k], o[k]))),
                _ => at[p],
            })
            .collect();
        posed.iter().zip(&surface.of).map(|(&v, &p)| add(mushed[p as usize], sub(v, at[p as usize]))).collect()
    }
}

impl<'a> Slopes<'a> {
    /// `field`, one value a vertex of the surface, read for its slopes.
    ///
    /// # Panics
    /// Panics if the input length differs from the original vertex count.
    pub fn of(&self, field: &[Vec3]) -> Slope<'_, 'a> {
        Slope { slopes: self, by: self.surface.welded(field) }
    }
}

impl Slope<'_, '_> {
    /// The field's Jacobian at `vertex` across the surface, by least squares over its point's neighbours, with nothing
    /// along its normal; where they span no plane, the mean of its neighbours' that do, else zero.
    pub fn at(&self, vertex: usize) -> Mat3 {
        let surface = self.slopes.surface;
        let Some(&p) = surface.of.get(vertex) else { return [[0.0; 3]; 3] };
        let p = p as usize;
        if let Some(j) = self.point(p) {
            return j;
        }
        let around: Vec<Mat3> = surface.neighbours(p).iter().filter_map(|&q| self.point(q as usize)).collect();
        let share = 1.0 / around.len().max(1) as f64;
        around.iter().fold([[0.0; 3]; 3], |s, j| std::array::from_fn(|r| add(s[r], scale(j[r], share))))
    }

    fn point(&self, p: usize) -> Option<Mat3> {
        let (at, by) = (&self.slopes.at, &self.by);
        let mut moved = [[0.0; 3]; 3];
        for &q in self.slopes.surface.neighbours(p) {
            let (e, d) = (sub(at[q as usize], at[p]), sub(by[q as usize], by[p]));
            (0..3).for_each(|r| (0..3).for_each(|c| moved[r][c] += d[r] * e[c]));
        }
        Some(mat_mul(&moved, self.slopes.inverses[p].as_ref()?))
    }
}

#[cfg(test)]
mod tests;
