// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

const NONE: usize = usize::MAX;

#[derive(Clone, Copy, PartialEq)]
enum Node {
    Variable,
    Element,
    Gone,
}

struct Buckets {
    head: Vec<usize>,
    after: Vec<usize>,
    before: Vec<usize>,
}

impl Buckets {
    fn link(&mut self, i: usize, d: usize) {
        (self.after[i], self.before[i]) = (self.head[d], NONE);
        if self.head[d] != NONE {
            self.before[self.head[d]] = i;
        }
        self.head[d] = i;
    }

    fn unlink(&mut self, i: usize, d: usize) {
        let (a, b) = (self.after[i], self.before[i]);
        if a != NONE {
            self.before[a] = b;
        }
        if b != NONE {
            self.after[b] = a;
        } else {
            self.head[d] = a;
        }
    }
}

pub(crate) fn ordered(next: &mut [Vec<usize>]) -> Vec<usize> {
    let n = next.len();
    next.iter_mut().for_each(|e| {
        e.sort_unstable();
        e.dedup();
    });
    // Eliminate high-degree nodes last to limit fill in the remaining graph.
    let dense = ((10.0 * (n as f64).sqrt()) as usize).max(16);
    let mut node = vec![Node::Variable; n];
    let last: Vec<usize> = (0..n).filter(|&i| next[i].len() > dense).collect();
    last.iter().for_each(|&i| node[i] = Node::Gone);
    let mut variables: Vec<Vec<usize>> =
        next.iter().map(|e| e.iter().copied().filter(|&j| node[j] == Node::Variable).collect()).collect();
    let mut elements: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut members: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut degree: Vec<usize> = variables.iter().map(Vec::len).collect();
    let mut buckets = Buckets { head: vec![NONE; n.max(1)], after: vec![NONE; n], before: vec![NONE; n] };
    (0..n).filter(|&i| node[i] == Node::Variable).for_each(|i| buckets.link(i, degree[i]));
    let (mut mark, mut outside, mut seen) = (vec![0usize; n], vec![0usize; n], vec![0usize; n]);
    let mut order = Vec::with_capacity(n);
    let (mut least, mut stamp) = (0, 0);
    let left = n - last.len();
    while order.len() < left {
        while buckets.head[least] == NONE {
            least += 1;
        }
        let p = buckets.head[least];
        buckets.unlink(p, least);
        order.push(p);
        node[p] = Node::Element;
        stamp += 1;
        mark[p] = stamp;
        let mut reach = Vec::new();
        for &i in &variables[p] {
            if node[i] == Node::Variable && mark[i] != stamp {
                mark[i] = stamp;
                reach.push(i);
            }
        }
        for e in std::mem::take(&mut elements[p]) {
            if node[e] == Node::Element {
                for &i in &members[e] {
                    if node[i] == Node::Variable && mark[i] != stamp {
                        mark[i] = stamp;
                        reach.push(i);
                    }
                }
                node[e] = Node::Gone;
                members[e] = Vec::new();
            }
        }
        variables[p] = Vec::new();
        for &i in &reach {
            buckets.unlink(i, degree[i]);
            for &e in &elements[i] {
                if node[e] == Node::Element {
                    if seen[e] != stamp {
                        (seen[e], outside[e]) = (stamp, members[e].len());
                    }
                    outside[e] -= 1;
                }
            }
        }
        let remaining = left - order.len();
        for &i in &reach {
            elements[i].retain(|&e| {
                if node[e] != Node::Element {
                    return false;
                }
                if outside[e] == 0 {
                    node[e] = Node::Gone;
                    members[e] = Vec::new();
                    return false;
                }
                true
            });
            variables[i].retain(|&j| node[j] == Node::Variable && mark[j] != stamp);
            let external =
                variables[i].len() + reach.len() - 1 + elements[i].iter().map(|&e| outside[e]).sum::<usize>();
            elements[i].push(p);
            degree[i] = external.min(degree[i] + reach.len() - 1).min(remaining - 1);
            buckets.link(i, degree[i]);
            least = least.min(degree[i]);
        }
        members[p] = reach;
    }
    order.extend(last);
    order
}
