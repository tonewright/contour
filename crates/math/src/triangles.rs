// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Nearest-point queries over a hierarchy of triangle bounding boxes.

use crate::{closest, dot, sub, Vec3};

const ACROSS: f64 = 64.0;
const MIN_TRIANGLE_WIDTH: f64 = 1e-6;
const LEAF: usize = 4;
// Median splits need at most 32 levels for u32 indices, with one pending sibling per level.
const DEPTH: usize = 64;

#[derive(Debug, Clone)]
struct Node {
    low: Vec3,
    high: Vec3,
    start: u32,
    count: u32,
}

/// Triangle index for nearest-point queries.
#[derive(Debug, Clone)]
pub struct Triangles {
    corners: Vec<[Vec3; 3]>,
    width: f64,
    nodes: Vec<Node>,
    order: Vec<u32>,
}

/// Projection onto a triangle in the input mesh.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    /// Index into the original input, including any skipped triangles.
    pub triangle: usize,
    /// Barycentric weights in corner order.
    pub shares: [f64; 3],
    /// Euclidean distance from the query in input units.
    pub distance: f64,
}

fn usable(t: &[Vec3; 3]) -> bool {
    t.iter().flatten().all(|v| v.is_finite())
}

fn span(t: &[Vec3; 3], axis: usize) -> (f64, f64) {
    t.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p[axis]), hi.max(p[axis])))
}

fn grown(nodes: &mut Vec<Node>, order: &mut [u32], start: usize, corners: &[[Vec3; 3]]) {
    let spans: [(f64, f64); 3] = std::array::from_fn(|a| {
        order
            .iter()
            .map(|&t| span(&corners[t as usize], a))
            .fold((f64::INFINITY, f64::NEG_INFINITY), |w, s| (w.0.min(s.0), w.1.max(s.1)))
    });
    let at = nodes.len();
    nodes.push(Node {
        low: spans.map(|s| s.0),
        high: spans.map(|s| s.1),
        start: start as u32,
        count: order.len() as u32,
    });
    if order.len() <= LEAF {
        return;
    }
    let axis = (0..3).max_by(|&a, &b| (spans[a].1 - spans[a].0).total_cmp(&(spans[b].1 - spans[b].0))).unwrap_or(0);
    let centre = |t: u32| corners[t as usize].iter().map(|p| p[axis]).sum::<f64>();
    let middle = order.len() / 2;
    order.select_nth_unstable_by(middle, |&a, &b| centre(a).total_cmp(&centre(b)).then(a.cmp(&b)));
    let (left, right) = order.split_at_mut(middle);
    nodes[at].count = 0;
    grown(nodes, left, start, corners);
    nodes[at].start = nodes.len() as u32;
    grown(nodes, right, start + middle, corners);
}

fn gap(p: Vec3, low: Vec3, high: Vec3) -> f64 {
    (0..3).map(|a| (low[a] - p[a]).max(p[a] - high[a]).max(0.0).powi(2)).sum()
}

fn away(p: Vec3, node: &Node) -> f64 {
    gap(p, node.low, node.high)
}

/// Axis-aligned bounding box for pruning distance queries.
#[derive(Debug, Clone, Copy)]
pub struct Bounds {
    low: Vec3,
    high: Vec3,
}

impl Bounds {
    /// Bound the supplied points. Empty input yields a box that matches no queries.
    pub fn round(points: impl Iterator<Item = Vec3>) -> Bounds {
        let (low, high) = points.fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(lo, hi), p| {
            (std::array::from_fn(|a| lo[a].min(p[a])), std::array::from_fn(|a| hi[a].max(p[a])))
        });
        Bounds { low, high }
    }

    /// Whether `p` lies within `reach` of the box, its faces included.
    pub fn reaches(&self, p: Vec3, reach: f64) -> bool {
        reach >= 0.0 && self.low[0] <= self.high[0] && gap(p, self.low, self.high).sqrt() <= reach
    }
}

impl Triangles {
    /// Build the index, ignoring triangles with nonfinite coordinates.
    pub fn new(corners: Vec<[Vec3; 3]>) -> Triangles {
        let mut order = Vec::with_capacity(corners.len());
        let mut widths = Vec::with_capacity(corners.len());
        for (i, t) in corners.iter().enumerate().filter(|(_, t)| usable(t)) {
            order.push(i as u32);
            let width = (0..3).map(|a| span(t, a)).map(|(lo, hi)| hi - lo).fold(0.0, f64::max);
            if width > 0.0 {
                widths.push(width);
            }
        }
        let count = widths.len();
        // Use unit scale when no triangle has positive width.
        let median = if count == 0 { 1.0 } else { *widths.select_nth_unstable_by(count / 2, f64::total_cmp).1 };
        drop(widths);
        let mut nodes = Vec::with_capacity(order.len());
        if !order.is_empty() {
            grown(&mut nodes, &mut order, 0, &corners);
        }
        let extent = nodes.first().map_or(0.0, |root| sub(root.high, root.low).into_iter().fold(0.0, f64::max));
        let width = median.max(extent / ACROSS).max(MIN_TRIANGLE_WIDTH);
        Triangles { corners, width, nodes, order }
    }

    /// Estimate mesh scale using the larger of the median triangle width and 1/64 of the total extent.
    pub fn width(&self) -> f64 {
        self.width
    }

    /// Find the nearest projection accepted by `keep` within `reach`. The callback receives
    /// the original triangle index and barycentric weights. Ties favour the lowest triangle
    /// index. Returns `None` if no projection qualifies.
    pub fn nearest(&self, p: Vec3, reach: f64, keep: impl Fn(usize, [f64; 3]) -> bool) -> Option<Point> {
        let mut best: Option<Point> = None;
        let root = self.nodes.first()?;
        if reach.is_nan() || reach < 0.0 {
            return None;
        }
        // Squaring a rounded distance can exclude another triangle tied at that distance.
        let mut limit = reach.next_up().powi(2);
        let mut stack = [(0u32, 0.0); DEPTH];
        stack[0].1 = away(p, root);
        let mut top = 1;
        while top > 0 {
            top -= 1;
            let (at, near) = stack[top];
            if near > limit {
                continue;
            }
            let node = &self.nodes[at as usize];
            if node.count == 0 {
                let (a, b) = (at + 1, node.start);
                let (to_a, to_b) = (away(p, &self.nodes[a as usize]), away(p, &self.nodes[b as usize]));
                (stack[top], stack[top + 1]) =
                    if to_a <= to_b { ((b, to_b), (a, to_a)) } else { ((a, to_a), (b, to_b)) };
                top += 2;
                continue;
            }
            for &t in &self.order[node.start as usize..(node.start + node.count) as usize] {
                let t = t as usize;
                let (q, shares) = closest(p, self.corners[t]);
                let d = sub(q, p);
                let distance = dot(d, d).sqrt();
                let nearer = best.is_none_or(|b| distance.total_cmp(&b.distance).then(t.cmp(&b.triangle)).is_lt());
                if distance.is_finite() && distance <= reach && nearer && keep(t, shares) {
                    best = Some(Point { triangle: t, shares, distance });
                    limit = distance.next_up().powi(2);
                }
            }
        }
        best
    }
}

#[cfg(test)]
mod tests;
