//! Finds what a ray meets first without trying everything.
//!
//! The things are divided in two groups with a box around each, those in two
//! again, and so on. A ray only looks into the boxes that it meets, nearer
//! ones first, and into none that begin behind what it has already hit.

use crate::bounds::{Bounds, Line};
use crate::object::{Hit, Object};
use crate::ray::Ray;
use crate::vec3::Vec3;

/// From this depth on, groups are cut in equal halves, so that no scene can
/// make the tree deeper than a ray has places to remember.
const UNEVEN_DEPTH: usize = 32;
const PLACES: usize = 64;

#[derive(Clone, Debug, Default)]
pub struct Tree {
    /// The first one holds everything. A node that is divided is followed by
    /// its lower half.
    nodes: Vec<Node>,
    /// Sorted so that each group is in one piece.
    items: Vec<Item>,
    /// Things without an end, which fit in no box.
    endless: Vec<Item>,
}

#[derive(Clone, Copy, Debug)]
struct Node {
    bounds: Bounds,
    content: Content,
}

#[derive(Clone, Copy, Debug)]
enum Content {
    Items { first: usize, end: usize },
    Halves { axis: usize, upper: usize },
}

#[derive(Clone, Debug)]
struct Item {
    /// Its place in the list that the tree was made from.
    number: usize,
    object: Object,
}

/// While the tree is made: a thing, the box around it and its middle.
struct Boxed {
    item: Item,
    bounds: Bounds,
    center: Vec3,
}

/// The nearest crossing so far, and what was crossed.
type Found<'a> = Option<(f64, Vec3, &'a Item)>;

impl Tree {
    pub fn new(objects: Vec<Object>) -> Tree {
        let mut tree = Tree::default();
        let mut boxed = Vec::new();
        for (number, object) in objects.into_iter().enumerate() {
            let bounds = object.bounds();
            let item = Item { number, object };
            match bounds {
                Some(bounds) => boxed.push(Boxed {
                    item,
                    bounds: bounds.with_margin(),
                    center: bounds.center(),
                }),
                None => tree.endless.push(item),
            }
        }
        if !boxed.is_empty() {
            tree.add(&mut boxed, 0);
        }
        tree
    }

    /// All things that have an end, in an order of the tree's own.
    pub fn objects(&self) -> impl Iterator<Item = &Object> {
        self.items.iter().map(|item| &item.object)
    }

    /// One of those things, by its place in that order.
    pub fn object(&self, place: usize) -> &Object {
        &self.items[place].object
    }

    /// Adds a group of things and all its smaller groups.
    fn add(&mut self, group: &mut [Boxed], depth: usize) {
        let bounds = join_all(group);
        let here = self.nodes.len();
        let first = self.items.len();
        let (cut, axis) = if depth < UNEVEN_DEPTH {
            best_cut(group, bounds)
        } else {
            (group.len() / 2, 0)
        };
        self.nodes.push(Node {
            bounds,
            content: Content::Items {
                first,
                end: first + group.len(),
            },
        });
        if cut == 0 {
            self.items
                .extend(group.iter().map(|boxed| boxed.item.clone()));
            return;
        }
        sort(group, axis);
        let (lower, upper) = group.split_at_mut(cut);
        self.add(lower, depth + 1);
        self.nodes[here].content = Content::Halves {
            axis,
            upper: self.nodes.len(),
        };
        self.add(upper, depth + 1);
    }

    /// The first thing that the ray meets between `t_min` and `t_max`. Where
    /// two meet it in the same place, the one that was first in the list.
    pub fn hit(&self, ray: Ray, t_min: f64, t_max: f64) -> Option<Hit<'_>> {
        let mut found = None;
        for item in &self.endless {
            try_item(item, ray, t_min, t_max, &mut found);
        }
        if !self.nodes.is_empty() {
            self.search(ray, t_min, t_max, &mut found);
        }
        let (t, outward, item) = found?;
        Some(item.object.hit_at(ray, t, outward))
    }

    fn search<'a>(&'a self, ray: Ray, t_min: f64, t_max: f64, found: &mut Found<'a>) {
        let line = Line::new(ray);
        let mut waiting = [0; PLACES];
        let mut count = 1;
        while count > 0 {
            count -= 1;
            let here = waiting[count];
            let node = &self.nodes[here];
            let limit = found.map_or(t_max, |(t, ..)| t);
            if !node.bounds.meets(&line, t_min, limit) {
                continue;
            }
            match node.content {
                Content::Items { first, end } => {
                    for item in &self.items[first..end] {
                        try_item(item, ray, t_min, t_max, found);
                    }
                }
                Content::Halves { axis, upper } => {
                    // The last one is looked at first.
                    let (nearer, farther) = if line.climbs(axis) {
                        (here + 1, upper)
                    } else {
                        (upper, here + 1)
                    };
                    waiting[count] = farther;
                    waiting[count + 1] = nearer;
                    count += 2;
                }
            }
        }
    }
}

fn try_item<'a>(item: &'a Item, ray: Ray, t_min: f64, t_max: f64, found: &mut Found<'a>) {
    if let Some((t, outward)) = item.object.first_crossing(ray, t_min, t_max) {
        let better = found.is_none_or(|(other_t, _, other)| {
            t < other_t || (t == other_t && item.number < other.number)
        });
        if better {
            *found = Some((t, outward, item));
        }
    }
}

fn join_all(group: &[Boxed]) -> Bounds {
    group
        .iter()
        .fold(Bounds::EMPTY, |bounds, boxed| bounds.join(boxed.bounds))
}

fn sort(group: &mut [Boxed], axis: usize) {
    group.sort_by(|a, b| a.center.along(axis).total_cmp(&b.center.along(axis)));
}

/// How many things to put in the lower half, and the axis to sort them by
/// before that. 0 if it is better to leave them together.
///
/// A ray that meets the box around a group meets the box around one half
/// with a chance that goes with its surface, and then has to try all that is
/// in there. The best cut costs the least on average.
fn best_cut(group: &mut [Boxed], bounds: Bounds) -> (usize, usize) {
    /// What it takes to look at one box, if trying a thing takes 1.
    const BOX: f64 = 0.5;
    let count = group.len();
    let whole = bounds.half_surface();
    let mut best = (0, 0);
    let mut least = (count as f64 - 2.0 * BOX) * whole;
    let mut upper_costs = vec![0.0; count];
    for axis in 0..3 {
        sort(group, axis);
        let mut upper = Bounds::EMPTY;
        for i in (1..count).rev() {
            upper = upper.join(group[i].bounds);
            upper_costs[i] = upper.half_surface() * (count - i) as f64;
        }
        let mut lower = Bounds::EMPTY;
        for i in 1..count {
            lower = lower.join(group[i - 1].bounds);
            let cost = lower.half_surface() * i as f64 + upper_costs[i];
            if cost < least {
                (best, least) = ((i, axis), cost);
            }
        }
    }
    best
}
