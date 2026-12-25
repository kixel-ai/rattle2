//! Where the parts of a type lie in memory, on x86-64. It is written from `Layout/Rules.antt`, `Layout/Shapes.antt` and
//! `Layout/Scalars.antt` in `logic/semantics/language/src` of Rattle and shares nothing with `rattle_ir::layout`, which `mir2llvm` uses.
//! So a mistake has to be in both to go unseen. `tests/layouts.rs` compares them on every type of the crates.
//!
//! Each function here has the name of the rule that it follows.

use rattle_ir::syntax::{Format, Repr};
use rattle_ir::types::{Id, Result, Type, Types};
use std::collections::HashMap;
use std::rc::Rc;

/// A start and a size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Range {
    pub start: u128,
    pub size: u128,
}

impl Range {
    fn end(self) -> u128 {
        self.start + self.size
    }

    fn has(self, n: u128) -> bool {
        self.start <= n && n < self.end()
    }
}

/// Numbers that no valid value has in these bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Niche {
    pub bytes: Range,
    pub numbers: Range,
}

#[derive(Clone, Debug)]
pub struct Shape {
    pub size: u64,
    pub align: u64,
    pub inhabited: bool,
    pub niche: Niche,
    /// By variant, and then by field number.
    pub offsets: Vec<Vec<u64>>,
    /// Where the tag is, and how many bytes it has.
    pub tag: (u64, u64),
    pub tags: Vec<Option<u128>>,
    pub untagged: Option<usize>,
    /// The first and the last number of a type that `repr` restricts.
    pub valid: Option<(u64, u64)>,
}

impl Shape {
    fn plain(size: u64, align: u64, niche: Niche) -> Shape {
        Shape {
            size,
            align,
            inhabited: true,
            niche,
            offsets: Vec::new(),
            tag: (0, 0),
            tags: Vec::new(),
            untagged: Some(0),
            valid: None,
        }
    }

    /// All variants that a tag stands for.
    pub fn tagged(&self) -> impl Iterator<Item = (usize, u128)> + '_ {
        let all = self.tags.iter().enumerate();
        all.filter_map(|(variant, tag)| Some((variant, (*tag)?)))
    }
}

fn power(size: u128) -> u128 {
    1 << (8 * size)
}

/// Whatever is too large for this stays the largest number, which is refused as a size.
fn round_up(n: u64, align: u64) -> u64 {
    n.saturating_add((align - n % align) % align)
}

/// Of the items with the highest score, the last.
fn last_best<A: Copy>(items: &[A], score: impl Fn(&A) -> u128) -> Option<A> {
    let mut best: Option<A> = None;
    for it in items {
        if best.is_none_or(|old| score(it) >= score(&old)) {
            best = Some(*it);
        }
    }
    best
}

#[derive(Clone)]
struct Case {
    index: usize,
    discriminant: i128,
    order: Vec<usize>,
    extents: Vec<Rc<Shape>>,
    size: u64,
    align: u64,
    niche: Niche,
}

/// `place_in_order`, by field number.
fn place(extents: &[Rc<Shape>], order: &[usize], start: u64) -> Vec<u64> {
    let mut offsets = vec![0; extents.len()];
    let mut at = start;
    let natural: Vec<usize> = (0..extents.len()).collect();
    for &field in if order.is_empty() { &natural } else { order } {
        at = round_up(at, extents[field].align);
        offsets[field] = at;
        at = at.saturating_add(extents[field].size);
    }
    offsets
}

fn fields_end(extents: &[Rc<Shape>], offsets: &[u64]) -> u64 {
    let ends = extents
        .iter()
        .zip(offsets)
        .map(|(it, at)| at.saturating_add(it.size));
    ends.max().unwrap_or(0)
}

fn best_niche(size: u64, niches: &[Niche]) -> Niche {
    let most = niches.iter().map(|it| it.numbers.size).max().unwrap_or(0);
    let mut equals = niches.to_vec();
    equals.retain(|it| it.numbers.size >= most.max(1));
    let size = u128::from(size);
    let first = last_best(&equals, |it| size.saturating_sub(it.bytes.start));
    let last = last_best(&equals, |it| it.bytes.start);
    let (Some(first), Some(last)) = (first, last) else {
        return Niche::default();
    };
    let after_first = size.saturating_sub(first.bytes.end());
    match first.bytes.start > 0 && after_first < last.bytes.start {
        true => last,
        false => first,
    }
}

impl Case {
    fn new(repr: &Repr, index: usize, extents: Vec<Rc<Shape>>) -> Case {
        let order = repr.orders.get(index).cloned().unwrap_or_default();
        let offsets = place(&extents, &order, 0);
        let aligns = extents.iter().map(|it| it.align);
        let align = aligns.max().unwrap_or(0).max(repr.align).max(1);
        let size = round_up(fields_end(&extents, &offsets), align);
        let moved = |(it, at): (&Rc<Shape>, &u64)| Niche {
            bytes: Range {
                start: it.niche.bytes.start + u128::from(*at),
                ..it.niche.bytes
            },
            ..it.niche
        };
        let niches: Vec<Niche> = extents.iter().zip(&offsets).map(moved).collect();
        let discriminant = repr.discriminants.get(index);
        Case {
            index,
            discriminant: discriminant.map_or(index as i128, |&it| it.into()),
            order,
            size,
            align,
            niche: best_niche(size, &niches),
            extents,
        }
    }

    fn has_no_values(&self) -> bool {
        self.extents.iter().any(|it| !it.inhabited)
    }

    fn is_present(&self) -> bool {
        !(self.has_no_values() && self.extents.iter().all(|it| takes_no_room(it)))
    }

    fn first_field_align(&self) -> Option<u64> {
        let natural: Vec<usize> = (0..self.extents.len()).collect();
        let order = match self.order.is_empty() {
            true => &natural,
            false => &self.order,
        };
        let mut fields = order.iter().map(|&it| &self.extents[it]);
        Some(fields.find(|it| !takes_no_room(it))?.align)
    }
}

fn takes_no_room(it: &Shape) -> bool {
    it.size == 0 && it.align == 1
}

fn fits_in(size: u64, numbers: &[i128]) -> bool {
    let below = numbers.iter().map(|&it| (-it).max(0)).max().unwrap_or(0);
    let above = numbers.iter().map(|&it| it.max(0)).max().unwrap_or(0);
    let all = 1i128 << (8 * size);
    let limit = if below == 0 { all } else { all / 2 };
    below <= limit && above < limit
}

fn longest_gap(count: u128, used: &[u128]) -> Range {
    let steps = |from: u128, to: u128| (to + count - from - 1) % count;
    let greatest = used.iter().copied().max().unwrap_or(0);
    let free = |n: u128| {
        used.iter()
            .fold(count, |least, &it| least.min(steps(n, it)))
    };
    let gaps: Vec<(u128, u128)> = used.iter().map(|&it| (it, free(it))).collect();
    // The score is a pair, as its product with 256^8 may need more than 128 bits.
    let mut best: Option<(u128, u128)> = None;
    for &(n, own) in &gaps {
        let score = (own, steps(n, greatest));
        if best.is_none_or(|(old, own)| score >= (own, steps(old, greatest))) {
            best = Some((n, own));
        }
    }
    match best {
        Some((n, free)) => Range {
            start: (n + 1) % count,
            size: free,
        },
        None => Range {
            start: 1,
            size: count - 1,
        },
    }
}

fn takes_the_end(gap: Niche, wanted: u128) -> bool {
    let count = power(gap.bytes.size);
    let first_valid = gap.numbers.end() % count;
    let last_valid = (gap.numbers.start + count - 1) % count;
    let from_zero = |n: u128| (n % count).min(count - n % count);
    if wanted == 1 && !(first_valid == 0 && last_valid == 1) {
        let last = gap.numbers.end().saturating_sub(1);
        return from_zero(last) <= from_zero(gap.numbers.start);
    }
    first_valid <= last_valid
        && match first_valid + last_valid < count {
            true => wanted <= first_valid,
            false => count < last_valid + wanted,
        }
}

struct Plan {
    size: u64,
    align: u64,
    starts: Vec<u64>,
    tag: (u64, u64),
    tags: Vec<Option<u128>>,
    untagged: Option<usize>,
    niche: Niche,
}

fn cases_align(cases: &[Case]) -> u64 {
    cases.iter().map(|it| it.align).max().unwrap_or(1).max(1)
}

fn with_no_tag(cases: &[Case]) -> Plan {
    let only = cases.iter().find(|it| it.is_present());
    let align = cases_align(cases);
    let size = cases.iter().map(|it| it.size).max().unwrap_or(0);
    Plan {
        size: round_up(size, align),
        align,
        starts: vec![0; cases.len()],
        tag: (0, 0),
        tags: vec![None; cases.len()],
        untagged: only.map(|it| it.index),
        niche: only.map(|it| it.niche).unwrap_or_default(),
    }
}

fn discriminants(cases: &[Case]) -> Vec<i128> {
    let inhabited = cases.iter().filter(|it| !it.has_no_values());
    inhabited.map(|it| it.discriminant).collect()
}

fn tag_size(cases: &[Case]) -> u64 {
    let numbers = discriminants(cases);
    let aligns = cases.iter().map(|it| it.first_field_align().unwrap_or(32));
    let room = aligns.min().unwrap_or(32).min(32);
    let narrowest = [1, 2, 4].into_iter().find(|&it| fits_in(it, &numbers));
    let narrowest = narrowest.unwrap_or(8);
    // An integer of 16 bytes or fewer is aligned to its size.
    match room <= 16 {
        true => narrowest.max(room.min(8)),
        false => narrowest,
    }
}

fn with_tag_in_front(cases: &[Case], size: u64) -> Plan {
    let align = size.min(16).max(cases_align(cases));
    let count = power(size.into());
    let number = |it: i128| it.rem_euclid(count as i128) as u128;
    let ends = cases.iter().map(|it| {
        let offsets = place(&it.extents, &it.order, size);
        fields_end(&it.extents, &offsets)
    });
    let last = ends.max().unwrap_or(0).max(size);
    let used: Vec<u128> = discriminants(cases).into_iter().map(number).collect();
    let tag_of = |it: &Case| (!it.has_no_values()).then(|| number(it.discriminant));
    Plan {
        size: round_up(last, align),
        align,
        starts: vec![size; cases.len()],
        tag: (0, size),
        tags: cases.iter().map(tag_of).collect(),
        untagged: None,
        niche: Niche {
            bytes: Range {
                start: 0,
                size: size.into(),
            },
            numbers: longest_gap(count, &used),
        },
    }
}

fn with_tag_in_niche(cases: &[Case]) -> Option<Plan> {
    let every: Vec<usize> = (0..cases.len()).collect();
    let host = last_best(&every, |&it| cases[it].size.into())?;
    let gap = cases[host].niche;
    let present = cases.iter().filter(|it| it.is_present());
    let guests: Vec<usize> = present
        .map(|it| it.index)
        .filter(|&it| it != host)
        .collect();
    let lowest = guests.iter().copied().fold(cases.len(), usize::min);
    let highest = guests.iter().copied().max().unwrap_or(0);
    let indices = Range {
        start: lowest as u128,
        size: (highest as u128 + 1).saturating_sub(lowest as u128),
    };
    if indices.size > gap.numbers.size {
        return None;
    }
    let left = gap.numbers.size - indices.size;
    let at_end = takes_the_end(gap, indices.size);
    let first_tag = gap.numbers.start + if at_end { left } else { 0 };
    let align = cases_align(cases);
    let size = round_up(cases[host].size, align);
    let start = |it: &Case| {
        if it.index == host || u128::from(it.size) <= gap.bytes.start {
            0
        } else {
            round_up(gap.bytes.end() as u64, it.align)
        }
    };
    if cases
        .iter()
        .any(|it| start(it).saturating_add(it.size) > size)
    {
        return None;
    }
    let tag_of = |it: &Case| {
        let index = it.index as u128;
        let is_guest = indices.has(index) && it.index != host;
        is_guest.then(|| (first_tag + index - indices.start) % power(gap.bytes.size))
    };
    Some(Plan {
        size,
        align,
        starts: cases.iter().map(start).collect(),
        tag: (gap.bytes.start as u64, gap.bytes.size as u64),
        tags: cases.iter().map(tag_of).collect(),
        untagged: Some(host),
        niche: Niche {
            bytes: gap.bytes,
            numbers: Range {
                start: gap.numbers.start + if at_end { 0 } else { indices.size },
                size: left,
            },
        },
    })
}

fn best_plan(cases: &[Case]) -> Plan {
    if cases.iter().filter(|it| it.is_present()).count() <= 1 {
        return with_no_tag(cases);
    }
    let plain = with_tag_in_front(cases, tag_size(cases));
    match with_tag_in_niche(cases) {
        Some(other)
            if other.size < plain.size
                || other.size == plain.size
                    && plain.niche.numbers.size < other.niche.numbers.size =>
        {
            other
        }
        _ => plain,
    }
}

/// The shapes that were asked for so far.
#[derive(Default)]
pub struct Layouts(HashMap<Id, Rc<Shape>>);

impl Layouts {
    pub fn of(&mut self, types: &mut Types, id: Id) -> Result<Rc<Shape>> {
        self.within(types, id, 0)
    }

    fn within(&mut self, types: &mut Types, id: Id, depth: usize) -> Result<Rc<Shape>> {
        if let Some(it) = self.0.get(&id) {
            return Ok(it.clone());
        }
        // Rattle's default limit.
        if depth > 128 {
            return Err(format!("{} nests too deeply", types.name(id)));
        }
        let from_zero = |size: u64, start: u128, count: u128| Niche {
            bytes: Range {
                start: 0,
                size: size.into(),
            },
            numbers: Range { start, size: count },
        };
        let none = Niche::default();
        let shape = match types.get(id).clone() {
            Type::Unit => Shape::plain(0, 1, none),
            Type::Bool => Shape::plain(1, 1, from_zero(1, 2, 254)),
            Type::Usize | Type::Isize => Shape::plain(8, 8, none),
            Type::RawPointer => Shape::plain(8, 8, from_zero(8, 0, 0)),
            Type::NonNull => Shape::plain(8, 8, from_zero(8, 0, 1)),
            Type::Int(it) => {
                let size = u64::from(it.bits() / 8);
                Shape::plain(size, size.min(16), none)
            }
            Type::Float(it) | Type::MaybeNan(it) => {
                let size = if it == Format::F32 { 4 } else { 8 };
                Shape::plain(size, size, none)
            }
            Type::Array(element, count) => {
                let element = self.within(types, element, depth + 1)?;
                let size = element
                    .size
                    .checked_mul(count)
                    .ok_or("an array is too large")?;
                Shape {
                    inhabited: count == 0 || element.inhabited,
                    ..Shape::plain(
                        size,
                        element.align,
                        if count == 0 { none } else { element.niche },
                    )
                }
            }
            Type::Simd(lane, count) => {
                let lane = self.within(types, lane, depth + 1)?;
                let size = lane.size.checked_mul(count);
                let size = size.ok_or("a vector is too large")?;
                Shape::plain(size, size, lane.niche)
            }
            Type::MaybeUninit(inner) => {
                let inner = self.within(types, inner, depth + 1)?;
                Shape::plain(inner.size, inner.align, none)
            }
            Type::Named(name, arguments) => self.arrange(types, &name, &arguments, depth)?,
            Type::Const(_) | Type::Witness(..) => {
                return Err(format!("{} isn't a type", types.name(id)));
            }
        };
        if shape.size > i64::MAX as u64 {
            return Err(format!("{} is too large", types.name(id)));
        }
        let shape = Rc::new(shape);
        self.0.insert(id, shape.clone());
        Ok(shape)
    }

    fn arrange(
        &mut self,
        types: &mut Types,
        name: &str,
        arguments: &[Id],
        depth: usize,
    ) -> Result<Shape> {
        let variants = types.variants(name, arguments)?;
        let program = types.program;
        let definition = &program.definitions[name];
        let repr = &definition.repr;
        let mut cases = Vec::new();
        for (index, fields) in variants.iter().enumerate() {
            let fields: Result<Vec<_>> = fields
                .iter()
                .map(|&it| self.within(types, it, depth + 1))
                .collect();
            let fields = fields?;
            let order = repr.orders.get(index).map_or(&[][..], |it| it);
            let is_order = order.is_empty()
                || order.len() == fields.len() && (0..fields.len()).all(|it| order.contains(&it));
            if !is_order {
                return Err(format!(
                    "{name} has another number of fields than its order"
                ));
            }
            cases.push(Case::new(repr, index, fields));
        }
        if !repr.align.is_power_of_two() {
            return Err(format!("{name} has the alignment {}", repr.align));
        }
        let plan = match repr.tag {
            Some(it) if it.bits() > 64 => return Err(format!("{name} has a tag of 16 bytes")),
            Some(it) => with_tag_in_front(&cases, u64::from(it.bits() / 8)),
            None => best_plan(&cases),
        };
        let mut used: Vec<u128> = plan.tags.iter().flatten().copied().collect();
        used.sort_unstable();
        used.dedup();
        if used.len() != plan.tags.iter().flatten().count() {
            return Err(format!("{name} repeats a tag"));
        }
        let mut niche = plan.niche;
        if let Some((first, last)) = repr.valid {
            let count = power(plan.size.min(8).into());
            let past = (u128::from(last) + 1).min(count);
            if plan.size > 8 || u128::from(first) >= past {
                return Err(format!("{name} has another range of numbers than its size"));
            }
            niche = Niche {
                bytes: Range {
                    start: 0,
                    size: plan.size.into(),
                },
                numbers: Range {
                    start: past % count,
                    size: count - (past - u128::from(first)),
                },
            };
        }
        if repr.hides_niche {
            niche = Niche::default();
        }
        let offsets = cases
            .iter()
            .zip(&plan.starts)
            .map(|(it, &start)| place(&it.extents, &it.order, start));
        Ok(Shape {
            size: plan.size,
            align: plan.align,
            inhabited: !cases.iter().all(Case::has_no_values),
            niche,
            offsets: offsets.collect(),
            tag: plan.tag,
            tags: plan.tags,
            untagged: plan.untagged,
            valid: repr.valid,
        })
    }
}
