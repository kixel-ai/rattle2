//! Where a value's parts lie in memory. This follows `Layout/Rules.antt` in `logic/semantics/language/src` of Rattle,
//! whose names it keeps. Rattle chooses tags and niches, but not the order of fields, which a type gives.

use crate::syntax::Repr;
use crate::types::{Id, Result, Type, Types};
use std::sync::Arc;

/// The most that one type may have, so that no sum of offsets can wrap.
const MAX_BYTES: u64 = 1 << 46;

/// Rattle's default `--max-type-depth`.
const MAX_DEPTH: usize = 128;

/// How large a pointer is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Width {
    Bits32,
    Bits64,
}

impl Width {
    pub fn bytes(self) -> u64 {
        match self {
            Width::Bits32 => 4,
            Width::Bits64 => 8,
        }
    }
}

/// Pointer width and the alignment of eight-byte scalars. Only mir2rs also targets
/// 32-bit machines like i686 Linux where a u64 needs just four bytes of alignment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Abi {
    Narrow4,
    Narrow8,
    Wide,
}

impl From<Width> for Abi {
    fn from(width: Width) -> Self {
        match width {
            Width::Bits32 => Self::Narrow8,
            Width::Bits64 => Self::Wide,
        }
    }
}

impl Abi {
    pub const ALL: [Self; 3] = [Self::Narrow4, Self::Narrow8, Self::Wide];

    pub fn width(self) -> Width {
        match self {
            Self::Narrow4 | Self::Narrow8 => Width::Bits32,
            Self::Wide => Width::Bits64,
        }
    }

    // mir2rs gives 128-bit integers 16-byte alignment itself, even on 32-bit targets.
    fn int_align(self, size: u64) -> u64 {
        match (self, size) {
            (Self::Narrow4, 8) => 4,
            _ => size.min(16),
        }
    }
}

/// Numbers that some bytes of a valid value never hold, such as 2 to 255 for a `bool`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
struct Niche {
    start: u64,
    size: u64,
    /// The first number, and how many there are. They may run past the largest number, and then wrap around.
    first: u128,
    count: u128,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Layout {
    pub size: u64,
    pub align: u64,
    is_inhabited: bool,
    niche: Niche,
    /// By variant, and then by field number.
    pub offsets: Vec<Vec<u64>>,
    /// Where the bytes are that tell variants apart, and how many.
    pub tag: (u64, u64),
    /// The number that each variant puts there, if any.
    pub tags: Vec<Option<u128>>,
    /// The variant that every other number stands for.
    pub untagged: Option<usize>,
}

impl Layout {
    fn scalar(size: u64) -> Layout {
        Layout {
            size,
            align: size.max(1),
            is_inhabited: true,
            niche: Niche::default(),
            offsets: Vec::new(),
            tag: (0, 0),
            tags: Vec::new(),
            untagged: None,
        }
    }

    fn int(size: u64, abi: Abi) -> Layout {
        Layout {
            align: abi.int_align(size),
            ..Layout::scalar(size)
        }
    }

    fn with_niche(self, first: u128, count: u128) -> Layout {
        let niche = Niche {
            start: 0,
            size: self.size,
            first,
            count,
        };
        Layout { niche, ..self }
    }

    fn takes_no_room(&self) -> bool {
        self.size == 0 && self.align == 1
    }
}

fn numbers(size: u64) -> u128 {
    debug_assert!(size <= 8);
    1u128 << (8 * size)
}

/// The last item with the highest score.
fn last_best<T: Copy>(items: &[T], score: impl Fn(T) -> u128) -> Option<T> {
    items.iter().copied().max_by_key(|&it| score(it))
}

/// The largest niche. Of equals it is the first in memory, unless the last has more room before it than the first has
/// after it.
fn best_niche(size: u64, niches: &[Niche]) -> Niche {
    let most = niches.iter().map(|it| it.count).max().unwrap_or(0).max(1);
    let equals: Vec<Niche> = niches
        .iter()
        .copied()
        .filter(|it| it.count >= most)
        .collect();
    let first = last_best(&equals, |it| size.saturating_sub(it.start).into());
    let last = last_best(&equals, |it| it.start.into());
    match (first, last) {
        (Some(first), Some(last)) => {
            if first.start > 0 && size.saturating_sub(first.start + first.size) < last.start {
                last
            } else {
                first
            }
        }
        _ => Niche::default(),
    }
}

/// A variant, with the size, alignment and niche that it would have as a struct.
struct Case {
    index: usize,
    discriminant: i64,
    /// The field numbers as they lie in memory.
    order: Vec<usize>,
    fields: Vec<Arc<Layout>>,
    size: u64,
    align: u64,
    niche: Niche,
}

impl Case {
    fn new(repr: &Repr, index: usize, fields: Vec<Arc<Layout>>) -> Result<Case> {
        let given = repr.orders.get(index).filter(|it| !it.is_empty());
        let mut case = Case {
            index,
            discriminant: *repr.discriminants.get(index).unwrap_or(&(index as i64)),
            order: given.cloned().unwrap_or((0..fields.len()).collect()),
            align: fields
                .iter()
                .map(|it| it.align)
                .fold(repr.align.max(1), u64::max),
            fields,
            size: 0,
            niche: Niche::default(),
        };
        let (offsets, end) = case.place(0)?;
        case.size = end
            .checked_next_multiple_of(case.align)
            .filter(|&size| size <= MAX_BYTES)
            .ok_or_else(|| "type layout exceeds the maximum size".to_owned())?;
        let niches: Result<Vec<Niche>> = case
            .fields
            .iter()
            .zip(offsets)
            .map(|(field, offset)| {
                Ok(Niche {
                    start: offset
                        .checked_add(field.niche.start)
                        .filter(|&start| start <= MAX_BYTES)
                        .ok_or_else(|| "type layout exceeds the maximum size".to_owned())?,
                    ..field.niche
                })
            })
            .collect();
        let niches = niches?;
        case.niche = best_niche(case.size, &niches);
        Ok(case)
    }

    /// Each field's offset by its number, and where the last one ends.
    fn place(&self, start: u64) -> Result<(Vec<u64>, u64)> {
        let mut offsets = vec![0; self.fields.len()];
        let mut end = start;
        // Without fields, nothing ends anywhere.
        let mut last = 0;
        for &index in &self.order {
            offsets[index] = end
                .checked_next_multiple_of(self.fields[index].align)
                .filter(|&offset| offset <= MAX_BYTES)
                .ok_or_else(|| "type layout exceeds the maximum size".to_owned())?;
            end = offsets[index]
                .checked_add(self.fields[index].size)
                .filter(|&end| end <= MAX_BYTES)
                .ok_or_else(|| "type layout exceeds the maximum size".to_owned())?;
            last = end;
        }
        Ok((offsets, last))
    }

    fn has_no_values(&self) -> bool {
        self.fields.iter().any(|it| !it.is_inhabited)
    }

    /// A variant with no values still needs its room, since a program may write some of its fields.
    fn is_present(&self) -> bool {
        !(self.has_no_values() && self.fields.iter().all(|it| it.takes_no_room()))
    }
}

/// The longest run of numbers that has none of these. Of equals it is the one after the greatest, and otherwise the
/// lowest.
fn longest_gap(count: u128, used: &[u128]) -> (u128, u128) {
    let steps = |from: u128, to: u128| (to + count - from - 1) % count;
    let greatest = used.iter().copied().max().unwrap_or(0);
    let gaps: Vec<(u128, u128)> = used
        .iter()
        .map(|&from| {
            let free = used.iter().map(|&to| steps(from, to)).min();
            (from, free.unwrap_or(count).min(count))
        })
        .collect();
    match last_best(&gaps, |(from, free)| free * count + steps(from, greatest)) {
        Some((from, free)) => ((from + 1) % count, free),
        None => (1, count - 1),
    }
}

/// Whether to take tags from a niche's end and not from its start. This keeps them near zero.
fn takes_the_end(gap: Niche, wanted: u128) -> bool {
    let count = numbers(gap.size);
    let end = gap.first + gap.count;
    let (first_valid, last_valid) = (end % count, (gap.first + count - 1) % count);
    let from_zero = |n: u128| (n % count).min(count - n % count);
    let is_like_bool = first_valid == 0 && last_valid == 1;
    if wanted == 1 && !is_like_bool {
        return from_zero(end.saturating_sub(1)) <= from_zero(gap.first);
    }
    let has_room = if first_valid + last_valid < count {
        wanted <= first_valid
    } else {
        count < last_valid + wanted
    };
    first_valid <= last_valid && has_room
}

struct Plan {
    size: u64,
    align: u64,
    /// Where each variant's fields begin.
    starts: Vec<u64>,
    tag: (u64, u64),
    tags: Vec<Option<u128>>,
    untagged: Option<usize>,
    niche: Niche,
}

/// The fewest bytes that hold the discriminants, widened over any padding that would follow.
fn tag_size(cases: &[Case], discriminants: &[i64], abi: Abi) -> u64 {
    let room = cases
        .iter()
        .map(|case| {
            let fields = case.order.iter().map(|&it| &case.fields[it]);
            let mut roomy = fields.filter(|it| !it.takes_no_room());
            roomy.next().map_or(32, |it| it.align)
        })
        .fold(32, u64::min);
    let fits = |size: &u64| {
        let bits = 8 * size;
        let has_negative = discriminants.iter().any(|&it| it < 0);
        discriminants.iter().all(|&it| {
            if has_negative {
                -(1i128 << (bits - 1)) <= it.into() && i128::from(it) < 1 << (bits - 1)
            } else {
                i128::from(it) < 1 << bits
            }
        })
    };
    let narrowest = [1, 2, 4].into_iter().find(fits).unwrap_or(8);
    if room <= 16 && abi.int_align(room) == room {
        narrowest.max(room.min(8))
    } else {
        narrowest
    }
}

fn with_tag_in_front(
    cases: &[Case],
    size: Option<u64>,
    cases_align: u64,
    abi: Abi,
) -> Result<Plan> {
    let discriminants: Vec<i64> = cases
        .iter()
        .filter(|it| !it.has_no_values())
        .map(|it| it.discriminant)
        .collect();
    let size = size.unwrap_or_else(|| tag_size(cases, &discriminants, abi));
    let align = abi.int_align(size).max(cases_align);
    let number = |it: i64| (it as i128).rem_euclid(numbers(size) as i128) as u128;
    let end = cases
        .iter()
        .map(|it| it.place(size).map(|(_, end)| end))
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .fold(size, u64::max);
    let used: Vec<u128> = discriminants.iter().map(|&it| number(it)).collect();
    let (first, count) = longest_gap(numbers(size), &used);
    Ok(Plan {
        size: end
            .checked_next_multiple_of(align)
            .filter(|&size| size <= MAX_BYTES)
            .ok_or_else(|| "type layout exceeds the maximum size".to_owned())?,
        align,
        starts: vec![size; cases.len()],
        tag: (0, size),
        tags: cases
            .iter()
            .map(|it| (!it.has_no_values()).then(|| number(it.discriminant)))
            .collect(),
        untagged: None,
        niche: Niche {
            start: 0,
            size,
            first,
            count,
        },
    })
}

/// The tag is in the largest variant's niche, and every other variant goes before or after it.
fn with_tag_in_niche(cases: &[Case], cases_align: u64) -> Result<Option<Plan>> {
    let all: Vec<usize> = (0..cases.len()).collect();
    let Some(host_index) = last_best(&all, |it| cases[it].size.into()) else {
        return Ok(None);
    };
    let host = &cases[host_index];
    let gap = host.niche;
    let guests = || {
        let present = cases.iter().filter(|it| it.is_present());
        present.map(|it| it.index).filter(|&it| it != host.index)
    };
    let lowest = guests().min().unwrap_or(cases.len()).min(cases.len());
    let wanted = (guests().max().unwrap_or(0) + 1).saturating_sub(lowest);
    if wanted as u128 > gap.count {
        return Ok(None);
    }
    let left = gap.count - wanted as u128;
    let at_end = takes_the_end(gap, wanted as u128);
    let first_tag = gap.first + if at_end { left } else { 0 };
    let size = host
        .size
        .checked_next_multiple_of(cases_align)
        .filter(|&size| size <= MAX_BYTES)
        .ok_or_else(|| "type layout exceeds the maximum size".to_owned())?;
    let start = |case: &Case| -> Result<u64> {
        if case.index == host.index || case.size <= gap.start {
            Ok(0)
        } else {
            gap.start
                .checked_add(gap.size)
                .and_then(|start| start.checked_next_multiple_of(case.align))
                .filter(|&start| start <= MAX_BYTES)
                .ok_or_else(|| "type layout exceeds the maximum size".to_owned())
        }
    };
    let starts: Vec<u64> = cases.iter().map(start).collect::<Result<_>>()?;
    for (it, &start) in cases.iter().zip(&starts) {
        let end = start
            .checked_add(it.size)
            .filter(|&end| end <= MAX_BYTES)
            .ok_or_else(|| "type layout exceeds the maximum size".to_owned())?;
        if end > size {
            return Ok(None);
        }
    }
    Ok(Some(Plan {
        size,
        align: cases_align,
        starts,
        tag: (gap.start, gap.size),
        tags: cases
            .iter()
            .map(|it| {
                let is_guest =
                    (lowest..lowest + wanted).contains(&it.index) && it.index != host.index;
                is_guest.then(|| (first_tag + (it.index - lowest) as u128) % numbers(gap.size))
            })
            .collect(),
        untagged: Some(host.index),
        niche: Niche {
            first: (gap.first + if at_end { 0 } else { wanted as u128 }) % numbers(gap.size),
            count: left,
            ..gap
        },
    }))
}

fn plan(repr: &Repr, cases: &[Case], abi: Abi) -> Result<Plan> {
    let cases_align = cases.iter().map(|it| it.align).fold(1, u64::max);
    if let Some(tag) = repr.tag {
        return with_tag_in_front(cases, Some(u64::from(tag.bits()) / 8), cases_align, abi);
    }
    let mut present = cases.iter().filter(|it| it.is_present());
    let only = present.next();
    if present.next().is_none() {
        let size = cases.iter().map(|it| it.size).max().unwrap_or(0);
        return Ok(Plan {
            size: size
                .checked_next_multiple_of(cases_align)
                .filter(|&size| size <= MAX_BYTES)
                .ok_or_else(|| "type layout exceeds the maximum size".to_owned())?,
            align: cases_align,
            starts: vec![0; cases.len()],
            tag: (0, 0),
            tags: vec![None; cases.len()],
            untagged: only.map(|it| it.index),
            niche: only.map_or(Niche::default(), |it| it.niche),
        });
    }
    let plain = with_tag_in_front(cases, None, cases_align, abi)?;
    match with_tag_in_niche(cases, cases_align)? {
        Some(other)
            if other.size < plain.size
                || other.size == plain.size && plain.niche.count < other.niche.count =>
        {
            Ok(other)
        }
        _ => Ok(plain),
    }
}

impl Types<'_> {
    pub fn layout(&mut self, id: Id, abi: impl Into<Abi>) -> Result<Arc<Layout>> {
        self.layout_within(id, abi.into(), 0)
    }

    fn layout_within(&mut self, id: Id, abi: Abi, depth: usize) -> Result<Arc<Layout>> {
        if let Some(layout) = self.layouts.get(&(id, abi)) {
            return Ok(layout.clone());
        }
        if depth > MAX_DEPTH {
            return Err(format!("the type {} nests too deeply", self.name(id)));
        }
        let pointer = abi.width().bytes();
        let layout = match self.get(id).clone() {
            Type::Unit => Layout::scalar(0),
            Type::Bool => Layout::scalar(1).with_niche(2, 254),
            Type::Usize | Type::Isize => Layout::scalar(pointer),
            Type::RawPointer => Layout::scalar(pointer).with_niche(0, 0),
            Type::NonNull => Layout::scalar(pointer).with_niche(0, 1),
            Type::Int(int) => Layout::int(u64::from(int.bits()) / 8, abi),
            Type::Float(format) | Type::MaybeNan(format) => {
                let size = match format {
                    crate::syntax::Format::F32 => 4,
                    crate::syntax::Format::F64 => 8,
                };
                Layout::int(size, abi)
            }
            Type::Array(element, len) => {
                let element = self.layout_within(element, abi, depth + 1)?;
                let size = element
                    .size
                    .checked_mul(len)
                    .filter(|&size| size <= MAX_BYTES)
                    .ok_or_else(|| {
                        format!("no translation for a type as large as {}", self.name(id))
                    })?;
                Layout {
                    size,
                    is_inhabited: len == 0 || element.is_inhabited,
                    niche: if len == 0 {
                        Niche::default()
                    } else {
                        element.niche
                    },
                    align: element.align,
                    ..Layout::scalar(0)
                }
            }
            // It lies in memory as an array does, but is aligned to its size.
            Type::Simd(lane, count) => {
                let lane = self.layout_within(lane, abi, depth + 1)?;
                let size = lane.size.checked_mul(count);
                // A vector is aligned to its size, which has to be a power of two for that.
                let size = size.filter(|it| count.is_power_of_two() && it.is_power_of_two());
                let Some(size) = size else {
                    return Err(format!("no layout for the vector {}", self.name(id)));
                };
                Layout {
                    niche: lane.niche,
                    ..Layout::scalar(size)
                }
            }
            Type::MaybeUninit(inner) => {
                let inner = self.layout_within(inner, abi, depth + 1)?;
                Layout {
                    size: inner.size,
                    align: inner.align,
                    ..Layout::scalar(0)
                }
            }
            Type::Named(name, _) if self.hidden.contains(&name) => {
                return Err(format!(
                    "only C knows what is in {name}, so nothing here can look into one, copy it or drop it"
                ));
            }
            Type::Named(name, arguments) => self.aggregate(&name, &arguments, abi, depth)?,
            Type::Const(_) | Type::Witness(..) => {
                return Err(format!("{} isn't a type", self.name(id)));
            }
        };
        if layout.size > MAX_BYTES {
            return Err(format!(
                "no translation for a type as large as {}",
                self.name(id)
            ));
        }
        let layout = Arc::new(layout);
        self.layouts.insert((id, abi), layout.clone());
        Ok(layout)
    }

    fn aggregate(
        &mut self,
        name: &str,
        arguments: &[Id],
        abi: Abi,
        depth: usize,
    ) -> Result<Layout> {
        let variants = self.variants(name, arguments)?;
        let definition = &self.program.definitions[name];
        let repr = &definition.repr;
        if repr.align == 0 || !repr.align.is_power_of_two() || repr.align > MAX_BYTES {
            return Err(format!("the type {name} has the alignment {}", repr.align));
        }
        if let Some(tag) = repr.tag
            && tag.bits() > 64
        {
            return Err(format!("the type {name} has a tag of 16 bytes"));
        }
        let mut cases = Vec::new();
        for (index, fields) in variants.iter().enumerate() {
            let fields: Result<Vec<_>> = fields
                .iter()
                .map(|&it| self.layout_within(it, abi, depth + 1))
                .collect();
            cases.push(Case::new(repr, index, fields?)?);
        }
        if !repr.discriminants.is_empty() && repr.discriminants.len() != variants.len() {
            return Err(format!(
                "the type {name} has the wrong number of discriminants"
            ));
        }
        if let Some(tag) = repr.tag {
            let bits = tag.bits();
            let fits = |&value: &i64| {
                if tag.is_signed() {
                    let value = i128::from(value);
                    value >= -(1i128 << (bits - 1)) && value < (1i128 << (bits - 1))
                } else {
                    value >= 0 && i128::from(value) < (1i128 << bits)
                }
            };
            if repr.discriminants.iter().any(|value| !fits(value)) {
                return Err(format!(
                    "the type {name} has a discriminant outside its tag"
                ));
            }
        }
        let plan = plan(repr, &cases, abi)?;
        let mut used: Vec<u128> = plan.tags.iter().flatten().copied().collect();
        used.sort();
        if used.windows(2).any(|it| it[0] == it[1]) {
            return Err(format!("the type {name} repeats a tag"));
        }
        let mut niche = plan.niche;
        if let Some((first, last)) = repr.valid {
            if plan.size == 0 || !plan.size.is_power_of_two() || plan.size > 8 {
                return Err(format!("the type {name} has an invalid repr.valid size"));
            }
            let count = numbers(plan.size);
            let past = (u128::from(last) + 1).min(count);
            let first = u128::from(first);
            if plan.size > 8 || first >= past {
                return Err(format!("the type {name} has no valid number"));
            }
            niche = Niche {
                start: 0,
                size: plan.size,
                first: past % count,
                count: count - (past - first),
            };
        }
        if definition.repr.hides_niche {
            niche = Niche::default();
        }
        Ok(Layout {
            size: plan.size,
            align: plan.align,
            is_inhabited: !cases.iter().all(Case::has_no_values),
            niche,
            offsets: cases
                .iter()
                .zip(&plan.starts)
                .map(|(case, &start)| case.place(start).map(|(offsets, _)| offsets))
                .collect::<Result<Vec<_>>>()?,
            tag: plan.tag,
            tags: plan.tags,
            untagged: plan.untagged,
        })
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn refuses_checked_offset_overflow_after_many_fields() {
        let field = Arc::new(Layout::scalar(MAX_BYTES));
        let fields = vec![field; 1 << 18];
        let repr = Repr {
            align: 1,
            ..Repr::default()
        };
        assert!(Case::new(&repr, 0, fields).is_err());
    }
}
