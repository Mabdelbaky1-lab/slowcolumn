//! Rules for colours: which of them are copies of each other, and which cells the copies cover together.

use crate::sheet::{Rect, Rule};
use alloc::{collections::BTreeMap, vec::Vec};

/// Rules that say the same with other cells are copies. For each different rule the places of its copies, in the order in which the rules work.
pub fn different(rules: &[Rule]) -> Vec<Vec<usize>> {
    let mut kinds: BTreeMap<(&str, &[u32], u64, usize), Vec<usize>> = BTreeMap::new();
    for (i, r) in rules.iter().enumerate() {
        // Nobody compared these with others: a bar holds its content somewhere else, and an adrift formula cannot be compared.
        let alone = if r.formulas.is_empty() || r.adrift { i + 1 } else { 0 };
        kinds.entry((r.kind, &r.formulas, r.look, alone)).or_default().push(i);
    }
    let mut out: Vec<Vec<usize>> = kinds.into_values().collect();
    out.sort_by_key(|k| (k.iter().map(|i| rules[*i].priority).min(), k[0]));
    out
}

/// The same cells in as few areas as a person would write: what lies directly below or beside each other becomes one area. From the top left to the bottom right.
pub fn together(mut areas: Vec<Rect>) -> Vec<Rect> {
    let mut before = usize::MAX;
    while areas.len() < before {
        before = areas.len();
        areas.sort_unstable_by_key(|a| (a.c0, a.c1, a.r0));
        areas.dedup_by(|b, a| {
            let one = (a.c0, a.c1) == (b.c0, b.c1) && b.r0 <= a.r1.saturating_add(1);
            if one {
                a.r1 = a.r1.max(b.r1);
            }
            one
        });
        areas.sort_unstable_by_key(|a| (a.r0, a.r1, a.c0));
        areas.dedup_by(|b, a| {
            let one = (a.r0, a.r1) == (b.r0, b.r1) && b.c0 <= a.c1.saturating_add(1);
            if one {
                a.c1 = a.c1.max(b.c1);
            }
            one
        });
    }
    areas.sort_unstable_by_key(|a| (a.r0, a.c0));
    areas
}
