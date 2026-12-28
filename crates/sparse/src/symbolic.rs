// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

const NONE: usize = usize::MAX;

pub(crate) struct Shape {
    pub(crate) order: Vec<usize>,
    pub(crate) at: Vec<usize>,
    pub(crate) blocks: Vec<(usize, usize, Vec<usize>)>,
    pub(crate) parent: Vec<usize>,
}

pub(crate) fn analysed(n: usize, lower: &[(usize, usize, f64)]) -> Shape {
    let mut next: Vec<Vec<usize>> = vec![Vec::new(); n];
    for &(r, c, _) in lower.iter().filter(|e| e.0 != e.1) {
        next[r].push(c);
        next[c].push(r);
    }
    let ordered = crate::degree::ordered(&mut next);
    let (_, parent) = tree(&ordered, &next);
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); n];
    for k in (0..n).rev() {
        if parent[k] != NONE {
            children[parent[k]].push(k);
        }
    }
    let mut post = Vec::with_capacity(n);
    let mut stack: Vec<usize> = (0..n).rev().filter(|&k| parent[k] == NONE).collect();
    let mut expanded = vec![false; n];
    while let Some(&k) = stack.last() {
        if expanded[k] {
            post.push(stack.pop().unwrap());
        } else {
            expanded[k] = true;
            stack.extend(children[k].iter().copied());
        }
    }
    let order: Vec<usize> = post.iter().map(|&k| ordered[k]).collect();
    let (at, parent) = tree(&order, &next);
    let mut flag = vec![NONE; n];
    let mut count = vec![1usize; n];
    for (k, &old) in order.iter().enumerate() {
        flag[k] = k;
        for &w in &next[old] {
            let mut i = at[w];
            while i < k && flag[i] != k {
                flag[i] = k;
                count[i] += 1;
                i = parent[i];
            }
        }
    }
    let mut kids = vec![0usize; n];
    parent.iter().filter(|&&p| p != NONE).for_each(|&p| kids[p] += 1);
    let mut firsts = Vec::new();
    for j in 0..n {
        let joins = j > 0 && parent[j - 1] == j && kids[j] == 1 && count[j - 1] == count[j] + 1;
        if !joins {
            firsts.push(j);
        }
    }
    firsts.push(n);
    let mut owner = vec![0usize; n];
    let mut kept: Vec<(usize, usize, usize, usize)> = Vec::with_capacity(firsts.len() - 1);
    for (s, w) in firsts.windows(2).enumerate() {
        (w[0]..w[1]).for_each(|c| owner[c] = s);
        let mut node = (w[0], w[1] - w[0], count[w[1] - 1] - 1, 0);
        while let Some(&(first, width, rows, zeros)) = kept.last() {
            let up = parent[first + width - 1];
            if up == NONE || owner[up] != s || !relaxed((width, rows, zeros), (node.1, node.2, node.3)) {
                break;
            }
            kept.pop();
            (first..first + width).for_each(|c| owner[c] = s);
            node = (first, width + node.1, node.2, merged(width, rows, zeros, node.1, node.2, node.3));
        }
        kept.push(node);
    }
    let mut index = vec![0usize; firsts.len() - 1];
    kept.iter().enumerate().for_each(|(b, &(first, _, _, _))| index[owner[first]] = b);
    let parent: Vec<usize> = kept
        .iter()
        .map(|&(first, width, _, _)| parent[first + width - 1])
        .map(|p| if p == NONE { NONE } else { index[owner[p]] })
        .collect();
    let mut blocks: Vec<(usize, usize, Vec<usize>)> = Vec::with_capacity(kept.len());
    let mut pending: Vec<(usize, usize)> = Vec::new();
    flag.fill(NONE);
    for (b, &(first, width, beyond, _)) in kept.iter().enumerate() {
        let last = first + width - 1;
        let mut rows: Vec<usize> = (first..=last).collect();
        for c in first..=last {
            for &w in &next[order[c]] {
                let r = at[w];
                if r > last && flag[r] != b {
                    flag[r] = b;
                    rows.push(r);
                }
            }
        }
        while pending.last().is_some_and(|&(_, up)| up == b) {
            let (child, _) = pending.pop().unwrap();
            let child: &(usize, usize, Vec<usize>) = &blocks[child];
            for &r in &child.2[child.1..] {
                if r > last && flag[r] != b {
                    flag[r] = b;
                    rows.push(r);
                }
            }
        }
        rows[width..].sort_unstable();
        debug_assert_eq!(rows.len(), width + beyond);
        if parent[b] != NONE {
            pending.push((b, parent[b]));
        }
        blocks.push((first, width, rows));
    }
    Shape { order, at, blocks, parent }
}

fn tree(order: &[usize], next: &[Vec<usize>]) -> (Vec<usize>, Vec<usize>) {
    let n = order.len();
    let mut at = vec![0; n];
    for (new, &old) in order.iter().enumerate() {
        at[old] = new;
    }
    let (mut parent, mut ancestor) = (vec![NONE; n], vec![NONE; n]);
    for (k, &old) in order.iter().enumerate() {
        for &w in &next[old] {
            let mut i = at[w];
            while i != NONE && i < k {
                let up = ancestor[i];
                ancestor[i] = k;
                if up == NONE {
                    parent[i] = k;
                }
                i = up;
            }
        }
    }
    (at, parent)
}

fn entries(width: usize, beyond: usize) -> usize {
    width * (width + 1) / 2 + width * beyond
}

fn merged(width: usize, rows: usize, zeros: usize, above: usize, beyond: usize, zeros_above: usize) -> usize {
    zeros + zeros_above + entries(width + above, beyond) - entries(width, rows) - entries(above, beyond)
}

fn relaxed((width, rows, zeros): (usize, usize, usize), (above, beyond, zeros_above): (usize, usize, usize)) -> bool {
    let wide = width + above;
    let share = merged(width, rows, zeros, above, beyond, zeros_above) as f64 / entries(wide, beyond) as f64;
    // Wider supernodes need a lower fraction of extra zeros to justify merging.
    wide <= 4 || (wide <= 16 && share < 0.8) || (wide <= 48 && share < 0.1) || share < 0.05
}
