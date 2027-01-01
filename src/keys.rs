//! Finding equal keys: the core of `group` and `join`.
use crate::parallel::{self, Buffer, Cells};
use crate::table::Column;
use crate::text::FastHasher;
use std::borrow::Cow;
use std::hash::Hasher;

pub const NONE: u32 = u32::MAX;

/// The key of every row as a single number.
pub struct Keys<'a> {
    pub numbers: Cow<'a, [u64]>,
    columns: Vec<&'a Column>,
}

/// Turns the keys of tables into numbers that can be compared between the
/// tables. Also returns whether equal numbers always mean equal keys; if not,
/// the numbers are hashes.
pub fn number<'a>(tables: &[(Vec<&'a Column>, usize)]) -> (Vec<Keys<'a>>, bool) {
    let wide = tables[0].0.len();
    if wide == 1 {
        let keys = |(columns, _): &(Vec<&'a Column>, usize)| {
            let column: &'a [i64] = columns[0];
            // SAFETY: both are plain 8-byte numbers.
            let numbers =
                unsafe { std::slice::from_raw_parts(column.as_ptr() as *const u64, column.len()) };
            Keys { numbers: numbers.into(), columns: columns.clone() }
        };
        return (tables.iter().map(keys).collect(), true);
    }
    // If the ranges of the columns are narrow enough, they fit side by side.
    let mut places = Vec::new();
    let mut used = 0;
    for c in 0..wide {
        let range = tables.iter().filter_map(|(columns, _)| range(columns[c])).reduce(both);
        let (low, high) = range.unwrap_or((0, 0));
        places.push((low, used));
        used += 64 - high.wrapping_sub(low).leading_zeros();
    }
    let exact = used <= 64;
    let keys = tables
        .iter()
        .map(|(columns, rows)| {
            let numbers = if exact {
                parallel::fill(*rows, |row| {
                    columns.iter().zip(&places).fold(0u64, |n, (column, (low, shift))| {
                        n | (column[row].wrapping_sub(*low) as u64).unbounded_shl(*shift)
                    })
                })
            } else {
                parallel::fill(*rows, |row| {
                    let mut h = FastHasher::default();
                    columns.iter().for_each(|column| h.write_i64(column[row]));
                    h.finish()
                })
            };
            Keys { numbers: numbers.into(), columns: columns.clone() }
        })
        .collect();
    (keys, exact)
}

fn both(a: (i64, i64), b: (i64, i64)) -> (i64, i64) {
    (a.0.min(b.0), a.1.max(b.1))
}

/// The lowest and the highest value.
pub fn range(column: &[i64]) -> Option<(i64, i64)> {
    parallel::map(column.len(), parallel::parts(column.len()), |part| {
        let part = &column[part];
        let first = *part.first()?;
        Some(part.iter().fold((first, first), |r, v| both(r, (*v, *v))))
    })
    .into_iter()
    .flatten()
    .reduce(both)
}

#[inline(always)]
fn hash(number: u64) -> u64 {
    let h = number.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    (h ^ (h >> 32)).wrapping_mul(0xd6e8_feb8_6659_fd93)
}

/// Numbers distinct keys in order of first appearance.
struct Groups<'a> {
    keys: &'a Keys<'a>,
    exact: bool,
    slots: Vec<u32>,
    /// The first row of each group, and its key.
    first: Vec<u32>,
    numbers: Vec<u64>,
}

impl<'a> Groups<'a> {
    fn new(keys: &'a Keys<'a>, exact: bool) -> Self {
        Groups { keys, exact, slots: vec![NONE; 256], first: Vec::new(), numbers: Vec::new() }
    }

    #[inline(always)]
    fn id(&mut self, row: u32, number: u64) -> u32 {
        let mask = self.slots.len() - 1;
        let mut i = hash(number) as usize & mask;
        loop {
            let g = self.slots[i];
            if g == NONE {
                break;
            }
            if self.numbers[g as usize] == number
                && (self.exact || self.keys.same(self.first[g as usize], self.keys, row))
            {
                return g;
            }
            i = (i + 1) & mask;
        }
        let g = self.first.len() as u32;
        self.slots[i] = g;
        self.first.push(row);
        self.numbers.push(number);
        if self.first.len() * 2 > self.slots.len() {
            self.grow();
        }
        g
    }

    #[cold]
    fn grow(&mut self) {
        let mask = self.slots.len() * 4 - 1;
        let mut slots = vec![NONE; mask + 1];
        for (g, number) in self.numbers.iter().enumerate() {
            let mut i = hash(*number) as usize & mask;
            while slots[i] != NONE {
                i = (i + 1) & mask;
            }
            slots[i] = g as u32;
        }
        self.slots = slots;
    }
}

impl Keys<'_> {
    fn same(&self, row: u32, other: &Keys, other_row: u32) -> bool {
        let mut pairs = self.columns.iter().zip(&other.columns);
        pairs.all(|(a, b)| a[row as usize] == b[other_row as usize])
    }
}

/// The group of every row, and the first row of every group.
pub fn group_ids(keys: &[Column], rows: usize) -> (Vec<u32>, Vec<u32>) {
    let (list, exact) = number(&[(keys.iter().collect(), rows)]);
    let keys = &list[0];
    let numbers = &keys.numbers[..];
    // Keys from a small range are looked up directly.
    let small = (rows / 8).clamp(1 << 16, 1 << 20) as u64;
    if exact && let Some((low, _)) = narrow(numbers, small) {
        let size = small as usize;
        let place = |row: usize| numbers[row].wrapping_sub(low) as usize;
        return in_parts(
            rows,
            || (vec![NONE; size], Vec::new()),
            |(seen, first): &mut (Vec<u32>, Vec<u32>), row| {
                let slot = &mut seen[place(row as usize)];
                if *slot == NONE {
                    *slot = first.len() as u32;
                    first.push(row);
                }
                *slot
            },
            |(_, first)| first,
        );
    }
    if parallel::parts(rows) > 1 && mostly_different(numbers) {
        return by_hash(keys, exact);
    }
    in_parts(
        rows,
        || Groups::new(keys, exact),
        |groups, row| groups.id(row, numbers[row as usize]),
        |groups| groups.first,
    )
}

/// The range of the numbers if it is smaller than `size`.
fn narrow(numbers: &[u64], size: u64) -> Option<(u64, u64)> {
    // SAFETY: both are plain 8-byte numbers.
    let signed =
        unsafe { std::slice::from_raw_parts(numbers.as_ptr() as *const i64, numbers.len()) };
    let (low, high) = range(signed)?;
    let span = high.wrapping_sub(low) as u64;
    (span < size).then_some((low as u64, span))
}

/// Guesses from some rows whether there are many groups.
fn mostly_different(numbers: &[u64]) -> bool {
    const SAMPLE: usize = 1 << 14;
    let mut some: Vec<u64> = (0..SAMPLE).map(|i| numbers[numbers.len() / SAMPLE * i]).collect();
    some.sort_unstable();
    some.dedup();
    some.len() > SAMPLE / 2
}

/// Every core numbers the groups in its part of the rows. Then the numbers
/// are made the same everywhere.
fn in_parts<G: Send>(
    rows: usize,
    start: impl Fn() -> G + Sync,
    id: impl Fn(&mut G, u32) -> u32 + Sync,
    finish: impl Fn(G) -> Vec<u32> + Sync,
) -> (Vec<u32>, Vec<u32>) {
    let mut ids = Buffer::new(rows);
    let cells = ids.cells();
    let firsts = parallel::map(rows, parallel::parts(rows), |range| {
        let mut groups = start();
        // SAFETY: every part writes its own rows.
        range.clone().for_each(|row| unsafe { cells.set(row, id(&mut groups, row as u32)) });
        (range, finish(groups))
    });
    // SAFETY: the parts cover all rows.
    let mut ids = unsafe { ids.done() };
    if firsts.len() == 1 {
        return (ids, firsts.into_iter().next().unwrap().1);
    }
    let mut all = start();
    let renamed: Vec<_> = firsts
        .into_iter()
        .map(|(range, first)| {
            (range, first.into_iter().map(|row| id(&mut all, row)).collect::<Vec<u32>>())
        })
        .collect();
    let cells = Cells::of(&mut ids);
    parallel::each(renamed, |(range, new)| {
        // SAFETY: every part has its own rows.
        unsafe { cells.slice(range) }.iter_mut().for_each(|g| *g = new[*g as usize]);
    });
    (ids, finish(all))
}

/// For many groups: rows are first sorted into bins by the hash of their key,
/// so that each bin has its own groups and a table that fits in the cache.
fn by_hash(keys: &Keys, exact: bool) -> (Vec<u32>, Vec<u32>) {
    const BITS: u32 = 7;
    let rows = keys.numbers.len();
    let parts = parallel::parts(rows);
    let bin = |number: u64| (hash(number) >> (64 - BITS)) as usize;
    let (sorted, starts) = scatter(rows, 1 << BITS, parts, |row| {
        let number = keys.numbers[row];
        (bin(number), (number, row as u32))
    });
    let mut ids = Buffer::new(rows);
    let cells = ids.cells();
    // Groups are numbered in order of first appearance, so the rows that come
    // first in their group are marked and counted.
    let mut marks = vec![0u32; rows];
    let mark = Cells::of(&mut marks);
    let mut local = Buffer::new(rows);
    let local = local.cells();
    let firsts: Vec<std::sync::OnceLock<Vec<u32>>> =
        (0..1 << BITS).map(|_| Default::default()).collect();
    parallel::queue(1 << BITS, parts, |b| {
        let mut groups = Groups::new(keys, exact);
        let range = starts[b]..starts[b + 1];
        for (at, (number, row)) in range.clone().zip(&sorted[range]) {
            // SAFETY: bins do not share places or rows.
            unsafe { local.set(at, groups.id(*row, *number)) };
        }
        groups.first.iter().for_each(|row| unsafe { mark.set(*row as usize, 1) });
        firsts[b].set(groups.first).unwrap();
    });
    let mut first = Vec::new();
    for (row, m) in marks.iter_mut().enumerate() {
        if *m == 1 {
            *m = first.len() as u32;
            first.push(row as u32);
        }
    }
    parallel::queue(1 << BITS, parts, |b| {
        let new: Vec<u32> =
            firsts[b].get().unwrap().iter().map(|row| marks[*row as usize]).collect();
        let range = starts[b]..starts[b + 1];
        for (at, (_, row)) in range.clone().zip(&sorted[range]) {
            // SAFETY: as above.
            unsafe { cells.set(*row as usize, new[local.get(at) as usize]) };
        }
    });
    // SAFETY: every row is in one bin.
    (unsafe { ids.done() }, first)
}

/// Moves items into bins, keeping their order, and returns where each bin starts.
pub fn scatter<T: Copy + Send + Sync>(
    rows: usize,
    bins: usize,
    parts: usize,
    item: impl Fn(usize) -> (usize, T) + Sync,
) -> (Vec<T>, Vec<usize>) {
    let counts = parallel::map(rows, parts, |range| {
        let mut counts = vec![0; bins];
        range.for_each(|row| counts[item(row).0] += 1);
        counts
    });
    let mut at = 0;
    let mut starts = Vec::with_capacity(bins + 1);
    let mut places = vec![Vec::with_capacity(bins); parts];
    for b in 0..bins {
        starts.push(at);
        for (place, count) in places.iter_mut().zip(&counts) {
            place.push(at);
            at += count[b];
        }
    }
    starts.push(at);
    let mut out = Buffer::new(rows);
    let cells = out.cells();
    let work = (0..parts).zip(places).collect();
    parallel::each(work, |(i, mut place): (usize, Vec<usize>)| {
        for row in rows * i / parts..rows * (i + 1) / parts {
            let (b, value) = item(row);
            // SAFETY: the counts give every row a place of its own.
            unsafe { cells.set(place[b], value) };
            place[b] += 1;
        }
    });
    // SAFETY: there are as many places as rows.
    (unsafe { out.done() }, starts)
}

/// The rows of a table by key.
pub struct Index<'a> {
    keys: Keys<'a>,
    exact: bool,
    heads: Heads,
    /// The next row with the same key, if any key occurs more than once.
    next: Option<Vec<u32>>,
}

enum Heads {
    /// Keys are places, counted from the first number.
    Direct(u64, Vec<u32>),
    /// Tables of keys and rows, chosen by hash.
    Hashed(Vec<Vec<(u64, u32)>>),
}

impl<'a> Index<'a> {
    pub fn new(keys: Keys<'a>, exact: bool) -> Self {
        let numbers = &keys.numbers[..];
        let rows = numbers.len();
        let parts = parallel::parts(rows);
        let mut next = vec![NONE; rows];
        let link = Cells::of(&mut next);
        let direct = if exact { narrow(numbers, rows as u64 * 4 + 1024) } else { None };
        let (heads, repeats) = if let Some((low, span)) = direct {
            let size = span as usize + 1;
            let mut heads = vec![NONE; size];
            let cells = Cells::of(&mut heads);
            // Every core fills a range of places from all rows. Going backwards
            // leaves the rows of a key in order.
            let repeats = parallel::map(size, parts, |range| {
                // SAFETY: the ranges do not overlap, and a row has one place.
                let mine = unsafe { cells.slice(range.clone()) };
                let mut repeats = false;
                for row in (0..rows).rev() {
                    let place = numbers[row].wrapping_sub(low) as usize;
                    if let Some(head) = mine.get_mut(place.wrapping_sub(range.start)) {
                        if *head != NONE {
                            unsafe { link.set(row, *head) };
                            repeats = true;
                        }
                        *head = row as u32;
                    }
                }
                repeats
            });
            (Heads::Direct(low, heads), repeats.contains(&true))
        } else {
            let tables = parallel::each((0..parts).collect(), |part| {
                let mine = |number| chosen(hash(number), parts) == part;
                let count = numbers.iter().filter(|n| mine(**n)).count();
                let mask = (count * 2).next_power_of_two() - 1;
                let mut slots = vec![(0, NONE); mask + 1];
                let mut repeats = false;
                for row in (0..rows as u32).rev() {
                    let number = numbers[row as usize];
                    if !mine(number) {
                        continue;
                    }
                    let mut i = hash(number) as usize & mask;
                    loop {
                        let (n, head) = slots[i];
                        if head == NONE {
                            break;
                        }
                        if n == number && (exact || keys.same(head, &keys, row)) {
                            // SAFETY: a row belongs to one part.
                            unsafe { link.set(row as usize, head) };
                            repeats = true;
                            break;
                        }
                        i = (i + 1) & mask;
                    }
                    slots[i] = (number, row);
                }
                (slots, repeats)
            });
            let (tables, repeats): (Vec<_>, Vec<bool>) = tables.into_iter().unzip();
            (Heads::Hashed(tables), repeats.contains(&true))
        };
        Index { keys, exact, heads, next: repeats.then_some(next) }
    }

    /// The first row with the key that `other` has in a row, or `NONE`.
    #[inline(always)]
    pub fn first(&self, other: &Keys, row: usize) -> u32 {
        let number = other.numbers[row];
        match &self.heads {
            Heads::Direct(low, heads) => {
                heads.get(number.wrapping_sub(*low) as usize).copied().unwrap_or(NONE)
            }
            Heads::Hashed(tables) => {
                let h = hash(number);
                let slots = &tables[chosen(h, tables.len())];
                let mask = slots.len() - 1;
                let mut i = h as usize & mask;
                loop {
                    let (n, head) = slots[i];
                    if head == NONE
                        || n == number && (self.exact || self.keys.same(head, other, row as u32))
                    {
                        return head;
                    }
                    i = (i + 1) & mask;
                }
            }
        }
    }

    /// The next row with the same key, or `NONE`.
    #[inline(always)]
    pub fn next(&self, row: u32) -> u32 {
        self.next.as_ref().map_or(NONE, |next| next[row as usize])
    }
}

fn chosen(hash: u64, parts: usize) -> usize {
    (((hash >> 32) * parts as u64) >> 32) as usize
}
