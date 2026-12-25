use super::unicode_props::{
    BINARY, FOLD, FOLD_BY_REP, GENERAL_CATEGORY, SCRIPT, SCRIPT_EXTENSIONS,
};
use super::unicode_tables::{CANON_BY_UNIT, CANON_BY_VALUE, ID_CONTINUE, ID_START};

#[inline]
pub(super) fn canonicalize(ch: u16) -> u16 {
    if ch < 0x80 {
        return if (0x61..=0x7A).contains(&ch) {
            ch - 0x20
        } else {
            ch
        };
    }
    match CANON_BY_UNIT.binary_search_by_key(&ch, |&(u, _)| u) {
        Ok(i) => CANON_BY_UNIT.get(i).map_or(ch, |&(_, c)| c),
        Err(_) => ch,
    }
}

pub(super) struct CaseTable {
    by_unit: &'static [(u16, u16)],
    by_canon: &'static [(u16, u16)],
}

static TABLE: CaseTable = CaseTable {
    by_unit: CANON_BY_UNIT,
    by_canon: CANON_BY_VALUE,
};

pub(super) fn case_table() -> &'static CaseTable {
    &TABLE
}

fn entries_in(table: &[(u16, u16)], lo: u16, hi: u16) -> &[(u16, u16)] {
    let from = table.partition_point(|&(k, _)| k < lo);
    let to = table.partition_point(|&(k, _)| k <= hi);
    table.get(from..to).unwrap_or_default()
}

impl CaseTable {
    pub(super) fn equivalents(&self, ch: u16) -> Vec<u16> {
        let canon = canonicalize(ch);
        let mut out = vec![canon];
        out.extend(
            entries_in(self.by_canon, canon, canon)
                .iter()
                .map(|&(_, u)| u),
        );
        out.sort_unstable();
        out.dedup();
        out
    }

    pub(super) fn close_over(&self, ranges: &[(u16, u16)]) -> Vec<(u16, u16)> {
        let mut images: Vec<u16> = Vec::new();
        for &(lo, hi) in ranges {
            images.extend(entries_in(self.by_unit, lo, hi).iter().map(|&(_, c)| c));
        }
        images.sort_unstable();
        images.dedup();
        let mut extra: Vec<u16> = images.clone();
        for &(lo, hi) in ranges {
            extra.extend(entries_in(self.by_canon, lo, hi).iter().map(|&(_, u)| u));
        }
        for &c in &images {
            extra.extend(entries_in(self.by_canon, c, c).iter().map(|&(_, u)| u));
        }
        let mut all: Vec<(u16, u16)> = ranges.to_vec();
        all.extend(extra.into_iter().map(|x| (x, x)));
        normalize_ranges(&mut all);
        all
    }
}

pub(super) fn normalize_ranges(ranges: &mut Vec<(u16, u16)>) {
    ranges.sort_unstable();
    let mut out: Vec<(u16, u16)> = Vec::with_capacity(ranges.len());
    for &(lo, hi) in ranges.iter() {
        if let Some(last) = out.last_mut()
            && u32::from(lo) <= u32::from(last.1) + 1
        {
            if hi > last.1 {
                last.1 = hi;
            }
            continue;
        }
        out.push((lo, hi));
    }
    *ranges = out;
}

pub(super) fn negate_ranges(ranges: &[(u16, u16)]) -> Vec<(u16, u16)> {
    let mut out = Vec::with_capacity(ranges.len() + 1);
    let mut next: u32 = 0;
    for &(lo, hi) in ranges {
        if u32::from(lo) > next {
            out.push((next as u16, lo - 1));
        }
        next = u32::from(hi) + 1;
    }
    if next <= 0xFFFF {
        out.push((next as u16, 0xFFFF));
    }
    out
}

pub(super) const SPACE_RANGES: &[(u16, u16)] = &[
    (0x0009, 0x000D),
    (0x0020, 0x0020),
    (0x00A0, 0x00A0),
    (0x1680, 0x1680),
    (0x2000, 0x200A),
    (0x2028, 0x2029),
    (0x202F, 0x202F),
    (0x205F, 0x205F),
    (0x3000, 0x3000),
    (0xFEFF, 0xFEFF),
];

pub(super) const WORD_RANGES: &[(u16, u16)] =
    &[(0x30, 0x39), (0x41, 0x5A), (0x5F, 0x5F), (0x61, 0x7A)];

pub(super) const DIGIT_RANGES: &[(u16, u16)] = &[(0x30, 0x39)];

pub(super) const LINE_TERMINATOR_RANGES: &[(u16, u16)] =
    &[(0x0A, 0x0A), (0x0D, 0x0D), (0x2028, 0x2029)];

#[inline]
pub(super) fn is_line_terminator(c: u16) -> bool {
    c == 0x0A || c == 0x0D || c == 0x2028 || c == 0x2029
}

#[inline]
pub(super) fn is_word_char(c: u16) -> bool {
    c < 0x80 && (c as u8 == b'_' || (c as u8).is_ascii_alphanumeric())
}

fn in_table(table: &[(u32, u32)], c: u32) -> bool {
    let i = table.partition_point(|&(_, hi)| hi < c);
    i < table.len() && table[i].0 <= c
}

pub(super) fn is_identifier_start(c: u32) -> bool {
    in_table(ID_START, c)
}

pub(super) fn is_identifier_part(c: u32) -> bool {
    in_table(ID_CONTINUE, c)
}

pub(super) const MAX_CP: u32 = 0x10FFFF;

pub(super) fn normalize_cps(ranges: &mut Vec<(u32, u32)>) {
    ranges.sort_unstable();
    let mut out: Vec<(u32, u32)> = Vec::with_capacity(ranges.len());
    for &(lo, hi) in ranges.iter() {
        if let Some(last) = out.last_mut()
            && lo <= last.1.saturating_add(1)
        {
            last.1 = last.1.max(hi);
            continue;
        }
        out.push((lo, hi));
    }
    *ranges = out;
}

pub(super) fn negate_cps(ranges: &[(u32, u32)]) -> Vec<(u32, u32)> {
    let mut out = Vec::with_capacity(ranges.len() + 1);
    let mut next: u32 = 0;
    for &(lo, hi) in ranges {
        if lo > next {
            out.push((next, lo - 1));
        }
        next = hi.saturating_add(1);
    }
    if next <= MAX_CP {
        out.push((next, MAX_CP));
    }
    out
}

pub(super) fn widen(ranges: &[(u16, u16)]) -> Vec<(u32, u32)> {
    ranges
        .iter()
        .map(|&(lo, hi)| (u32::from(lo), u32::from(hi)))
        .collect()
}

fn cp_entries_in(table: &[(u32, u32)], lo: u32, hi: u32) -> &[(u32, u32)] {
    let from = table.partition_point(|&(k, _)| k < lo);
    let to = table.partition_point(|&(k, _)| k <= hi);
    table.get(from..to).unwrap_or_default()
}

#[inline]
pub(super) fn fold(c: u32) -> u32 {
    if c < 0x80 {
        return if (0x61..=0x7A).contains(&c) {
            c - 0x20
        } else {
            c
        };
    }
    match FOLD.binary_search_by_key(&c, |&(u, _)| u) {
        Ok(i) => FOLD.get(i).map_or(c, |&(_, r)| r),
        Err(_) => c,
    }
}

pub(super) fn close_over_cps(ranges: &[(u32, u32)]) -> Vec<(u32, u32)> {
    let mut reps: Vec<u32> = Vec::new();
    for &(lo, hi) in ranges {
        reps.extend(cp_entries_in(FOLD, lo, hi).iter().map(|&(_, r)| r));
        reps.extend(cp_entries_in(FOLD_BY_REP, lo, hi).iter().map(|&(r, _)| r));
    }
    reps.sort_unstable();
    reps.dedup();
    let mut all: Vec<(u32, u32)> = ranges.to_vec();
    for &r in &reps {
        all.push((r, r));
        all.extend(
            cp_entries_in(FOLD_BY_REP, r, r)
                .iter()
                .map(|&(_, c)| (c, c)),
        );
    }
    normalize_cps(&mut all);
    all
}

#[inline]
pub(super) fn is_word_char_unicode_icase(c: u16) -> bool {
    is_word_char(c) || c == 0x017F || c == 0x212A
}

fn find_name(
    table: &'static [(&str, &'static [(u32, u32)])],
    name: &str,
) -> Option<&'static [(u32, u32)]> {
    let i = table.binary_search_by(|&(n, _)| n.cmp(name)).ok()?;
    table.get(i).map(|&(_, set)| set)
}

pub(super) fn property(name: &str, value: Option<&str>) -> Option<&'static [(u32, u32)]> {
    match value {
        None => find_name(GENERAL_CATEGORY, name).or_else(|| find_name(BINARY, name)),
        Some(value) => match name {
            "General_Category" | "gc" => find_name(GENERAL_CATEGORY, value),
            "Script" | "sc" => find_name(SCRIPT, value),
            "Script_Extensions" | "scx" => find_name(SCRIPT_EXTENSIONS, value),
            _ => None,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonicalize_is_idempotent() {
        for ch in 0..=0xFFFFu16 {
            let c = canonicalize(ch);
            assert_eq!(canonicalize(c), c, "{ch:#x}");
        }
    }

    #[test]
    fn canonicalize_rules() {
        assert_eq!(canonicalize(u16::from(b'a')), u16::from(b'A'));
        assert_eq!(canonicalize(0x017F), 0x017F);
        assert_eq!(canonicalize(0x00DF), 0x00DF);
        assert_eq!(canonicalize(0x212A), 0x212A);
        assert_eq!(canonicalize(0x00B5), 0x039C);
    }

    #[test]
    fn case_tables_agree() {
        assert!(CANON_BY_UNIT.windows(2).all(|w| w[0].0 < w[1].0));
        for &(u, c) in CANON_BY_UNIT {
            assert_ne!(u, c);
            assert_eq!(canonicalize(c), c, "{u:#x}");
            assert!(u < 0x80 || c >= 0x80, "{u:#x}");
        }
        let mut flipped: Vec<(u16, u16)> = CANON_BY_UNIT.iter().map(|&(u, c)| (c, u)).collect();
        flipped.sort_unstable();
        assert_eq!(flipped, CANON_BY_VALUE);
    }

    #[test]
    fn unicode_mode_folding() {
        for t in [FOLD, FOLD_BY_REP] {
            assert!(t.windows(2).all(|w| w[0] < w[1]));
        }
        for &(c, r) in FOLD {
            assert!(r < c, "{c:#x}");
            assert_eq!(fold(r), r, "{c:#x}");
            assert_eq!(fold(c), r, "{c:#x}");
        }
        assert_eq!(fold(0x017F), fold(u32::from(b's')));
        assert_eq!(fold(0x212A), fold(u32::from(b'K')));
        assert_eq!(fold(0x1E9E), fold(0xDF));
        assert_ne!(fold(0x0130), fold(u32::from(b'i')));
        assert_eq!(fold(0x10428), fold(0x10400));
        assert_eq!(
            close_over_cps(&[(0x73, 0x73)]),
            vec![(0x53, 0x53), (0x73, 0x73), (0x17F, 0x17F)]
        );
        assert_eq!(
            negate_cps(&[(0, 0x40), (0x10FFFF, 0x10FFFF)]),
            vec![(0x41, 0x10FFFE)]
        );
    }

    #[test]
    fn property_names() {
        assert!(property("L", None).is_some());
        assert!(property("Letter", None).is_some());
        assert!(property("Extended_Pictographic", None).is_some());
        assert!(property("Emoji_Modifier", None).is_some());
        assert_eq!(
            property("gc", Some("Lu")),
            property("Uppercase_Letter", None)
        );
        assert!(property("sc", Some("Latn")).is_some());
        assert!(property("Script_Extensions", Some("Latin")).is_some());
        assert!(property("l", None).is_none());
        assert!(property("Latin", None).is_none());
        assert!(property("Lowercase", Some("Yes")).is_none());
        assert!(property("Script", None).is_none());
    }

    #[test]
    fn close_over_basics() {
        let t = case_table();
        assert_eq!(
            t.close_over(&[(0x61, 0x61)]),
            vec![(0x41, 0x41), (0x61, 0x61)]
        );
        assert_eq!(t.equivalents(0x00B5), vec![0x00B5, 0x039C, 0x03BC]);
        assert_eq!(t.equivalents(0x212A), vec![0x212A]);
    }
}
