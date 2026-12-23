//! Sets of the routes a workflow's routers could take, as decision diagrams: a set met with
//! another, joined with it, and asked whether the routes a run took are in it.

use std::collections::{BTreeSet, HashMap, HashSet};

/// One set of routes, by its place in the `Routes` it was made in: one place for one set.
pub(crate) type Taken = usize;

/// The set holding no routes.
pub(crate) const NONE: Taken = 0;

/// The set holding all of them.
pub(crate) const EVERY: Taken = 1;

/// What a router did on a pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Went {
    /// It has not run on it: it may still, unless the routes above it lead elsewhere.
    Unknown,
    /// It named nothing.
    Nowhere,
    /// It took this branch, by its position among those it declares.
    Branch(usize),
}

/// A set told apart by one router: the set left once it took each of its branches, in their
/// order, and last once it took none.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Choice {
    router: usize,
    left: Vec<Taken>,
}

/// Every set made for one workflow, a router told apart by its number, each set asking its routers
/// in one order.
// @Sets of routes held as decision diagrams,TRACE_ROUTES_DIAGRAMS,trace,[],[DEC_ROUTES_AS_DECISION_DIAGRAMS]
#[derive(Clone, Debug, Default)]
pub(crate) struct Routes {
    /// The sets past the two constant ones.
    choices: Vec<Choice>,
    known: HashMap<Choice, Taken>,
    /// Each meeting, or joining where false, of two sets worked out.
    merged: HashMap<(bool, Taken, Taken), Taken>,
    /// The turn of each router, by its number, in the order they are asked.
    turns: Vec<usize>,
}

impl Routes {
    /// No set yet, each to ask its routers as they stand in `order`, which names every number once.
    pub(crate) fn asking(order: &[usize]) -> Self {
        let mut turns = vec![0; order.len()];
        for (turn, &router) in order.iter().enumerate() {
            turns[router] = turn;
        }
        Self {
            turns,
            ..Self::default()
        }
    }

    /// The routes on which `router`, of `count` branches, takes one of `branches`.
    pub(crate) fn on(&mut self, router: usize, count: usize, branches: &[usize]) -> Taken {
        let mut left = vec![NONE; count + 1];
        for &branch in branches {
            left[branch] = EVERY;
        }
        self.choice(router, left)
    }

    /// The routes in both `one` and `other`.
    pub(crate) fn both(&mut self, one: Taken, other: Taken) -> Taken {
        self.merge(true, one, other)
    }

    /// The routes in `one` or `other`.
    pub(crate) fn either(&mut self, one: Taken, other: Taken) -> Taken {
        self.merge(false, one, other)
    }

    /// The routers `taken` tells routes apart by, in the order of their numbers.
    pub(crate) fn routers(&self, taken: Taken) -> BTreeSet<usize> {
        let mut routers = BTreeSet::new();
        self.visit(taken, |choice| {
            routers.insert(choice.router);
            None
        });
        routers
    }

    /// Whether the routes `went` tells of each router are in `taken`: `None` while a router that
    /// has not run yet could settle it either way.
    // @Whether the routes a pass took are in a set told as soon as they settle it,IMPL_ROUTES_HOLDS,impl,[CREQ_SCHEDULER_GIVES_ONE_PASS],[DEC_ROUTES_AS_DECISION_DIAGRAMS]
    pub(crate) fn holds(&self, taken: Taken, went: impl Fn(usize) -> Went) -> Option<bool> {
        let ends = self.visit(taken, |choice| match went(choice.router) {
            Went::Unknown => None,
            Went::Nowhere => Some(choice.left.len() - 1),
            Went::Branch(branch) => Some(branch),
        });
        match ends {
            (true, false) => Some(false),
            (false, true) => Some(true),
            _ => None,
        }
    }

    /// Whether the empty set and the full one are each reached from `taken`, following of each
    /// choice met what `follow` names, or all of it.
    fn visit(
        &self,
        taken: Taken,
        mut follow: impl FnMut(&Choice) -> Option<usize>,
    ) -> (bool, bool) {
        let mut ends = (false, false);
        let mut seen = HashSet::new();
        let mut pending = vec![taken];
        while let Some(at) = pending.pop() {
            match at {
                NONE => ends.0 = true,
                EVERY => ends.1 = true,
                _ if !seen.insert(at) => {}
                _ => {
                    let choice = &self.choices[at - 2];
                    match follow(choice) {
                        Some(branch) => pending.push(choice.left[branch]),
                        None => pending.extend(&choice.left),
                    }
                }
            }
        }
        ends
    }

    /// How many sets were made, the two constant ones left out.
    #[cfg(test)]
    pub(crate) fn count(&self) -> usize {
        self.choices.len()
    }

    /// The set `left` leaves `router`, itself where the router tells nothing apart.
    fn choice(&mut self, router: usize, left: Vec<Taken>) -> Taken {
        if left.iter().all(|&set| set == left[0]) {
            return left[0];
        }
        let choice = Choice { router, left };
        if let Some(&known) = self.known.get(&choice) {
            return known;
        }
        self.choices.push(choice.clone());
        let place = self.choices.len() + 1;
        self.known.insert(choice, place);
        place
    }

    /// The routes in both sets where `all`, and in either of them otherwise.
    fn merge(&mut self, all: bool, one: Taken, other: Taken) -> Taken {
        let (absorbs, leaves) = if all { (NONE, EVERY) } else { (EVERY, NONE) };
        if one == other || other == leaves {
            return one;
        }
        if one == leaves {
            return other;
        }
        if one == absorbs || other == absorbs {
            return absorbs;
        }
        let key = (all, one.min(other), one.max(other));
        if let Some(&known) = self.merged.get(&key) {
            return known;
        }
        let (first, second) = (&self.choices[one - 2], &self.choices[other - 2]);
        let router = std::cmp::min_by_key(first.router, second.router, |&at| self.turns[at]);
        let parted = |choice: &Choice, set: Taken, width: usize| {
            if choice.router == router {
                choice.left.clone()
            } else {
                vec![set; width]
            }
        };
        let width = if first.router == router {
            first.left.len()
        } else {
            second.left.len()
        };
        let pairs: Vec<(Taken, Taken)> = parted(first, one, width)
            .into_iter()
            .zip(parted(second, other, width))
            .collect();
        let left = pairs
            .into_iter()
            .map(|(one, other)| self.merge(all, one, other))
            .collect();
        let made = self.choice(router, left);
        self.merged.insert(key, made);
        made
    }
}

#[cfg(test)]
use proptest::prelude::*;

/// A set as written down: routers taking branches, met and joined.
#[cfg(test)]
#[derive(Clone, Debug)]
enum Written {
    On(usize, Vec<usize>),
    Both(Box<Written>, Box<Written>),
    Either(Box<Written>, Box<Written>),
}

#[cfg(test)]
impl Written {
    fn made(&self, routes: &mut Routes) -> Taken {
        match self {
            Self::On(router, branches) => routes.on(*router, 2, branches),
            Self::Both(one, other) => {
                let (one, other) = (one.made(routes), other.made(routes));
                routes.both(one, other)
            }
            Self::Either(one, other) => {
                let (one, other) = (one.made(routes), other.made(routes));
                routes.either(one, other)
            }
        }
    }

    /// Whether it holds `went`, a branch or 2 for none of each router.
    fn holds(&self, went: &[usize]) -> bool {
        match self {
            Self::On(router, branches) => branches.contains(&went[*router]),
            Self::Both(one, other) => one.holds(went) && other.holds(went),
            Self::Either(one, other) => one.holds(went) || other.holds(went),
        }
    }
}

/// Any set over four routers of two branches each.
#[cfg(test)]
fn any_written() -> impl Strategy<Value = Written> {
    let on = (0..4usize, prop::sample::subsequence(vec![0, 1], 0..=2))
        .prop_map(|(router, branches)| Written::On(router, branches));
    on.prop_recursive(4, 24, 2, |inner| {
        (inner.clone(), inner, any::<bool>()).prop_map(|(one, other, all)| {
            let (one, other) = (Box::new(one), Box::new(other));
            if all {
                Written::Both(one, other)
            } else {
                Written::Either(one, other)
            }
        })
    })
}

#[cfg(test)]
proptest! {
    /// Two sets written in any way hold the same routes exactly when they are one place, and a set
    /// told some of the routes answers only what every way of going on answers, whatever order its
    /// routers are asked in.
    #[test]
    fn sets_of_routes_told_apart(
        one in any_written(),
        other in any_written(),
        known in 0..16u8,
        order in Just(vec![0, 1, 2, 3]).prop_shuffle(),
    ) {
        let mut routes = Routes::asking(&order);
        let (first, second) = (one.made(&mut routes), other.made(&mut routes));
        let every: Vec<Vec<usize>> = (0..81usize)
            .map(|at| vec![at % 3, at / 3 % 3, at / 9 % 3, at / 27])
            .collect();
        prop_assert_eq!(
            first == second,
            every.iter().all(|went| one.holds(went) == other.holds(went))
        );
        for went in &every {
            let told = |router: usize| match went[router] {
                _ if known >> router & 1 == 0 => Went::Unknown,
                2 => Went::Nowhere,
                branch => Went::Branch(branch),
            };
            let answers: Vec<bool> = every
                .iter()
                .filter(|other| (0..4).all(|r| known >> r & 1 == 0 || other[r] == went[r]))
                .map(|other| one.holds(other))
                .collect();
            let agreed = answers.iter().all(|&answer| answer == answers[0]).then_some(answers[0]);
            prop_assert_eq!(routes.holds(first, told), agreed);
        }
    }
}

#[cfg(test)]
#[test]
fn sets_of_routes_stay_small() {
    // Sixty choices one after another, each joined again, and sixty beside each other, all met.
    let mut routes = Routes::asking(&(0..60).rev().collect::<Vec<usize>>());
    let (mut after, mut beside) = (EVERY, EVERY);
    for router in 0..60 {
        let (yes, no) = (routes.on(router, 2, &[0]), routes.on(router, 2, &[1]));
        let (yes_after, no_after) = (routes.both(after, yes), routes.both(after, no));
        after = routes.either(yes_after, no_after);
        let one = routes.either(yes, no);
        beside = routes.both(beside, one);
    }
    assert_eq!(after, beside);
    assert_eq!(routes.routers(after).len(), 60);
    assert!(routes.count() < 1000, "{}", routes.count());
}
