//! Common Rust, one function per idiom, for `scripts/rattle.sh check tests/fixtures/rattle-idioms.rs`.
//! What Rattle's reference refuses here is in docs/rattle-compiler.md. rustc takes it all.

fn add_all(items: impl IntoIterator<Item = i64>) -> i64 {
    items.into_iter().sum()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub enum Kind {
    #[default]
    One,
    Two(u8),
    Three { a: i64 },
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Rec<'a> {
    name: &'a str,
    kinds: Vec<Kind>,
    pos: usize,
}

impl<'a> Rec<'a> {
    const LIMIT: usize = 3;
    pub fn new(name: &'a str) -> Self {
        Self { name, ..Default::default() }
    }
    pub fn peek(&self) -> Option<u8> {
        self.name.as_bytes().get(self.pos).copied()
    }
    pub fn eat(&mut self, b: u8) -> bool {
        let hit = self.peek() == Some(b);
        self.pos += usize::from(hit);
        hit && self.pos < Self::LIMIT
    }
    pub fn rest(&self) -> &'a str {
        &self.name[self.pos..]
    }
}

impl<'a> Iterator for Rec<'a> {
    type Item = u8;
    fn next(&mut self) -> Option<u8> {
        let b = self.peek()?;
        self.pos += 1;
        Some(b)
    }
}

impl std::fmt::Display for Rec<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{:?}", self.name, self.kinds)?;
        f.write_str(";")
    }
}

#[derive(Debug)]
pub enum Problem {
    Number(std::num::ParseIntError),
    Text(String),
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Number(e) => write!(f, "number: {e}"),
            Self::Text(t) => f.write_str(t),
        }
    }
}

impl std::error::Error for Problem {}

impl From<std::num::ParseIntError> for Problem {
    fn from(e: std::num::ParseIntError) -> Self {
        Self::Number(e)
    }
}

pub trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String {
        "shape".into()
    }
}

pub struct Square(pub f64);

impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

pub fn areas(all: &[Box<dyn Shape>]) -> f64 {
    all.iter().map(|x| x.area() + x.name().len() as f64).sum()
}

pub fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    let (first, rest) = items.split_first()?;
    Some(rest.iter().fold(*first, |a, &b| if b > a { b } else { a }))
}

pub fn returns_iter(s: &str) -> impl Iterator<Item = char> + '_ {
    s.chars().filter(|c| c.is_ascii())
}

macro_rules! square {
    ($x:expr) => {
        $x * $x
    };
}

pub fn uses_macro(x: i64) -> i64 {
    square!(x + 1)
}

mod inner {
    pub(crate) fn twice(x: i64) -> i64 {
        super::uses_macro(x) * 2
    }
}

pub fn uses_inner(x: i64) -> i64 {
    inner::twice(x)
}

pub fn text_rev(s: &str) -> String { s.chars().rev().collect() }
pub fn text_split_char(s: &str) -> Vec<String> { s.split(',').map(|x| x.trim().to_string()).collect() }
pub fn text_split_fn(s: &str) -> Vec<&str> { s.split(char::is_whitespace).collect() }
pub fn text_split_closure(s: &str) -> usize { s.split(|c: char| c == ',' || c == ';').count() }
pub fn text_split_array(s: &str) -> usize { s.split([',', ';']).count() }
pub fn text_split_slice(s: &str) -> usize { s.split(&[',', ';'][..]).count() }
pub fn text_split_str(s: &str) -> usize { s.split("ab").count() }
pub fn text_splitn(s: &str) -> Vec<&str> { s.splitn(2, ':').collect() }
pub fn text_rsplitn(s: &str) -> Vec<&str> { s.rsplitn(2, ':').collect() }
pub fn text_rsplit(s: &str) -> Option<&str> { s.rsplit('/').next() }
pub fn text_split_once(s: &str) -> Option<(&str, &str)> { s.split_once('=') }
pub fn text_rsplit_once(s: &str) -> Option<(&str, &str)> { s.rsplit_once('.') }
pub fn text_split_terminator(s: &str) -> usize { s.split_terminator('\n').count() }
pub fn text_split_inclusive(s: &str) -> usize { s.split_inclusive('\n').count() }
pub fn text_split_at(s: &str) -> (&str, &str) { s.split_at(0) }
pub fn text_lines(s: &str) -> usize { s.lines().count() }
pub fn text_find_char(s: &str) -> Option<usize> { s.find('a') }
pub fn text_find_closure(s: &str) -> Option<usize> { s.find(|c: char| c.is_ascii_digit()) }
pub fn text_rfind(s: &str) -> Option<usize> { s.rfind("ab") }
pub fn text_match_indices(s: &str) -> usize { s.match_indices("a").map(|(at, _)| at).sum() }
pub fn text_matches(s: &str) -> usize { s.matches('a').count() }
pub fn text_replace(s: &str) -> String { s.replace("a", "b") }
pub fn text_replace_char(s: &str) -> String { s.replace('a', "") }
pub fn text_replacen(s: &str) -> String { s.replacen("a", "b", 1) }
pub fn text_strip(s: &str) -> &str { s.strip_prefix("a").and_then(|x| x.strip_suffix("b")).unwrap_or(s) }
pub fn text_trim_matches(s: &str) -> &str { s.trim_matches('"') }
pub fn text_trim_start_matches(s: &str) -> &str { s.trim_start_matches('0') }
pub fn text_trim_end_closure(s: &str) -> &str { s.trim_end_matches(|c: char| c.is_whitespace()) }
pub fn text_slice_to_string(s: &str) -> String { s[1..].to_string() }
pub fn text_slice_to_owned(s: &str) -> String { s[..1].to_owned() }
pub fn text_slice_len(s: &str) -> usize { s[1..].len() }
pub fn text_slice_chars(s: &str) -> Option<char> { s[1..].chars().next() }
pub fn text_slice_starts(s: &str) -> bool { s[1..].starts_with("a") }
pub fn text_slice_ref_to_string(s: &str) -> String { (&s[1..]).to_string() }
pub fn text_slice_eq(s: &str) -> bool { &s[..1] == "a" }
pub fn text_slice_find(s: &str) -> Option<usize> { s[1..].find('a') }
pub fn text_slice_parse(s: &str) -> Option<i64> { s[1..].parse().ok() }
pub fn text_get_range(s: &str) -> Option<&str> { s.get(0..1) }
pub fn text_nth(s: &str) -> Option<char> { s.chars().nth(1) }
pub fn text_last(s: &str) -> Option<char> { s.chars().last() }
pub fn text_next_back(s: &str) -> Option<char> { s.chars().next_back() }
pub fn text_char_indices(s: &str) -> usize { s.char_indices().filter(|(_, c)| c.is_uppercase()).map(|(at, _)| at).sum() }
pub fn text_char_indices_rev(s: &str) -> Option<usize> { s.char_indices().rev().map(|(at, _)| at).next() }
pub fn text_peekable(s: &str) -> usize { let mut it = s.chars().peekable(); let mut n = 0; while let Some(c) = it.next() { if c == 'a' && it.peek() == Some(&'b') { n += 1; } } n }
pub fn text_next_if(s: &str) -> usize { let mut it = s.chars().peekable(); let mut n = 0; while it.next_if(|c| c.is_ascii_digit()).is_some() { n += 1; } n }
pub fn text_bytes(s: &str) -> u32 { s.bytes().map(u32::from).sum() }
pub fn text_bytes_position(s: &str) -> Option<usize> { s.bytes().position(|b| b == b'a') }
pub fn text_bytes_cmp(s: &str) -> std::cmp::Ordering { s.as_bytes().cmp(b"ab") }
pub fn text_str_cmp(s: &str) -> std::cmp::Ordering { s.cmp("ab") }
pub fn text_str_lt(s: &str) -> bool { s < "ab" }
pub fn text_ignore_case(s: &str) -> bool { s.eq_ignore_ascii_case("ab") }
pub fn text_lower(s: &str) -> String { s.to_lowercase() }
pub fn text_ascii_upper(s: &str) -> String { s.to_ascii_uppercase() }
pub fn text_flat_lower(s: &str) -> String { s.chars().flat_map(char::to_lowercase).collect() }
pub fn text_flat_closure(s: &str) -> String { s.chars().flat_map(|c| c.to_uppercase()).collect() }
pub fn text_parse_i(s: &str) -> Option<i64> { s.parse::<i64>().ok() }
pub fn text_parse_f(s: &str) -> f64 { s.parse().unwrap_or(f64::NAN) }
pub fn text_parse_err(s: &str) -> Result<i64, String> { s.trim().parse::<i64>().map_err(|e| e.to_string()) }
pub fn text_radix(s: &str) -> Option<i64> { i64::from_str_radix(s, 16).ok() }
pub fn text_repeat(s: &str) -> String { s.repeat(3) }
pub fn text_concat(s: &str) -> String { [s, "b"].concat() }
pub fn text_join(s: &str) -> String { [s, "b"].join("-") }
pub fn text_plus(s: &str) -> String { s.to_string() + "b" }
pub fn text_plus_eq(s: &str) -> String { let mut o = String::new(); o += s; o }
pub fn text_plus_slice(s: &str) -> String { let mut o = String::new(); o += &s[1..]; o }
pub fn text_format_pad(s: &str) -> String { format!("{s:>8}|{s:<8}|{s:^8}|{s:*^9}") }
pub fn text_format_width(s: &str) -> String { format!("{:1$}", s, 7) }
pub fn text_format_width_name(s: &str) -> String { let w = 5; format!("{s:w$}") }
pub fn text_format_prec(s: &str) -> String { format!("{s:.3}") }
pub fn text_format_debug(s: &str) -> String { format!("{s:?}") }
pub fn text_write_string(s: &str) -> String { use std::fmt::Write; let mut o = String::new(); let _ = write!(o, "{s}"); o }
pub fn text_is_boundary(s: &str) -> bool { s.is_char_boundary(1) }
pub fn text_chars_eq(s: &str) -> bool { s.chars().eq("ab".chars()) }
pub fn text_chars_all(s: &str) -> bool { !s.is_empty() && s.chars().all(|c| c.is_ascii_hexdigit()) }
pub fn text_any_contains(s: &str) -> bool { ["a", "b"].iter().any(|x| s.contains(x)) }
pub fn text_contains_array(s: &str) -> bool { s.contains(['a', 'b']) }
pub fn text_contains_fn(s: &str) -> bool { s.contains(char::is_numeric) }
pub fn text_starts_char(s: &str) -> bool { s.starts_with('a') || s.starts_with(char::is_alphabetic) }
pub fn text_utf16(s: &str) -> usize { s.encode_utf16().count() }
pub fn text_utf16_vec(s: &str) -> Vec<u16> { s.encode_utf16().collect() }
pub fn text_into_bytes(s: &str) -> Vec<u8> { s.to_string().into_bytes() }
pub fn text_escape(s: &str) -> String { s.escape_debug().to_string() }
pub fn text_windows(s: &str) -> usize { s.as_bytes().windows(2).filter(|w| w[0] == w[1]).count() }
pub fn text_fold(s: &str) -> u64 { s.bytes().fold(5381u64, |h, b| h.wrapping_mul(33) ^ u64::from(b)) }
pub fn text_match_str(s: &str) -> i32 { match s { "a" | "b" => 1, x if x.len() > 3 => 2, _ => 3 } }
pub fn text_cow(s: &str) -> std::borrow::Cow<'_, str> { if s.contains('a') { std::borrow::Cow::Owned(s.replace('a', "b")) } else { std::borrow::Cow::Borrowed(s) } }
pub fn text_box_str(s: &str) -> Box<str> { s.into() }
pub fn text_rc_str(s: &str) -> std::rc::Rc<str> { std::rc::Rc::from(s) }
pub fn text_chars_vec(s: &str) -> Vec<char> { s.chars().collect() }
pub fn text_sort_chars(s: &str) -> String { let mut c: Vec<char> = s.chars().collect(); c.sort_unstable(); c.into_iter().collect() }
pub fn text_from_iter(s: &str) -> String { String::from_iter(s.chars().skip(1)) }
pub fn text_lossy(s: &str) -> String { String::from_utf8_lossy(s.as_bytes()).into_owned() }
pub fn text_from_utf8(s: &str) -> Result<String, String> { String::from_utf8(s.as_bytes().to_vec()).map_err(|e| e.to_string()) }
pub fn text_insert(s: &str) -> String { let mut o = s.to_string(); o.insert(0, 'x'); o.insert_str(0, "y"); o }
pub fn text_truncate(s: &str) -> String { let mut o = s.to_string(); o.truncate(1); o.pop(); o }
pub fn text_drain(s: &str) -> String { let mut o = s.to_string(); o.drain(..1).collect() }
pub fn text_retain(s: &str) -> String { let mut o = s.to_string(); o.retain(|c| c != 'a'); o }
pub fn text_extend(s: &str) -> String { let mut o = String::new(); o.extend(s.chars().take(2)); o.extend(["a", "b"]); o }
pub fn char_digit(c: char) -> Option<u32> { c.to_digit(16) }
pub fn char_from_digit(n: u32) -> Option<char> { char::from_digit(n, 10) }
pub fn char_from_u32(n: u32) -> Option<char> { char::from_u32(n) }
pub fn char_byte_char(b: u8) -> char { (b'a' + b % 26) as char }
pub fn char_range_contains(c: char) -> bool { ('a'..='z').contains(&c) }
pub fn char_matches(c: char) -> bool { matches!(c, 'a'..='z' | 'A'..='Z' | '_') }
pub fn char_len_utf8(c: char) -> usize { c.len_utf8() + c.len_utf16() }
pub fn char_encode(c: char) -> usize { let mut b = [0; 4]; c.encode_utf8(&mut b).len() }
pub fn char_alnum(c: char) -> bool { c.is_alphanumeric() && !c.is_control() }
pub fn char_char_sub(c: char) -> u32 { c as u32 - '0' as u32 }
pub fn float_floor(x: f64) -> f64 { x.floor() + x.ceil() + x.round() + x.trunc() }
pub fn float_fract(x: f64) -> f64 { x.fract() }
pub fn float_sqrt(x: f64) -> f64 { x.sqrt() }
pub fn float_powf(x: f64) -> f64 { x.powf(1.5) }
pub fn float_powi(x: f64) -> f64 { x.powi(3) }
pub fn float_sin(x: f64) -> f64 { x.sin() + x.cos() + x.tan() }
pub fn float_asin(x: f64) -> f64 { x.asin() + x.acos() + x.atan() }
pub fn float_atan2(x: f64) -> f64 { x.atan2(2.0) }
pub fn float_sinh(x: f64) -> f64 { x.sinh() + x.cosh() + x.tanh() }
pub fn float_ln(x: f64) -> f64 { x.ln() + x.log10() + x.log2() + x.log(3.0) }
pub fn float_ln_1p(x: f64) -> f64 { x.ln_1p() + x.exp_m1() }
pub fn float_exp(x: f64) -> f64 { x.exp() + x.exp2() }
pub fn float_hypot(x: f64) -> f64 { x.hypot(2.0) }
pub fn float_cbrt(x: f64) -> f64 { x.cbrt() }
pub fn float_rem(x: f64) -> f64 { x % 3.0 }
pub fn float_rem_euclid(x: f64) -> f64 { x.rem_euclid(3.0) }
pub fn float_abs(x: f64) -> f64 { x.abs() * x.signum() }
pub fn float_minmax(x: f64) -> f64 { x.min(1.0).max(0.0).clamp(0.0, 1.0) }
pub fn float_mul_add(x: f64) -> f64 { x.mul_add(2.0, 1.0) }
pub fn float_even(x: f64) -> f64 { x.round_ties_even() }
pub fn float_consts(x: f64) -> f64 { x * std::f64::consts::PI / 180.0 }
pub fn float_bits(x: f64) -> f64 { f64::from_bits(x.to_bits() ^ 1) }
pub fn float_copysign(x: f64) -> f64 { x.copysign(-0.0) }
pub fn float_cast(x: f64) -> f64 { x as i64 as f64 + x as u8 as f64 + (x as f32) as f64 }
pub fn float_nan(x: f64) -> f64 { if x.is_nan() || x.is_infinite() || !x.is_finite() { f64::NAN } else { f64::INFINITY } }
pub fn float_radians(x: f64) -> f64 { x.to_radians() + x.to_degrees() }
pub fn float_max_const(x: f64) -> f64 { x + f64::MAX + f64::EPSILON + f64::MIN_POSITIVE }
pub fn float_recip(x: f64) -> f64 { x.recip() }
pub fn num_fmt_e(x: f64) -> String { format!("{x:e} {x:.3e}") }
pub fn num_fmt_fixed(x: f64) -> String { format!("{x:.2} {:8.3} {:+}", x, x) }
pub fn num_fmt_debug(x: f64) -> String { format!("{x:?}") }
pub fn num_fmt_prec_arg(x: f64, n: usize) -> String { format!("{:.*}", n, x) }
pub fn num_fmt_prec_name(x: f64, n: usize) -> String { format!("{x:.n$}") }
pub fn num_total_cmp(a: f64, b: f64) -> std::cmp::Ordering { a.total_cmp(&b) }
pub fn num_partial_cmp(a: f64, b: f64) -> std::cmp::Ordering { a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal) }
pub fn num_partial_cast(a: i64, b: f64) -> Option<std::cmp::Ordering> { (a as f64).partial_cmp(&b) }
pub fn num_to_string(x: f64) -> String { x.to_string() }
pub fn int_hex(n: u32) -> String { format!("{n:x} {n:08X} {n:#x} {n:b} {n:o} {n:03}") }
pub fn int_checked(a: i64, b: i64) -> Option<i64> { a.checked_add(b)?.checked_mul(2)?.checked_div(b) }
pub fn int_wrapping(a: u32, b: u32) -> u32 { a.wrapping_mul(b).rotate_left(5) ^ (a >> 3) & !b }
pub fn int_saturating(a: i64, b: i64) -> i64 { a.saturating_sub(b).saturating_mul(2) }
pub fn int_overflowing(a: i32, b: i32) -> (i32, bool) { a.overflowing_add(b) }
pub fn int_euclid(a: i64, b: i64) -> i64 { a.rem_euclid(b) + a.div_euclid(b) }
pub fn int_pow(a: i64) -> i64 { a.pow(2) + 2i64.pow(10) }
pub fn int_try_from(a: i64) -> Result<u8, String> { u8::try_from(a).map_err(|e| e.to_string()) }
pub fn int_try_into(a: i64) -> usize { a.try_into().unwrap_or(0) }
pub fn int_leading(a: u64) -> u32 { a.leading_zeros() + a.trailing_zeros() + a.count_ones() }
pub fn int_abs_diff(a: i64, b: i64) -> u64 { a.abs_diff(b) + a.unsigned_abs() }
pub fn int_isqrt(a: u64) -> u64 { a.isqrt() }
pub fn int_ilog(a: u64) -> u32 { a.ilog10() + a.ilog2() }
pub fn int_le_bytes(a: u32) -> u32 { u32::from_be_bytes(a.to_le_bytes()) }
pub fn int_u128(a: u64, b: u64) -> u64 { ((a as u128 * b as u128) >> 64) as u64 }
pub fn int_from_bool(a: bool) -> i64 { i64::from(a) + a as i64 }
pub fn int_then(a: bool) -> Option<i32> { a.then(|| 1).or(a.then_some(2)) }
pub fn int_div_ceil(a: u32) -> u32 { a.div_ceil(3).next_multiple_of(4) }
pub fn int_sum_range(n: u32) -> u32 { (1..=n).sum::<u32>() + (0..n).step_by(2).product::<u32>() }
pub fn int_nonzero(n: u32) -> Option<std::num::NonZeroU32> { std::num::NonZeroU32::new(n) }
pub fn list_map(v: Vec<i64>) -> Vec<i64> { v.iter().map(|x| x * 2).collect() }
pub fn list_filter_map(v: Vec<i64>) -> Vec<u8> { v.iter().filter_map(|x| u8::try_from(*x).ok()).collect() }
pub fn list_rev_enum(v: Vec<i64>) -> Vec<(usize, i64)> { v.iter().copied().enumerate().rev().collect() }
pub fn list_zip(v: Vec<i64>) -> i64 { v.iter().zip(v.iter().skip(1)).map(|(a, b)| a * b).sum() }
pub fn list_sort(v: Vec<i64>) -> Vec<i64> { let mut v = v; v.sort(); v.dedup(); v.reverse(); v }
pub fn list_sort_by(v: Vec<i64>) -> Vec<i64> { let mut v = v; v.sort_by(|a, b| b.cmp(a)); v }
pub fn list_sort_key(v: Vec<i64>) -> Vec<i64> { let mut v = v; v.sort_by_key(|x| std::cmp::Reverse(*x)); v }
pub fn list_sort_unstable(v: Vec<i64>) -> Vec<i64> { let mut v = v; v.sort_unstable_by_key(|x| x.abs()); v }
pub fn list_sort_cached(v: Vec<i64>) -> Vec<i64> { let mut v = v; v.sort_by_cached_key(|x| x.to_string()); v }
pub fn list_then_with(v: Vec<i64>) -> Vec<i64> { let mut v = v; v.sort_by(|a, b| a.abs().cmp(&b.abs()).then_with(|| a.cmp(b))); v }
pub fn list_max(v: Vec<i64>) -> Option<i64> { v.iter().max().copied().max(v.iter().copied().min()) }
pub fn list_max_by(v: Vec<i64>) -> Option<&'static str> { ["a", "bb"].into_iter().max_by_key(|x| x.len() + v.len()) }
pub fn list_min_by(v: Vec<i64>) -> Option<i64> { v.into_iter().min_by(|a, b| a.cmp(b)) }
pub fn list_windows(v: Vec<i64>) -> usize { v.windows(2).filter(|w| w[0] < w[1]).count() }
pub fn list_windows_pattern(v: Vec<i64>) -> bool { v.windows(2).all(|w| matches!(w, [a, b] if a <= b)) }
pub fn list_chunks(v: Vec<i64>) -> Vec<i64> { v.chunks(3).map(|c| c.iter().sum()).collect() }
pub fn list_chunks_exact(v: Vec<i64>) -> usize { v.chunks_exact(2).len() }
pub fn list_concat(v: Vec<i64>) -> Vec<i64> { [v.clone(), v].concat() }
pub fn list_extend(v: Vec<i64>) -> Vec<i64> { let mut o = vec![0; 3]; o.extend(&v); o.extend_from_slice(&v[..]); o.extend(v.iter().copied()); o }
pub fn list_drain(v: Vec<i64>) -> Vec<i64> { let mut v = v; v.drain(..1).collect() }
pub fn list_retain(v: Vec<i64>) -> Vec<i64> { let mut v = v; v.retain(|x| *x > 0); v }
pub fn list_split_off(v: Vec<i64>) -> Vec<i64> { let mut v = v; v.split_off(1) }
pub fn list_splice(v: Vec<i64>) -> Vec<i64> { let mut v = v; v.splice(0..1, [7, 8]); v }
pub fn list_truncate(v: Vec<i64>) -> Vec<i64> { let mut v = v; v.truncate(1); v.resize(4, 0); v.insert(0, 1); v.remove(0); v.swap_remove(0); v }
pub fn list_swap(v: Vec<i64>) -> Vec<i64> { let mut v = v; v.swap(0, 1); v.rotate_left(1); v.fill(0); v }
pub fn list_binary(v: Vec<i64>) -> usize { v.binary_search(&3).unwrap_or_else(|at| at) }
pub fn list_partition_point(v: Vec<i64>) -> usize { v.partition_point(|x| *x < 3) }
pub fn list_partition(v: Vec<i64>) -> (Vec<i64>, Vec<i64>) { v.into_iter().partition(|x| x % 2 == 0) }
pub fn list_unzip(v: Vec<i64>) -> (Vec<i64>, Vec<bool>) { v.into_iter().map(|x| (x, x > 0)).unzip() }
pub fn list_first_last(v: Vec<i64>) -> Option<i64> { Some(v.first()? + v.last()?) }
pub fn list_split_first(v: Vec<i64>) -> i64 { match v.split_first() { Some((a, rest)) => a + rest.len() as i64, None => 0 } }
pub fn list_pattern(v: Vec<i64>) -> i64 { match v.as_slice() { [] => 0, [a] => *a, [a, .., b] => a + b } }
pub fn list_pattern_rest(v: Vec<i64>) -> usize { if let [_, rest @ ..] = &v[..] { rest.len() } else { 0 } }
pub fn list_take_while(v: Vec<i64>) -> Vec<i64> { v.iter().take_while(|x| **x > 0).skip_while(|x| **x > 9).cloned().collect() }
pub fn list_scan(v: Vec<i64>) -> Vec<i64> { v.iter().scan(0, |a, x| { *a += x; Some(*a) }).collect() }
pub fn list_fold(v: Vec<i64>) -> i64 { v.iter().fold(0, |a, b| a + b) }
pub fn list_try_fold(v: Vec<i64>) -> Option<i64> { v.iter().try_fold(0i64, |a, b| a.checked_add(*b)) }
pub fn list_reduce(v: Vec<i64>) -> Option<i64> { v.into_iter().reduce(|a, b| a.max(b)) }
pub fn list_collect_result(v: Vec<i64>) -> Result<Vec<u8>, String> { v.iter().map(|x| u8::try_from(*x).map_err(|e| e.to_string())).collect() }
pub fn list_collect_option(v: Vec<i64>) -> Option<Vec<i64>> { v.iter().map(|x| x.checked_mul(2)).collect() }
pub fn list_sum_result(v: Vec<i64>) -> Option<i64> { v.iter().map(|x| x.checked_mul(2)).sum() }
pub fn list_chain(v: Vec<i64>) -> usize { v.iter().chain(std::iter::once(&1)).count() }
pub fn list_cycle(v: Vec<i64>) -> Vec<i64> { v.iter().cycle().take(5).copied().collect() }
pub fn list_flatten(v: Vec<i64>) -> Vec<i64> { vec![Some(1), None].into_iter().flatten().chain(v).collect() }
pub fn list_from_fn(v: Vec<i64>) -> Vec<i64> { let mut n = 0; std::iter::from_fn(|| { n += 1; (n < 4).then_some(n) }).collect() }
pub fn list_successors(v: Vec<i64>) -> Vec<i64> { std::iter::successors(Some(1i64), |x| (*x < 9).then(|| x * 2)).collect() }
pub fn list_repeat(v: Vec<i64>) -> Vec<i64> { std::iter::repeat(1).take(3).chain(std::iter::repeat_n(2, 2)).collect() }
pub fn list_array_from_fn(v: Vec<i64>) -> [usize; 4] { std::array::from_fn(|i| i * 2) }
pub fn list_try_array(v: Vec<i64>) -> Option<[i64; 2]> { v[..2].try_into().ok() }
pub fn list_split_at_mut(v: Vec<i64>) -> i64 { let mut v = v; let (a, b) = v.split_at_mut(1); std::mem::swap(&mut a[0], &mut b[0]); v[0] }
pub fn list_iter_mut(v: Vec<i64>) -> Vec<i64> { let mut v = v; for (at, x) in v.iter_mut().enumerate() { *x += at as i64; } v }
pub fn list_split(v: Vec<i64>) -> usize { v.split(|x| *x == 0).count() }
pub fn list_contains(v: Vec<i64>) -> bool { v.contains(&1) && v.starts_with(&[1]) && v.iter().any(|x| *x == 1) }
pub fn list_position(v: Vec<i64>) -> Option<usize> { v.iter().rposition(|x| *x == 1).or(v.iter().position(|x| *x == 2)) }
pub fn list_last_mut(v: Vec<i64>) -> Vec<i64> { let mut v = v; if let Some(x) = v.last_mut() { *x = 1; } v }
pub fn list_to_vec(v: Vec<i64>) -> Vec<i64> { v[1..].to_vec() }
pub fn list_join(v: Vec<i64>) -> String { v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",") }
pub fn list_map_to_string(v: Vec<i64>) -> String { v.iter().map(ToString::to_string).collect::<Vec<_>>().join(",") }
pub fn list_is_sorted(v: Vec<i64>) -> bool { v.is_sorted() }
pub fn list_labeled(v: Vec<i64>) -> i64 { let mut n = 0; 'a: for x in &v { for y in &v { if x + y == 3 { n = *x; break 'a; } } } n }
pub fn list_let_else(v: Vec<i64>) -> i64 { let Some(x) = v.first() else { return 0; }; *x }
pub fn list_let_chain(v: Vec<i64>) -> bool { if let Some(x) = v.first() && *x > 0 { true } else { false } }
pub fn more_entry(s: &str) -> usize { use std::collections::HashMap; let mut m: HashMap<char, usize> = HashMap::new(); for c in s.chars() { *m.entry(c).or_insert(0) += 1; } m.values().copied().max().unwrap_or(0) }
pub fn more_or_default(s: &str) -> usize { use std::collections::HashMap; let mut m: HashMap<&str, Vec<usize>> = HashMap::new(); m.entry(s).or_default().push(1); m.entry(s).or_insert_with(Vec::new).len() }
pub fn more_btree(s: &str) -> String { use std::collections::BTreeMap; let m: BTreeMap<char, usize> = s.chars().zip(0..).collect(); m.iter().map(|(k, v)| format!("{k}{v}")).collect() }
pub fn more_btree_range(s: &str) -> usize { use std::collections::BTreeMap; let m: BTreeMap<char, usize> = s.chars().zip(0..).collect(); m.range('a'..='c').count() }
pub fn more_set(s: &str) -> usize { use std::collections::HashSet; s.chars().collect::<HashSet<_>>().len() }
pub fn more_set_insert(s: &str) -> bool { use std::collections::BTreeSet; let mut x = BTreeSet::new(); s.chars().all(|c| x.insert(c)) }
pub fn more_from_array(s: &str) -> Option<i32> { use std::collections::HashMap; HashMap::from([("a", 1), ("b", 2)]).get(s).copied() }
pub fn more_string_key(s: &str) -> bool { use std::collections::HashMap; let mut m: HashMap<String, i32> = HashMap::new(); m.insert(s.to_string(), 1); m.contains_key(s) && m.remove(s) == Some(1) }
pub fn more_deque(n: i64) -> Option<i64> { use std::collections::VecDeque; let mut q = VecDeque::from(vec![1, 2]); q.push_back(n); q.push_front(n); q.pop_front() }
pub fn more_heap(n: i64) -> Option<i64> { use std::cmp::Reverse; use std::collections::BinaryHeap; let mut h = BinaryHeap::new(); h.push(Reverse(n)); h.push(Reverse(1)); h.pop().map(|Reverse(x)| x) }
pub fn more_refcell(n: i64) -> i64 { use std::{cell::RefCell, rc::Rc}; let a = Rc::new(RefCell::new(n)); let b = Rc::clone(&a); *b.borrow_mut() += 1; let x = *a.borrow(); x }
pub fn more_box_fn(n: i64) -> i64 { let g: Box<dyn Fn(i64) -> i64> = Box::new(move |x| x + n); g(1) }
pub fn more_fn_table(n: i64) -> i64 { let t: [(&str, fn(i64) -> i64); 2] = [("a", |x| x + 1), ("b", |x| x * 2)]; t.iter().map(|(_, g)| g(n)).sum() }
pub fn more_once_lock(n: usize) -> u32 { static T: std::sync::OnceLock<Vec<u32>> = std::sync::OnceLock::new(); T.get_or_init(|| (0..9).collect())[n] }
pub fn more_lazy_lock(n: usize) -> u32 { static T: std::sync::LazyLock<Vec<u32>> = std::sync::LazyLock::new(|| (0..9).collect()); T[n] }
pub fn more_thread_local(n: i64) -> i64 { thread_local! { static C: std::cell::Cell<i64> = const { std::cell::Cell::new(0) }; } C.with(|c| { c.set(c.get() + n); c.get() }) }
pub fn more_const_table(n: usize) -> Option<u8> { const T: [u8; 3] = [1, 2, 3]; T.get(n).copied() }
pub fn more_static_strs(n: usize) -> &'static str { static T: &[&str] = &["a", "b"]; T.get(n).copied().unwrap_or("") }
pub fn more_box_error(s: &str) -> Result<i64, Box<dyn std::error::Error>> { Ok(s.parse::<i64>()?) }
pub fn more_box_error_text(s: &str) -> Result<i64, Box<dyn std::error::Error>> { Err(s.into()) }
pub fn more_mutex(n: i64) -> i64 { let m = std::sync::Mutex::new(n); *m.lock().unwrap() += 1; let x = *m.lock().unwrap(); x }
pub fn more_duration(n: u64) -> f64 { std::time::Duration::from_millis(n).as_secs_f64() }
pub fn more_take_replace(n: i64) -> Vec<i64> { let mut v = vec![n]; let w = std::mem::take(&mut v); let _ = std::mem::replace(&mut v, w); v }
pub fn more_option_chain(n: Option<String>) -> Option<usize> { n.as_deref().map(str::trim).filter(|x| !x.is_empty()).map(str::len).or(Some(0)).xor(None) }
pub fn more_is_none_or(n: Option<i64>) -> bool { n.is_none_or(|x| x > 0) && n.is_some_and(|x| x < 9) }
pub fn more_ok_or(n: Option<i64>) -> Result<i64, String> { n.ok_or_else(|| "none".to_string()).and_then(|x| if x > 0 { Ok(x) } else { Err(format!("bad {x}")) }) }
pub fn more_get_or_insert(n: Option<i64>) -> i64 { let mut n = n; *n.get_or_insert_with(|| 3) + n.take().unwrap_or_default() }
pub fn more_zip_option(n: Option<i64>) -> Option<(i64, i64)> { n.zip(n) }
pub fn more_impl_iter_arg(n: i64) -> i64 { add_all(vec![n].into_iter()) + add_all([1, 2]) }
pub fn more_dyn_iter(n: i64) -> i64 { let it: Box<dyn Iterator<Item = i64>> = if n > 0 { Box::new(0..n) } else { Box::new(std::iter::empty()) }; it.sum() }
pub fn more_thread(n: i64) -> i64 { std::thread::scope(|s| s.spawn(|| n + 1).join().unwrap()) }
pub fn more_tuple_cmp(a: i64, b: i64) -> bool { (a, "x") < (b, "y") && [a, b] == [b, a] }
pub fn more_shadow_loop(n: i64) -> i64 { let r = loop { if n > 0 { break n; } else { break 0; } }; r }
pub fn more_question_from(s: &str) -> Result<i64, Problem> { Ok(s.parse::<i64>()?) }
pub fn more_any_type(n: i64) -> String { std::any::type_name::<i64>().to_string() + &n.to_string() }
