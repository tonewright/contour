// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! The nearest of many points, by a k-d tree.

use crate::Vec3;

/// Points filed in a k-d tree.
pub struct Near {
    filed: Vec<(Vec3, u32)>,
    nodes: Vec<Node>,
}

const LEAF: usize = 8;

const LEAF_AXIS: u8 = 3;

// A tree halves its points at each level, and a search holds one node a level beside the two it just read: 32 levels
// file every index.
const DEEPEST: usize = 34;

#[derive(Clone, Copy)]
struct Node {
    from: u32,
    to: u32,
    axis: u8,
    split: f64,
    low: u32,
    high: u32,
}

impl Near {
    /// `points` filed for the nearest of them to be found.
    pub fn new(points: Vec<Vec3>) -> Near {
        let mut filed: Vec<(Vec3, u32)> = points.into_iter().zip(0..).collect();
        let mut nodes = Vec::with_capacity(2 * filed.len() / LEAF + 1);
        if !filed.is_empty() {
            built(&mut filed, 0, &mut nodes);
        }
        Near { filed, nodes }
    }

    /// The index of the point nearest `p`; `None` where there are none.
    pub fn nearest(&self, p: Vec3) -> Option<usize> {
        self.nearest_where(p, f64::MAX, |_| true)
    }

    /// The index of the point nearest `p` of those `keep` takes, within `reach` of it, the lowest of those equally
    /// near. The cutoff compares the computed Euclidean distance with `reach` inclusively.
    /// A negative or NaN radius matches nothing.
    pub fn nearest_where(&self, p: Vec3, reach: f64, keep: impl Fn(usize) -> bool) -> Option<usize> {
        if self.nodes.is_empty() || reach < 0.0 || reach.is_nan() {
            return None;
        }
        let limit = reach.next_up().powi(2);
        let mut best: Option<(f64, usize)> = None;
        let mut stack = [(0, 0.0); DEEPEST];
        let mut held = 1;
        while held > 0 {
            held -= 1;
            let (at, gap) = stack[held];
            if gap > limit || best.is_some_and(|(b, _)| gap > b) {
                continue;
            }
            let node = self.nodes[at as usize];
            if node.axis == LEAF_AXIS {
                for &(q, i) in &self.filed[node.from as usize..node.to as usize] {
                    let i = i as usize;
                    let d = (q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2) + (q[2] - p[2]).powi(2);
                    let better = best.is_none_or(|(b, j)| d < b || (d == b && i < j));
                    if d <= limit && better && d.sqrt() <= reach && keep(i) {
                        best = Some((d, i));
                    }
                }
                continue;
            }
            let off = p[node.axis as usize] - node.split;
            let (near, far) = if off < 0.0 { (node.low, node.high) } else { (node.high, node.low) };
            (stack[held], stack[held + 1]) = ((far, gap.max(off * off)), (near, gap));
            held += 2;
        }
        best.map(|(_, i)| i)
    }
}

/// Points filed in a k-d tree by the group each lies in, as several meshes' vertices are.
pub struct Groups {
    near: Near,
    owners: Vec<(usize, usize)>,
}

impl Groups {
    /// The points of each of `groups` filed together.
    pub fn new<'a>(groups: impl IntoIterator<Item = &'a [Vec3]> + Clone) -> Groups {
        let owners =
            groups.clone().into_iter().enumerate().flat_map(|(k, g)| (0..g.len()).map(move |v| (k, v))).collect();
        Groups { near: Near::new(groups.into_iter().flat_map(|g| g.iter().copied()).collect()), owners }
    }

    /// The group and index of the point nearest `p`, the first of any equally near; `None` where there are none.
    pub fn nearest(&self, p: Vec3) -> Option<(usize, usize)> {
        self.near.nearest(p).map(|i| self.owners[i])
    }
}

fn built(filed: &mut [(Vec3, u32)], from: usize, nodes: &mut Vec<Node>) -> u32 {
    let at = nodes.len() as u32;
    let to = (from + filed.len()) as u32;
    nodes.push(Node { from: from as u32, to, axis: LEAF_AXIS, split: 0.0, low: 0, high: 0 });
    if filed.len() <= LEAF {
        return at;
    }
    let (mut low, mut high) = ([f64::MAX; 3], [f64::MIN; 3]);
    for (p, _) in filed.iter() {
        for a in 0..3 {
            low[a] = low[a].min(p[a]);
            high[a] = high[a].max(p[a]);
        }
    }
    let axis = (0..3).max_by(|&a, &b| (high[a] - low[a]).total_cmp(&(high[b] - low[b]))).unwrap_or(0);
    if high[axis] <= low[axis] {
        return at;
    }
    let mid = filed.len() / 2;
    filed.select_nth_unstable_by(mid, |a, b| a.0[axis].total_cmp(&b.0[axis]).then(a.1.cmp(&b.1)));
    let split = filed[mid].0[axis];
    let (left, right) = filed.split_at_mut(mid);
    let low_child = built(left, from, nodes);
    let high_child = built(right, from + mid, nodes);
    nodes[at as usize] = Node { from: from as u32, to, axis: axis as u8, split, low: low_child, high: high_child };
    at
}

#[cfg(test)]
mod tests;
