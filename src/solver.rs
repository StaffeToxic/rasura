//! Exact counting and enumeration of the codes that match a template.
//!
//! A format is an automaton whose state carries only residues and partial fields, so counting is
//! a dynamic program over (position, state, cost) instead of a search over every combination.

use crate::template::Template;
use std::collections::HashMap;
use std::hash::Hash;

pub trait Format {
    type State: Copy + Eq + Hash;
    const LEN: usize;
    fn start(&self) -> Self::State;
    /// Consumes the symbol at `pos`, or returns `None` when no valid code can have it there.
    fn step(&self, pos: usize, sym: u8, state: Self::State) -> Option<Self::State>;
    fn accept(&self, state: Self::State) -> bool;
}

pub struct Solver<'a, F: Format> {
    format: &'a F,
    template: &'a Template,
    memo: HashMap<(usize, F::State, u8), u128>,
}

/// Which illegible position is worth a second look, and what it could be.
#[derive(Debug, PartialEq)]
pub struct Position {
    pub index: usize,
    /// Every viable symbol with the number of codes that have it.
    pub options: Vec<(u8, u128)>,
}

impl Position {
    /// Expected number of codes left once this position is known.
    pub fn expected_left(&self) -> f64 {
        let total: f64 = self.options.iter().map(|o| o.1 as f64).sum();
        self.options
            .iter()
            .map(|o| (o.1 as f64).powi(2) / total)
            .sum()
    }
}

impl<'a, F: Format> Solver<'a, F> {
    pub fn new(format: &'a F, template: &'a Template) -> Self {
        assert_eq!(template.len(), F::LEN);
        Solver {
            format,
            template,
            memo: HashMap::new(),
        }
    }

    /// Number of codes whose total cost is exactly `cost`. Saturates at `u128::MAX`.
    pub fn count(&mut self, cost: u8) -> u128 {
        self.count_from(0, self.format.start(), cost)
    }

    fn count_from(&mut self, pos: usize, state: F::State, cost: u8) -> u128 {
        if pos == F::LEN {
            return u128::from(cost == 0 && self.format.accept(state));
        }
        if let Some(&n) = self.memo.get(&(pos, state, cost)) {
            return n;
        }
        let template = self.template;
        let mut n = 0u128;
        for &(sym, c) in template.at(pos) {
            if c <= cost
                && let Some(next) = self.format.step(pos, sym, state)
            {
                n = n.saturating_add(self.count_from(pos + 1, next, cost - c));
            }
        }
        self.memo.insert((pos, state, cost), n);
        n
    }

    /// Up to `limit` codes of total cost `cost`, in template order.
    pub fn list(&mut self, cost: u8, limit: usize) -> Vec<String> {
        let mut out = Vec::new();
        let start = self.format.start();
        self.collect(0, start, cost, limit, &mut String::new(), &mut out);
        out
    }

    fn collect(
        &mut self,
        pos: usize,
        state: F::State,
        cost: u8,
        limit: usize,
        prefix: &mut String,
        out: &mut Vec<String>,
    ) {
        // Never descends into a dead end, so the work is proportional to the output.
        if out.len() >= limit || self.count_from(pos, state, cost) == 0 {
            return;
        }
        if pos == F::LEN {
            out.push(prefix.clone());
            return;
        }
        let template = self.template;
        for &(sym, c) in template.at(pos) {
            if c <= cost
                && let Some(next) = self.format.step(pos, sym, state)
            {
                prefix.push(sym as char);
                self.collect(pos + 1, next, cost - c, limit, prefix, out);
                prefix.pop();
            }
        }
    }

    /// Viable symbols of every position with more than one zero-cost reading.
    pub fn positions(&mut self) -> Vec<Position> {
        let template = self.template;
        let mut reach = HashMap::from([(self.format.start(), 1u128)]);
        let mut out = Vec::new();
        for pos in 0..F::LEN {
            let mut next_reach: HashMap<F::State, u128> = HashMap::new();
            let mut options = Vec::new();
            let free = template.at(pos).iter().filter(|o| o.1 == 0);
            let is_open = free.clone().count() > 1;
            for &(sym, _) in free {
                let mut n = 0u128;
                for (&state, &ways) in &reach {
                    if let Some(next) = self.format.step(pos, sym, state) {
                        let e = next_reach.entry(next).or_default();
                        *e = e.saturating_add(ways);
                        let rest = self.count_from(pos + 1, next, 0);
                        n = n.saturating_add(ways.saturating_mul(rest));
                    }
                }
                if n > 0 {
                    options.push((sym, n));
                }
            }
            if is_open {
                out.push(Position {
                    index: pos,
                    options,
                });
            }
            reach = next_reach;
        }
        out
    }
}
