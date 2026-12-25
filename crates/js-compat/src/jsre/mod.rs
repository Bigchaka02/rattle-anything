#![forbid(unsafe_code)]

mod compiler;
mod parser;
mod unicode;
mod unicode_props;
mod unicode_tables;
mod vm;

use std::fmt;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    SyntaxError,
    TypeError,
    RangeError,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JsError {
    pub kind: ErrorKind,
    pub message: String,
}

impl JsError {
    fn new(kind: ErrorKind, message: impl Into<String>) -> JsError {
        JsError {
            kind,
            message: message.into(),
        }
    }

    fn stack_overflow() -> JsError {
        JsError::new(ErrorKind::RangeError, "Maximum call stack size exceeded")
    }
}

impl fmt::Display for JsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.kind, self.message)
    }
}

impl std::error::Error for JsError {}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flags {
    pub has_indices: bool,
    pub global: bool,
    pub ignore_case: bool,
    pub multiline: bool,
    pub dot_all: bool,
    pub unicode: bool,
    pub unicode_sets: bool,
    pub sticky: bool,
}

impl Flags {
    pub fn parse(flags: &str) -> Option<Flags> {
        let mut f = Flags::default();
        for c in flags.chars() {
            let slot = match c {
                'd' => &mut f.has_indices,
                'g' => &mut f.global,
                'i' => &mut f.ignore_case,
                'm' => &mut f.multiline,
                's' => &mut f.dot_all,
                'u' => &mut f.unicode,
                'v' => &mut f.unicode_sets,
                'y' => &mut f.sticky,
                _ => return None,
            };
            if *slot {
                return None;
            }
            *slot = true;
        }
        if f.unicode && f.unicode_sets {
            return None;
        }
        Some(f)
    }
}

impl fmt::Display for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let all = [
            (self.has_indices, 'd'),
            (self.global, 'g'),
            (self.ignore_case, 'i'),
            (self.multiline, 'm'),
            (self.dot_all, 's'),
            (self.unicode, 'u'),
            (self.unicode_sets, 'v'),
            (self.sticky, 'y'),
        ];
        for (on, c) in all {
            if on {
                write!(f, "{c}")?;
            }
        }
        Ok(())
    }
}

pub type NamedGroup = (Vec<u16>, Option<(usize, usize)>);

type GroupNames = Arc<[(Vec<u16>, u32)]>;

pub type NamedCapture = (Vec<u16>, Option<Vec<u16>>);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Match {
    pub index: usize,
    pub end: usize,
    pub captures: Vec<Option<(usize, usize)>>,
    pub groups: Option<Vec<NamedGroup>>,
    names: Option<GroupNames>,
}

impl Match {
    pub fn get(&self, i: usize) -> Option<(usize, usize)> {
        self.captures.get(i).copied().flatten()
    }

    pub fn group<'a>(&self, input: &'a [u16], i: usize) -> Option<&'a [u16]> {
        let (s, e) = self.get(i)?;
        input.get(s..e)
    }

    pub fn named(&self, name: &[u16]) -> Option<(usize, usize)> {
        self.groups.as_ref()?.iter().find(|(n, _)| n == name)?.1
    }

    pub fn named_group<'a>(&self, input: &'a [u16], name: &[u16]) -> Option<&'a [u16]> {
        let (s, e) = self.named(name)?;
        input.get(s..e)
    }

    pub fn as_slice<'a>(&self, input: &'a [u16]) -> &'a [u16] {
        input.get(self.index..self.end).unwrap_or_default()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MatchResult {
    Single(Match),
    All(Vec<Vec<u16>>),
}

#[derive(Clone)]
pub struct RegExp {
    pub last_index: usize,
    pattern: Arc<[u16]>,
    flags: Flags,
    program: Arc<compiler::Program>,
    names: GroupNames,
}

impl fmt::Debug for RegExp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RegExp")
            .field("source", &String::from_utf16_lossy(&self.source()))
            .field("flags", &self.flags.to_string())
            .field("last_index", &self.last_index)
            .finish()
    }
}

impl fmt::Display for RegExp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "/{}/{}",
            String::from_utf16_lossy(&self.source()),
            self.flags
        )
    }
}

impl RegExp {
    pub fn new(source: &[u16], flags: &str) -> Result<RegExp, JsError> {
        let Some(parsed_flags) = Flags::parse(flags) else {
            return Err(JsError::new(
                ErrorKind::SyntaxError,
                format!("Invalid flags supplied to RegExp constructor '{flags}'"),
            ));
        };
        if parsed_flags.unicode_sets {
            return Err(JsError::new(
                ErrorKind::SyntaxError,
                "jsre: the v flag is not supported",
            ));
        }
        let mod_flags = parser::ModFlags {
            ignore_case: parsed_flags.ignore_case,
            multiline: parsed_flags.multiline,
            dot_all: parsed_flags.dot_all,
        };
        let invalid = |reason: &str| {
            JsError::new(
                ErrorKind::SyntaxError,
                format!(
                    "Invalid regular expression: /{}/{}: {}",
                    String::from_utf16_lossy(source),
                    parsed_flags,
                    reason
                ),
            )
        };
        let ast = parser::parse(source, mod_flags, parsed_flags.unicode)
            .map_err(|e| invalid(e.message()))?;
        let Some(program) = compiler::compile(&ast) else {
            return Err(invalid("Regular expression too large"));
        };
        let names: GroupNames = ast.named.into();
        Ok(RegExp {
            last_index: 0,
            pattern: source.into(),
            flags: parsed_flags,
            program: Arc::new(program),
            names,
        })
    }

    pub fn from_str(source: &str, flags: &str) -> Result<RegExp, JsError> {
        RegExp::new(&source.encode_utf16().collect::<Vec<u16>>(), flags)
    }

    pub fn pattern(&self) -> &[u16] {
        &self.pattern
    }

    pub fn source(&self) -> Vec<u16> {
        escape_source(&self.pattern)
    }

    pub fn flags(&self) -> String {
        self.flags.to_string()
    }

    pub fn flag_set(&self) -> Flags {
        self.flags
    }

    pub fn global(&self) -> bool {
        self.flags.global
    }

    pub fn ignore_case(&self) -> bool {
        self.flags.ignore_case
    }

    pub fn multiline(&self) -> bool {
        self.flags.multiline
    }

    pub fn dot_all(&self) -> bool {
        self.flags.dot_all
    }

    pub fn sticky(&self) -> bool {
        self.flags.sticky
    }

    pub fn has_indices(&self) -> bool {
        self.flags.has_indices
    }

    pub fn unicode(&self) -> bool {
        self.flags.unicode
    }

    pub fn unicode_sets(&self) -> bool {
        self.flags.unicode_sets
    }

    pub fn advance_index(&self, input: &[u16], index: usize) -> usize {
        vm::advance(&self.program, input, index)
    }

    pub fn capture_count(&self) -> usize {
        self.program.capture_count
    }

    pub fn group_names(&self) -> &[(Vec<u16>, u32)] {
        &self.names
    }

    #[inline]
    fn exec_from(&self, input: &[u16], last_index: usize) -> Result<Option<Match>, JsError> {
        let steps_back = self.flags.global || self.flags.sticky;
        match vm::exec(
            &self.program,
            input,
            last_index,
            self.flags.sticky,
            steps_back,
        ) {
            Ok(Some(captures)) => Ok(Some(self.make_match(captures))),
            Ok(None) => Ok(None),
            Err(vm::Overflow) => Err(JsError::stack_overflow()),
        }
    }

    #[inline]
    fn find_from(
        &self,
        input: &[u16],
        last_index: usize,
    ) -> Result<Option<(usize, usize)>, JsError> {
        let steps_back = self.flags.global || self.flags.sticky;
        vm::find(
            &self.program,
            input,
            last_index,
            self.flags.sticky,
            steps_back,
        )
        .map_err(|vm::Overflow| JsError::stack_overflow())
    }

    #[inline]
    fn try_find(&mut self, input: &[u16]) -> Result<Option<(usize, usize)>, JsError> {
        let uses_last_index = self.flags.global || self.flags.sticky;
        let from = if uses_last_index { self.last_index } else { 0 };
        if vm::cannot_start(&self.program, input, from) {
            if uses_last_index {
                self.last_index = 0;
            }
            return Ok(None);
        }
        match vm::find(
            &self.program,
            input,
            from,
            self.flags.sticky,
            uses_last_index,
        ) {
            Ok(found) => {
                if uses_last_index {
                    self.last_index = found.map_or(0, |(_, end)| end);
                }
                Ok(found)
            }
            Err(vm::Overflow) => Err(JsError::stack_overflow()),
        }
    }

    #[inline]
    fn make_match(&self, captures: Vec<Option<(usize, usize)>>) -> Match {
        let (index, end) = captures.first().copied().flatten().unwrap_or((0, 0));
        if self.names.is_empty() {
            return Match {
                index,
                end,
                captures,
                groups: None,
                names: None,
            };
        }
        let groups = {
            let mut groups: Vec<NamedGroup> = Vec::new();
            for (name, i) in self.names.iter() {
                let value = captures.get(*i as usize).copied().flatten();
                if let Some(entry) = groups.iter_mut().find(|(n, _)| n == name) {
                    if value.is_some() {
                        entry.1 = value;
                    }
                } else {
                    groups.push((name.clone(), value));
                }
            }
            Some(groups)
        };
        Match {
            index,
            end,
            captures,
            groups,
            names: Some(self.names.clone()),
        }
    }

    #[inline]
    pub fn try_exec(&mut self, input: &[u16]) -> Result<Option<Match>, JsError> {
        let uses_last_index = self.flags.global || self.flags.sticky;
        let from = if uses_last_index { self.last_index } else { 0 };
        if vm::cannot_start(&self.program, input, from) {
            if uses_last_index {
                self.last_index = 0;
            }
            return Ok(None);
        }
        self.exec_at(input, from, uses_last_index)
    }

    #[inline(never)]
    fn exec_at(
        &mut self,
        input: &[u16],
        from: usize,
        uses_last_index: bool,
    ) -> Result<Option<Match>, JsError> {
        match vm::exec(
            &self.program,
            input,
            from,
            self.flags.sticky,
            uses_last_index,
        ) {
            Ok(Some(captures)) => {
                let m = self.make_match(captures);
                if uses_last_index {
                    self.last_index = m.end;
                }
                Ok(Some(m))
            }
            Ok(None) => {
                if uses_last_index {
                    self.last_index = 0;
                }
                Ok(None)
            }
            Err(vm::Overflow) => Err(JsError::stack_overflow()),
        }
    }

    #[inline]
    pub fn exec(&mut self, input: &[u16]) -> Option<Match> {
        self.try_exec(input).ok().flatten()
    }

    #[inline]
    pub fn test(&mut self, input: &[u16]) -> bool {
        self.try_test(input).unwrap_or(false)
    }

    #[inline]
    pub fn try_test(&mut self, input: &[u16]) -> Result<bool, JsError> {
        Ok(self.try_find(input)?.is_some())
    }
}

fn escape_source(src: &[u16]) -> Vec<u16> {
    if src.is_empty() {
        return "(?:)".encode_utf16().collect();
    }
    let is_lt = |c: u16| c == 0x0A || c == 0x0D || c == 0x2028 || c == 0x2029;
    let mut out = Vec::with_capacity(src.len() + 4);
    let mut in_class = false;
    let mut s = 0;
    while let Some(&c) = src.get(s) {
        if c == u16::from(b'\\') {
            if src.get(s + 1).is_some_and(|&n| is_lt(n)) {
                s += 1;
                continue;
            }
            out.push(c);
            s += 1;
            let Some(&next) = src.get(s) else { break };
            out.push(next);
            s += 1;
            continue;
        } else if c == u16::from(b'/') && !in_class {
            out.push(u16::from(b'\\'));
        } else if c == u16::from(b'[') {
            in_class = true;
        } else if c == u16::from(b']') {
            in_class = false;
        } else if is_lt(c) {
            let esc = match c {
                0x0A => "\\n",
                0x0D => "\\r",
                0x2028 => "\\u2028",
                _ => "\\u2029",
            };
            out.extend(esc.encode_utf16());
            s += 1;
            continue;
        }
        out.push(c);
        s += 1;
    }
    out
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DuplicateNames {
    First,
    All,
}

type NamedWriter<'a> = &'a dyn Fn(&[u16], &mut Vec<u16>);

struct Substitution<'a> {
    s: &'a [u16],
    position: usize,
    matched_len: usize,
    capture_count: usize,
    capture: &'a dyn Fn(usize) -> Option<&'a [u16]>,
    named: Option<NamedWriter<'a>>,
}

fn substitute(template: &[u16], sub: &Substitution<'_>, out: &mut Vec<u16>) {
    const DOLLAR: u16 = b'$' as u16;
    let s = sub.s;
    let mut i = 0;
    while let Some(&c) = template.get(i) {
        let peek = match template.get(i + 1) {
            Some(&p) if c == DOLLAR => p,
            _ => {
                out.push(c);
                i += 1;
                continue;
            }
        };
        match peek {
            0x24 => {
                out.push(DOLLAR);
                i += 2;
            }
            0x26 => {
                out.extend_from_slice(
                    s.get(sub.position..sub.position + sub.matched_len)
                        .unwrap_or_default(),
                );
                i += 2;
            }
            0x60 => {
                out.extend_from_slice(s.get(..sub.position).unwrap_or_default());
                i += 2;
            }
            0x27 => {
                let tail = (sub.position + sub.matched_len).min(s.len());
                out.extend_from_slice(s.get(tail..).unwrap_or_default());
                i += 2;
            }
            0x30..=0x39 => {
                let mut index = usize::from(peek - 0x30);
                let mut advance = 1;
                if let Some(&next) = template.get(i + 2)
                    && (0x30..=0x39).contains(&next)
                {
                    let two = index * 10 + usize::from(next - 0x30);
                    if two <= sub.capture_count {
                        index = two;
                        advance = 2;
                    }
                }
                if index == 0 || index > sub.capture_count {
                    out.push(DOLLAR);
                    i += 1;
                } else {
                    if let Some(text) = (sub.capture)(index) {
                        out.extend_from_slice(text);
                    }
                    i += 1 + advance;
                }
            }
            0x3C => {
                let Some(named) = sub.named else {
                    out.push(DOLLAR);
                    i += 1;
                    continue;
                };
                let rest = template.get(i + 2..).unwrap_or_default();
                match rest.iter().position(|&c| c == u16::from(b'>')) {
                    None => {
                        out.push(DOLLAR);
                        i += 1;
                    }
                    Some(rel) => {
                        named(rest.get(..rel).unwrap_or_default(), out);
                        i += 2 + rel + 1;
                    }
                }
            }
            _ => {
                out.push(DOLLAR);
                i += 1;
            }
        }
    }
}

pub fn get_substitution(
    matched: &[u16],
    s: &[u16],
    position: usize,
    captures: &[Option<Vec<u16>>],
    named_captures: Option<&[NamedCapture]>,
    replacement: &[u16],
) -> Vec<u16> {
    let capture = |i: usize| -> Option<&[u16]> { captures.get(i.wrapping_sub(1))?.as_deref() };
    let named = |name: &[u16], out: &mut Vec<u16>| {
        if let Some((_, Some(v))) = named_captures
            .unwrap_or_default()
            .iter()
            .find(|(n, _)| n == name)
        {
            out.extend_from_slice(v);
        }
    };
    let sub = Substitution {
        s,
        position,
        matched_len: matched.len(),
        capture_count: captures.len(),
        capture: &capture,
        named: if named_captures.is_some() {
            Some(&named)
        } else {
            None
        },
    };
    let mut out = Vec::with_capacity(replacement.len());
    substitute(replacement, &sub, &mut out);
    out
}

fn substitute_match(
    m: &Match,
    s: &[u16],
    template: &[u16],
    dup: DuplicateNames,
    out: &mut Vec<u16>,
) {
    let capture = |i: usize| m.group(s, i);
    let named = |name: &[u16], out: &mut Vec<u16>| {
        for (n, i) in m.names.as_deref().unwrap_or_default() {
            if n.as_slice() != name {
                continue;
            }
            if let Some(text) = m.group(s, *i as usize) {
                out.extend_from_slice(text);
                if dup == DuplicateNames::First {
                    return;
                }
            }
        }
    };
    let sub = Substitution {
        s,
        position: m.index,
        matched_len: m.end - m.index,
        capture_count: m.captures.len().saturating_sub(1),
        capture: &capture,
        named: if m.names.as_deref().is_none_or(<[_]>::is_empty) {
            None
        } else {
            Some(&named)
        },
    };
    substitute(template, &sub, out);
}

enum Replacer<'a> {
    Template(&'a [u16]),
    Function(&'a mut dyn FnMut(&Match, &[u16]) -> Vec<u16>),
}

fn regexp_replace(
    s: &[u16],
    re: &mut RegExp,
    mut replacer: Replacer<'_>,
) -> Result<Vec<u16>, JsError> {
    if let Replacer::Template(t) = replacer
        && !t.contains(&u16::from(b'$'))
    {
        return regexp_replace_plain(s, re, t);
    }
    let global = re.flags.global;
    if global {
        re.last_index = 0;
    }
    let mut results = Vec::new();
    while let Some(m) = re.try_exec(s)? {
        let empty = m.index == m.end;
        results.push(m);
        if !global {
            break;
        }
        if empty {
            re.last_index = re.advance_index(s, re.last_index);
        }
    }
    let dup = if global {
        DuplicateNames::All
    } else {
        DuplicateNames::First
    };
    let mut out = Vec::with_capacity(s.len());
    let mut next_source_position = 0;
    for m in &results {
        let position = m.index.min(s.len());
        let mut replacement = Vec::new();
        match &mut replacer {
            Replacer::Template(t) => substitute_match(m, s, t, dup, &mut replacement),
            Replacer::Function(f) => replacement = f(m, s),
        }
        if position >= next_source_position {
            out.extend_from_slice(s.get(next_source_position..position).unwrap_or_default());
            out.extend_from_slice(&replacement);
            next_source_position = position + (m.end - m.index);
        }
    }
    if next_source_position < s.len() {
        out.extend_from_slice(s.get(next_source_position..).unwrap_or_default());
    }
    Ok(out)
}

fn regexp_replace_plain(s: &[u16], re: &mut RegExp, text: &[u16]) -> Result<Vec<u16>, JsError> {
    let global = re.flags.global;
    if global {
        re.last_index = 0;
    }
    let mut results = Vec::new();
    while let Some((start, end)) = re.try_find(s)? {
        results.push((start, end));
        if !global {
            break;
        }
        if start == end {
            re.last_index = re.advance_index(s, re.last_index);
        }
    }
    let mut out = Vec::with_capacity(s.len());
    let mut next_source_position = 0;
    for (start, end) in results {
        let position = start.min(s.len());
        if position >= next_source_position {
            out.extend_from_slice(s.get(next_source_position..position).unwrap_or_default());
            out.extend_from_slice(text);
            next_source_position = position + (end - start);
        }
    }
    if next_source_position < s.len() {
        out.extend_from_slice(s.get(next_source_position..).unwrap_or_default());
    }
    Ok(out)
}

fn non_global_error(method: &str) -> JsError {
    JsError::new(
        ErrorKind::TypeError,
        format!("{method} called with a non-global RegExp argument"),
    )
}

#[inline]
pub fn replace(s: &[u16], re: &mut RegExp, replacement: &[u16]) -> Vec<u16> {
    try_replace(s, re, replacement).unwrap_or_else(|_| s.to_vec())
}

#[inline]
pub fn try_replace(s: &[u16], re: &mut RegExp, replacement: &[u16]) -> Result<Vec<u16>, JsError> {
    regexp_replace(s, re, Replacer::Template(replacement))
}

pub fn replace_fn(
    s: &[u16],
    re: &mut RegExp,
    f: &mut dyn FnMut(&Match, &[u16]) -> Vec<u16>,
) -> Vec<u16> {
    try_replace_fn(s, re, f).unwrap_or_else(|_| s.to_vec())
}

pub fn try_replace_fn(
    s: &[u16],
    re: &mut RegExp,
    f: &mut dyn FnMut(&Match, &[u16]) -> Vec<u16>,
) -> Result<Vec<u16>, JsError> {
    regexp_replace(s, re, Replacer::Function(f))
}

pub fn replace_all(s: &[u16], re: &mut RegExp, replacement: &[u16]) -> Result<Vec<u16>, JsError> {
    if !re.flags.global {
        return Err(non_global_error("String.prototype.replaceAll"));
    }
    regexp_replace(s, re, Replacer::Template(replacement))
}

pub fn replace_all_fn(
    s: &[u16],
    re: &mut RegExp,
    f: &mut dyn FnMut(&Match, &[u16]) -> Vec<u16>,
) -> Result<Vec<u16>, JsError> {
    if !re.flags.global {
        return Err(non_global_error("String.prototype.replaceAll"));
    }
    regexp_replace(s, re, Replacer::Function(f))
}

#[inline]
pub fn match_(s: &[u16], re: &mut RegExp) -> Option<MatchResult> {
    try_match(s, re).ok().flatten()
}

#[inline]
pub fn try_match(s: &[u16], re: &mut RegExp) -> Result<Option<MatchResult>, JsError> {
    if !re.flags.global {
        return Ok(re.try_exec(s)?.map(MatchResult::Single));
    }
    match_global(s, re)
}

fn match_global(s: &[u16], re: &mut RegExp) -> Result<Option<MatchResult>, JsError> {
    re.last_index = 0;
    let mut all = Vec::new();
    while let Some((start, end)) = re.try_find(s)? {
        if start == end {
            re.last_index = re.advance_index(s, re.last_index);
        }
        all.push(s.get(start..end).unwrap_or_default().to_vec());
    }
    Ok(if all.is_empty() {
        None
    } else {
        Some(MatchResult::All(all))
    })
}

pub fn match_all(s: &[u16], re: &RegExp) -> Result<Vec<Match>, JsError> {
    if !re.flags.global {
        return Err(non_global_error("String.prototype.matchAll"));
    }
    let mut matcher = re.clone();
    let mut out = Vec::new();
    while let Some(m) = matcher.try_exec(s)? {
        if m.index == m.end {
            matcher.last_index = matcher.advance_index(s, matcher.last_index);
        }
        out.push(m);
    }
    Ok(out)
}

pub fn search(s: &[u16], re: &RegExp) -> isize {
    re.find_from(s, 0)
        .ok()
        .flatten()
        .map_or(-1, |(start, _)| start as isize)
}

pub fn try_search(s: &[u16], re: &mut RegExp) -> Result<isize, JsError> {
    match re.find_from(s, 0) {
        Ok(m) => Ok(m.map_or(-1, |(start, _)| start as isize)),
        Err(e) => {
            re.last_index = 0;
            Err(e)
        }
    }
}

pub fn split(s: &[u16], re: &RegExp, limit: Option<u32>) -> Vec<Option<Vec<u16>>> {
    try_split(s, re, limit).unwrap_or_else(|_| vec![Some(s.to_vec())])
}

pub fn try_split(
    s: &[u16],
    re: &RegExp,
    limit: Option<u32>,
) -> Result<Vec<Option<Vec<u16>>>, JsError> {
    let lim = limit.map_or(usize::MAX, |l| l as usize);
    let mut out: Vec<Option<Vec<u16>>> = Vec::new();
    if lim == 0 {
        return Ok(out);
    }
    let size = s.len();
    if size == 0 {
        let mut splitter = re.clone();
        splitter.flags.sticky = true;
        if splitter.find_from(s, 0)?.is_some() {
            return Ok(out);
        }
        out.push(Some(Vec::new()));
        return Ok(out);
    }
    let sticky_steps = re.flags.unicode && re.flags.sticky;
    let mut searcher = re.clone();
    searcher.flags.sticky = sticky_steps;
    let mut p = 0;
    let mut q = p;
    while q < size {
        let Some(m) = searcher.exec_from(s, q)? else {
            if sticky_steps {
                q = searcher.advance_index(s, q);
                continue;
            }
            break;
        };
        if m.index >= size {
            break;
        }
        q = m.index;
        let e = m.end.min(size);
        if e == p {
            q = searcher.advance_index(s, q);
            continue;
        }
        out.push(Some(s.get(p..q).unwrap_or_default().to_vec()));
        if out.len() == lim {
            return Ok(out);
        }
        p = e;
        for i in 1..m.captures.len() {
            out.push(m.group(s, i).map(<[u16]>::to_vec));
            if out.len() == lim {
                return Ok(out);
            }
        }
        q = p;
    }
    out.push(Some(s.get(p..).unwrap_or_default().to_vec()));
    Ok(out)
}

fn index_of(s: &[u16], search: &[u16], from: usize) -> Option<usize> {
    if search.is_empty() {
        return (from <= s.len()).then_some(from);
    }
    s.get(from..)?
        .windows(search.len())
        .position(|w| w == search)
        .map(|i| i + from)
}

pub fn replace_str(s: &[u16], pattern: &[u16], replacement: &[u16]) -> Vec<u16> {
    let Some(position) = index_of(s, pattern, 0) else {
        return s.to_vec();
    };
    let mut out = Vec::with_capacity(s.len() + replacement.len());
    out.extend_from_slice(s.get(..position).unwrap_or_default());
    let no_capture = |_: usize| -> Option<&[u16]> { None };
    let sub = Substitution {
        s,
        position,
        matched_len: pattern.len(),
        capture_count: 0,
        capture: &no_capture,
        named: None,
    };
    substitute(replacement, &sub, &mut out);
    out.extend_from_slice(s.get(position + pattern.len()..).unwrap_or_default());
    out
}

pub fn replace_str_fn(
    s: &[u16],
    pattern: &[u16],
    f: &mut dyn FnMut(usize, &[u16]) -> Vec<u16>,
) -> Vec<u16> {
    let Some(position) = index_of(s, pattern, 0) else {
        return s.to_vec();
    };
    let mut out = Vec::with_capacity(s.len());
    out.extend_from_slice(s.get(..position).unwrap_or_default());
    out.extend(f(position, s));
    out.extend_from_slice(s.get(position + pattern.len()..).unwrap_or_default());
    out
}

pub fn replace_all_str(s: &[u16], pattern: &[u16], replacement: &[u16]) -> Vec<u16> {
    let advance_by = pattern.len().max(1);
    let mut positions = Vec::new();
    let mut position = index_of(s, pattern, 0);
    while let Some(p) = position {
        positions.push(p);
        position = index_of(s, pattern, p + advance_by);
    }
    let mut out = Vec::with_capacity(s.len());
    let mut end_of_last_match = 0;
    let no_capture = |_: usize| -> Option<&[u16]> { None };
    for p in positions {
        out.extend_from_slice(s.get(end_of_last_match..p).unwrap_or_default());
        let sub = Substitution {
            s,
            position: p,
            matched_len: pattern.len(),
            capture_count: 0,
            capture: &no_capture,
            named: None,
        };
        substitute(replacement, &sub, &mut out);
        end_of_last_match = p + pattern.len();
    }
    out.extend_from_slice(s.get(end_of_last_match..).unwrap_or_default());
    out
}

pub fn split_str(s: &[u16], separator: &[u16], limit: Option<u32>) -> Vec<Vec<u16>> {
    let lim = limit.map_or(usize::MAX, |l| l as usize);
    if lim == 0 {
        return Vec::new();
    }
    if separator.is_empty() {
        return s.iter().take(lim).map(|&c| vec![c]).collect();
    }
    if s.is_empty() {
        return vec![Vec::new()];
    }
    let mut out = Vec::new();
    let mut i = 0;
    let mut j = index_of(s, separator, 0);
    while let Some(jj) = j {
        out.push(s.get(i..jj).unwrap_or_default().to_vec());
        if out.len() == lim {
            return out;
        }
        i = jj + separator.len();
        j = index_of(s, separator, i);
    }
    out.push(s.get(i..).unwrap_or_default().to_vec());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    fn re(p: &str, f: &str) -> RegExp {
        match RegExp::from_str(p, f) {
            Ok(r) => r,
            Err(e) => panic!("{p}: {e}"),
        }
    }

    fn err(p: &str, f: &str) -> String {
        match RegExp::from_str(p, f) {
            Ok(_) => panic!("{p} compiled"),
            Err(e) => e.message,
        }
    }

    #[test]
    fn basic_exec() {
        let mut r = re(r"^\d{2}/\d{2}$", "");
        assert!(r.test(&u("12/34")));
        assert!(!r.test(&u("12/345")));
        let mut r = re("(a)|(b)", "g");
        let m = r.exec(&u("xb")).unwrap_or_else(|| panic!("no match"));
        assert_eq!(m.captures, vec![Some((1, 2)), None, Some((1, 2))]);
        assert_eq!(r.last_index, 2);
    }

    #[test]
    fn errors() {
        assert_eq!(
            err("(", "gi"),
            "Invalid regular expression: /(/gi: Unterminated group"
        );
        assert_eq!(
            err("a", "gg"),
            "Invalid flags supplied to RegExp constructor 'gg'"
        );
        assert_eq!(
            err("a{2,1}", ""),
            "Invalid regular expression: /a{2,1}/: numbers out of order in {} quantifier"
        );
        assert_eq!(
            err("[b-a]", ""),
            "Invalid regular expression: /[b-a]/: Range out of order in character class"
        );
        assert_eq!(
            err("(?<a>.)(?<a>.)", ""),
            "Invalid regular expression: /(?<a>.)(?<a>.)/: Duplicate capture group name"
        );
    }

    #[test]
    fn annex_b() {
        let mut r = re(r"\u{2}", "");
        assert!(r.test(&u("uu")));
        let mut r = re(r"]{}", "");
        assert!(r.test(&u("]{}")));
        let mut r = re(r"\c", "");
        assert!(r.test(&u("\\c")));
        let mut r = re(r"\8\1", "");
        assert!(r.test(&u("8\u{1}")));
    }

    #[test]
    fn replace_and_split() {
        let mut r = re(r"\D", "g");
        assert_eq!(replace(&u("1a2b3"), &mut r, &u("")), u("123"));
        let mut r = re(r"(\d)(\d)", "g");
        assert_eq!(
            replace(&u("1234"), &mut r, &u("$2$1$$$&$0")),
            u("21$12$043$34$0")
        );
        let r = re(r"(-)|,", "");
        assert_eq!(
            split(&u("a-b,c"), &r, None),
            vec![Some(u("a")), Some(u("-")), Some(u("b")), None, Some(u("c"))]
        );
        assert_eq!(split_str(&u("a,b"), &u(","), None), vec![u("a"), u("b")]);
        assert_eq!(replace_all_str(&u("abc"), &u(""), &u("-")), u("-a-b-c-"));
    }

    #[test]
    fn lookbehind_and_backrefs() {
        let mut r = re(r"(?<=(\d+)(\d+))$", "");
        let m = r.exec(&u("1053")).unwrap_or_else(|| panic!("no match"));
        assert_eq!(m.captures, vec![Some((4, 4)), Some((0, 1)), Some((1, 4))]);
        let mut r = re(r"(?<=\1(a))b", "");
        assert!(r.test(&u("aab")));
        let mut r = re(r"(a)\1", "i");
        assert!(r.test(&u("aA")));
    }

    #[test]
    fn source_escaping() {
        assert_eq!(re("", "").source(), u("(?:)"));
        assert_eq!(re("a/b[/]\n", "").source(), u("a\\/b[/]\\n"));
    }

    #[test]
    fn stack_overflow_is_a_range_error() {
        let mut r = re(r"(?:a?){99999999999}", "g");
        let s = u("aaaa");
        let overflow = JsError::stack_overflow();
        r.last_index = 1;
        assert_eq!(r.try_exec(&s), Err(overflow.clone()));
        assert_eq!(r.last_index, 1);
        assert!(r.exec(&s).is_none());
        assert_eq!(r.try_test(&s), Err(overflow.clone()));
        assert_eq!(try_search(&s, &mut r), Err(overflow.clone()));
        assert_eq!(r.last_index, 0);
        r.last_index = 2;
        let mut called = 0;
        let result = try_replace_fn(&s, &mut r, &mut |_, _| {
            called += 1;
            Vec::new()
        });
        assert_eq!(result, Err(overflow));
        assert_eq!((r.last_index, called), (0, 0));
    }

    #[test]
    fn a_loop_that_repeats_without_reading_runs_out_of_stack() {
        let overflow = JsError::stack_overflow();
        for p in [
            r"(?:a?){99999999999}",
            r"\1{99999999999}(a|)",
            r"(a?){99999999999}",
            r"(?:(?:a?){1000}){99999999}",
        ] {
            assert_eq!(re(p, "").try_exec(&[]), Err(overflow.clone()), "{p}");
        }
        let m = re(r"(a?){100000}b", "").exec(&u("b"));
        assert_eq!(
            m.map(|m| m.captures),
            Some(vec![Some((0, 1)), Some((0, 0))])
        );
    }

    #[test]
    fn modifiers_follow_the_specification() {
        assert!(re(r"(?i:x|[ab])", "").test(&u("B")));
        assert!(!re(r"(?i:x|[^ab])", "").test(&u("B")));
        assert!(re(r"(?i:\u0178)", "").test(&u("\u{ff}")));
        assert!(re(r"(?i:(?:x|y)(?:x|y)(?:x|y)(?:x|y)(?:x|y)A)b", "").test(&u("xxxxxab")));
        assert!(re(r"^(?i:)\W$", "u").test(&u("\u{212A}")));
        assert!(!re(r"^(?-i:)\W$", "iu").test(&u("\u{212A}")));
        assert!(!re(r"(?i:a)b", "").test(&u("AB")));
        assert!(re(r"(?-i:a)b", "i").test(&u("aB")));
    }

    fn span(r: &mut RegExp, s: &str) -> Option<(usize, usize)> {
        r.exec(&u(s)).map(|m| (m.index, m.end))
    }

    fn timed<T>(limit_ms: u128, what: &str, f: impl FnOnce() -> T) -> T {
        let start = std::time::Instant::now();
        let out = f();
        let took = start.elapsed().as_millis();
        assert!(took < limit_ms, "{what}: {took} ms");
        out
    }

    #[test]
    fn a_lookbehind_first_pattern_starts_only_where_its_first_unit_is() {
        let p = r"(?<!\b(?:const|let)\s*)title\s*=";
        let spaces = u(&" ".repeat(1_000_000));
        let mut r = re(p, "g");
        assert!(timed(2000, p, || r.exec(&spaces)).is_none());
        assert_eq!(r.last_index, 0);
        let mut r = re(p, "g");
        assert_eq!(span(&mut r, "x  title = 1"), Some((3, 10)));
        assert_eq!(span(&mut r, "let  title = 1"), None);
        assert_eq!(span(&mut re(r"(?=t)\w+", ""), "a ti"), Some((2, 4)));
        assert_eq!(span(&mut re(r"(?<=a)b|(?!x)c", ""), "xcab"), Some((1, 2)));
    }

    #[test]
    fn a_failing_scan_with_a_literal_after_it_stays_fast() {
        let input = u(&"{ a:b; ".repeat(30_000));
        for p in [
            r"\{[^}]*?scale:",
            r"\{[^}]{0,1500}?(?<![\w-])scale:",
            r"\{[^}]{0,1500}?scale:",
            r"\{[^}]{0,1500}scale:",
        ] {
            let mut r = re(p, "g");
            assert!(timed(2000, p, || r.exec(&input)).is_none(), "{p}");
        }
        let spaces = " ".repeat(200_000);
        for p in [r"\{[^}]*?(?<!x\s*)scale:", r"\{[^}]*(?<!x\s*)scale:"] {
            let mut r = re(p, "");
            let closed = u(&format!("{{{spaces}}}scale:"));
            assert!(timed(2000, p, || r.exec(&closed)).is_none(), "{p}");
            let open = u(&format!("{{{spaces}scale:"));
            let m = timed(2000, p, || r.exec(&open));
            assert_eq!(m.map(|m| (m.index, m.end)), Some((0, open.len())), "{p}");
        }
    }

    #[test]
    fn a_match_starts_only_where_its_first_two_units_and_a_leading_boundary_allow() {
        let words = r"\b(?:check(?:ing)?|contact|reload|your (?:changes|work)|a|in)\b";
        let mut r = re(words, "i");
        assert_eq!(span(&mut r, "xa a"), Some((3, 4)));
        assert_eq!(span(&mut r, "something IN"), Some((10, 12)));
        assert_eq!(span(&mut r, "loaded your WORK."), Some((7, 16)));
        assert_eq!(span(&mut r, "rechecking checking"), Some((11, 19)));
        assert_eq!(span(&mut r, "a"), Some((0, 1)));
        assert_eq!(span(&mut re(r"ab|c", ""), "zzc"), Some((2, 3)));
        assert_eq!(span(&mut re(r"\b(?:-x|ab)", ""), "a-x"), Some((1, 3)));
        assert_eq!(span(&mut re(r"\Bab", ""), "cab"), Some((1, 3)));
        assert_eq!(span(&mut re(r"\b(?:ab|cd)\b", "i"), "xab AB"), Some((4, 6)));
        assert_eq!(span(&mut re("请重试|接続", ""), "x请重试"), Some((1, 4)));
        assert_eq!(span(&mut re("请重试|接続", ""), "\u{8bf7}\u{8bf7}"), None);
        assert_eq!(span(&mut re(r"a\d+|bc", ""), "xa a5"), Some((3, 5)));
        assert_eq!(span(&mut re(r"a\d+|bc", ""), "xa"), None);
        assert_eq!(span(&mut re(r"x*yz", ""), "yz"), Some((0, 2)));
        assert_eq!(span(&mut re(r"x{2,}y", ""), "xy xxy"), Some((3, 6)));
        assert_eq!(span(&mut re(r"x?yz", ""), "xyyz"), Some((2, 4)));
        let stars = r"(?<![\w-])(?:stars?|magic)(?![\w-])";
        assert_eq!(span(&mut re(stars, "gi"), "a-star a STAR b"), Some((9, 13)));
        let mut r = re(r"\b(?:ab|cd)", "y");
        r.last_index = 2;
        assert_eq!(r.exec(&u("x cd")).map(|m| m.index), Some(2));
        r.last_index = 1;
        assert!(r.exec(&u("xcd")).is_none());
        let mut r = re(r"ab|cd", "y");
        r.last_index = 1;
        assert!(r.exec(&u("xcx")).is_none());
    }

    #[test]
    fn the_required_literal_comes_only_from_what_every_match_reads() {
        assert_eq!(span(&mut re(r"a(?:bc)?d", ""), "xad"), Some((1, 3)));
        assert_eq!(span(&mut re(r"(?:ab|cd)e", ""), "cde"), Some((0, 3)));
        assert_eq!(span(&mut re(r"x(?=abc)", ""), "xab xabc"), Some((4, 5)));
        assert_eq!(span(&mut re(r"(?<=abc)x", ""), "abcx"), Some((3, 4)));
        assert_eq!(span(&mut re(r"q(?:ab)+z", ""), "qababz"), Some((0, 6)));
        assert_eq!(span(&mut re(r"q(?:ab)*z", ""), "qz"), Some((0, 2)));
        assert_eq!(span(&mut re(r"SCALE:", "i"), "a scale:"), Some((2, 8)));
        assert_eq!(span(&mut re(r"a\u03c3b", "i"), "A\u{3c2}B"), Some((0, 3)));
        assert_eq!(span(&mut re(r"(?i:ab)c", ""), "ABc"), Some((0, 3)));
        assert_eq!(span(&mut re(r"(?i:ab)c", ""), "ABC"), None);
        let mut r = re(r"\d+px", "g");
        let s = u("1px 22 33px");
        assert_eq!(r.exec(&s).map(|m| m.index), Some(0));
        assert_eq!(r.exec(&s).map(|m| m.index), Some(7));
        assert!(r.exec(&s).is_none());
        let mut r = re(r"ab", "y");
        r.last_index = 1;
        assert_eq!(r.exec(&u("aab")).map(|m| m.index), Some(1));
    }

    #[test]
    fn the_unicode_flag_examples_from_the_issue() {
        let mut r = re(r"(?<![\p{L}\p{N}\p{M}_$.])os_log\s*$", "u");
        assert!(r.test(&u("os_log  ")));
        assert!(r.test(&u("-os_log")));
        assert!(!r.test(&u("xos_log")));
        assert!(!r.test(&u("éos_log")));
        assert!(!r.test(&u("1os_log")));
        let mut r = re(
            r#"^(?:\s*[\p{Extended_Pictographic}\p{Emoji_Modifier}\uFE0F\u200D]+)?\s*(?:[!?.]|["'`}]|<|$)"#,
            "iu",
        );
        assert!(r.test(&u("\u{1F44D}\u{1F3FD} !")));
        assert!(r.test(&u("  \u{1F600}")));
        assert!(!r.test(&u("\u{1F600}a")));
        assert!(!r.test(&u("a")));
        let r = re(r"\p{Lu}[\p{Ll}'’-]+[.!]", "gu");
        let found: Vec<Vec<u16>> = match_all(&u("Hello. World! Ünïcode. É."), &r)
            .unwrap_or_else(|e| panic!("{e}"))
            .iter()
            .map(|m| u("Hello. World! Ünïcode. É.")[m.index..m.end].to_vec())
            .collect();
        assert_eq!(found, vec![u("Hello."), u("World!"), u("Ünïcode.")]);
    }

    #[test]
    fn the_unicode_flag_reads_code_points() {
        assert!(re("^.$", "u").test(&u("\u{1F600}")));
        assert!(!re("^.$", "").test(&u("\u{1F600}")));
        assert!(!re(r"\uD83D", "u").test(&u("\u{1F600}")));
        assert!(re(r"\uD83D", "").test(&u("\u{1F600}")));
        assert!(re(r"^[\u{1F600}-\u{1F64F}]$", "u").test(&u("\u{1F610}")));
        assert!(re(r"^\p{Lu}+$", "u").test(&u("ABÇ")));
        assert!(re(r"^\P{Lu}+$", "u").test(&u("abc")));
        assert!(re(r"^\p{Script=Greek}+$", "u").test(&u("αβγ")));
        let mut r = re(".", "gu");
        r.last_index = 1;
        let m = r
            .exec(&u("\u{1F600}x"))
            .unwrap_or_else(|| panic!("no match"));
        assert_eq!((m.index, m.end, r.last_index), (0, 2, 2));
        let mut r = re("x", "yu");
        r.last_index = 1;
        assert!(r.exec(&u("\u{1F600}x")).is_none());
        assert_eq!(r.last_index, 0);
    }

    #[test]
    fn the_unicode_flag_steps_over_pairs_after_an_empty_match() {
        let r = re("(?:)", "u");
        assert_eq!(
            split(&u("\u{1F600}\u{1F601}"), &r, None),
            vec![Some(u("\u{1F600}")), Some(u("\u{1F601}"))]
        );
        let mut r = re("(?:)", "gu");
        assert_eq!(
            replace(&u("a\u{1F600}b"), &mut r, &u("-")),
            u("-a-\u{1F600}-b-")
        );
        let r = re("(?:)", "gu");
        let starts: Vec<usize> = match_all(&u("\u{1F600}x"), &r)
            .unwrap_or_else(|e| panic!("{e}"))
            .iter()
            .map(|m| m.index)
            .collect();
        assert_eq!(starts, vec![0, 2, 3]);
    }

    #[test]
    fn the_unicode_flag_folds_case_by_simple_case_folding() {
        assert!(re(r"\u017F", "iu").test(&u("s")));
        assert!(!re(r"\u017F", "i").test(&u("s")));
        assert!(re(r"\u212A", "iu").test(&u("k")));
        assert!(re(r"\u{10400}", "iu").test(&u("\u{10428}")));
        assert!(re(r"\u1E9E", "iu").test(&u("\u{DF}")));
        assert!(re(r"\w", "iu").test(&u("\u{17F}")));
        assert!(!re(r"\w", "i").test(&u("\u{17F}")));
        assert!(!re(r"a\b", "iu").test(&u("a\u{17F}")));
        assert!(re(r"a\b", "u").test(&u("a\u{17F}")));
        assert!(re(r"(?-i:a\b)", "iu").test(&u("a\u{17F}")));
        assert!(re(r"(.)\1", "iu").test(&u("\u{10400}\u{10428}")));
        assert!(re(r"\p{Lu}", "iu").test(&u("a")));
    }

    #[test]
    fn the_unicode_flag_has_v8s_syntax_errors() {
        for (p, message) in [
            (r"\p{Foo}", "Invalid property name"),
            (r"\p{L", "Invalid property name"),
            (r"[\p{Foo}]", "Invalid property name in character class"),
            (r"\-", "Invalid escape"),
            (r"\u{110000}", "Invalid Unicode escape"),
            ("a{", "Incomplete quantifier"),
            (r"\c0", "Invalid Unicode escape"),
            (r"\01", "Invalid decimal escape"),
            ("(?=a)*", "Invalid quantifier"),
            (r"[\d-z]", "Invalid character class"),
            (r"\k", "Invalid named reference"),
            ("}", "Lone quantifier brackets"),
        ] {
            assert_eq!(
                err(p, "u"),
                format!("Invalid regular expression: /{p}/u: {message}")
            );
        }
        assert_eq!(err("a", "v"), "jsre: the v flag is not supported");
    }

    #[test]
    fn named_groups_and_substitution() {
        let mut r = re(r"(?<y>.)(?:(?<x>a)|(?<x>b))", "");
        let m = r.exec(&u("1b")).unwrap_or_else(|| panic!("no match"));
        assert_eq!(
            m.groups,
            Some(vec![(u("y"), Some((0, 1))), (u("x"), Some((1, 2)))])
        );
        assert_eq!(m.named_group(&u("1b"), &u("x")), Some(&u("b")[..]));
        let mut r = re(r"(?:(?<x>a)|(?<x>b))", "");
        assert_eq!(replace(&u("xb"), &mut r, &u("[$<x>]")), u("x[b]"));
        let mut r = re(r"(?:(?<x>a)|(?<x>b))", "g");
        assert_eq!(replace(&u("abab"), &mut r, &u("[$<x>]")), u("[a][b][a][b]"));
        let caps = [Some(u("b"))];
        assert_eq!(
            get_substitution(&u("b"), &u("abc"), 1, &caps, None, &u("[$1$`$'$&$$]")),
            u("[bacb$]")
        );
        let r = re(r"(\d)", "");
        assert_eq!(
            split(&u("a1b2c"), &r, Some(3)),
            vec![Some(u("a")), Some(u("1")), Some(u("b"))]
        );
    }
}
