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
