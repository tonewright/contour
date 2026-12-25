// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! The nearest point of many triangles, by a tree of boxes.

use crate::{closest, dot, sub, Vec3};

const ACROSS: f64 = 64.0;
const LEAF: usize = 4;
const DEPTH: usize = 64;

#[derive(Debug, Clone)]
struct Node {
    low: Vec3,
    high: Vec3,
    start: u32,
    count: u32,
}

/// Triangles, held in a tree of the boxes round them.
#[derive(Debug, Clone)]
pub struct Triangles {
    corners: Vec<[Vec3; 3]>,
    width: f64,
    nodes: Vec<Node>,
    order: Vec<u32>,
}

/// A point of a triangle: which, its barycentric weights there, and how far it lies.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub triangle: usize,
    pub shares: [f64; 3],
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

/// The box round some points, to say which of several sets of triangles a point can reach before one is built.
#[derive(Debug, Clone, Copy)]
pub struct Bounds {
    low: Vec3,
    high: Vec3,
}

impl Bounds {
    /// The box round `points`; round none, it reaches nothing.
    pub fn round(points: impl Iterator<Item = Vec3>) -> Bounds {
        let (low, high) = points.fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(lo, hi), p| {
            (std::array::from_fn(|a| lo[a].min(p[a])), std::array::from_fn(|a| hi[a].max(p[a])))
        });
        Bounds { low, high }
    }

    /// Whether `p` lies within `reach` of the box, its faces included.
    pub fn reaches(&self, p: Vec3, reach: f64) -> bool {
        gap(p, self.low, self.high) <= reach * reach
    }
}

impl Triangles {
    /// `corners` held for [`nearest`](Self::nearest). A triangle with a corner that is not finite is never found.
    pub fn new(corners: Vec<[Vec3; 3]>) -> Triangles {
        let kept = || corners.iter().filter(|t| usable(t));
        let mut widths: Vec<f64> = kept()
            .map(|t| (0..3).map(|a| span(t, a)).map(|(lo, hi)| hi - lo).fold(0.0, f64::max))
            .filter(|w| *w > 0.0)
            .collect();
        widths.sort_by(f64::total_cmp);
        let whole: [(f64, f64); 3] = std::array::from_fn(|a| {
            kept().map(|t| span(t, a)).fold((f64::INFINITY, f64::NEG_INFINITY), |w, s| (w.0.min(s.0), w.1.max(s.1)))
        });
        let extent = whole.iter().map(|w| w.1 - w.0).fold(0.0, f64::max);
        let width = widths.get(widths.len() / 2).copied().unwrap_or(1.0).max(extent / ACROSS).max(1e-6);
        let mut order: Vec<u32> = (0..corners.len()).filter(|&t| usable(&corners[t])).map(|t| t as u32).collect();
        let mut nodes = Vec::with_capacity(order.len());
        if !order.is_empty() {
            grown(&mut nodes, &mut order, 0, &corners);
        }
        Triangles { corners, width, nodes, order }
    }

    /// The middle triangle's width, or a sixty-fourth of their whole extent if that is more: a length of their scale.
    pub fn width(&self) -> f64 {
        self.width
    }

    /// The nearest point within `reach` of `p` that `keep` takes, asked of each point nearer than the best so far with
    /// its triangle and barycentric weights; `None` where there is none. A tie goes to the lowest triangle.
    pub fn nearest(&self, p: Vec3, reach: f64, keep: impl Fn(usize, [f64; 3]) -> bool) -> Option<Point> {
        let mut best: Option<Point> = None;
        let root = self.nodes.first()?;
        let mut limit = reach * reach;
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
                    limit = limit.min(distance * distance);
                }
            }
        }
        best
    }
}

#[cfg(test)]
mod tests;
