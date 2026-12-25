use super::parser::{Assertion, Ast, INFINITY, Node, NodeId};
use super::unicode::{
    LINE_TERMINATOR_RANGES, case_table, is_word_char, negate_ranges, normalize_ranges,
};

pub(super) const UNSET: u32 = u32::MAX;

pub(super) const NO_REG: u32 = u32::MAX;

pub(super) const NO_GUARD: u32 = u32::MAX;

pub(super) const ONE_PASS_REGS: u32 = 32;

#[derive(Clone, Debug)]
pub(super) struct Guard {
    pub(super) first: CharSet,
    at_end: bool,
}

impl Guard {
    #[inline]
    pub(super) fn allows(&self, input: &[u16], pos: usize) -> bool {
        match input.get(pos) {
            Some(&c) => self.first.contains(c),
            None => self.at_end,
        }
    }

    fn is_never(&self) -> bool {
        self.first.ranges.is_empty() && !self.at_end
    }

    fn excludes(&self, other: &Guard) -> bool {
        !(self.at_end && other.at_end) && !ranges_overlap(&self.first.ranges, &other.first.ranges)
    }
}

fn ranges_overlap(a: &[(u16, u16)], b: &[(u16, u16)]) -> bool {
    let (mut i, mut j) = (0, 0);
    while let (Some(&(a_lo, a_hi)), Some(&(b_lo, b_hi))) = (a.get(i), b.get(j)) {
        if a_hi < b_lo {
            i += 1;
        } else if b_hi < a_lo {
            j += 1;
        } else {
            return true;
        }
    }
    false
}

fn ranges_cover(outer: &[(u16, u16)], inner: &[(u16, u16)]) -> bool {
    inner.iter().all(|&(lo, hi)| {
        let i = outer.partition_point(|&(_, o_hi)| o_hi < lo);
        outer
            .get(i)
            .is_some_and(|&(o_lo, o_hi)| o_lo <= lo && hi <= o_hi)
    })
}

#[derive(Clone, Debug)]
pub(super) struct CharSet {
    low: [u64; 4],
    high: Vec<(u16, u16)>,
    pub(super) ranges: Vec<(u16, u16)>,
}

impl CharSet {
    pub(super) fn new(ranges: Vec<(u16, u16)>) -> CharSet {
        let mut low = [0u64; 4];
        let mut high = Vec::new();
        for &(lo, hi) in &ranges {
            if lo < 0x100 {
                let top = hi.min(0xFF);
                for c in lo..=top {
                    low[usize::from(c >> 6)] |= 1u64 << (c & 63);
                }
            }
            if hi >= 0x100 {
                high.push((lo.max(0x100), hi));
            }
        }
        CharSet { low, high, ranges }
    }

    #[inline(always)]
    pub(super) fn contains(&self, c: u16) -> bool {
        if c < 0x100 {
            self.contains_low(c)
        } else {
            self.contains_high(c)
        }
    }

    #[inline(always)]
    fn contains_low(&self, c: u16) -> bool {
        let word = self.low.get(usize::from(c >> 6)).copied().unwrap_or(0);
        (word >> (c & 63)) & 1 != 0
    }

    #[inline(never)]
    fn contains_high(&self, c: u16) -> bool {
        let i = self.high.partition_point(|&(_, hi)| hi < c);
        self.high.get(i).is_some_and(|&(lo, _)| lo <= c)
    }

    #[inline(always)]
    pub(super) fn find_in(&self, units: &[u16]) -> Option<usize> {
        let mut i = 0;
        while let Some(&c) = units.get(i) {
            let hit = if c < 0x100 {
                self.contains_low(c)
            } else {
                self.contains_high(c)
            };
            if hit {
                return Some(i);
            }
            i += 1;
        }
        None
    }

    #[inline(always)]
    pub(super) fn prefix_len(&self, units: &[u16]) -> usize {
        let mut i = 0;
        while let Some(&c) = units.get(i) {
            let hit = if c < 0x100 {
                self.contains_low(c)
            } else {
                self.contains_high(c)
            };
            if !hit {
                break;
            }
            i += 1;
        }
        i
    }
}

#[derive(Clone, Debug)]
pub(super) struct CpSet {
    pub(super) bmp: CharSet,
    astral: Vec<(u32, u32)>,
    pub(super) first: Vec<(u16, u16)>,
}

impl CpSet {
    fn new(ranges: &[(u32, u32)]) -> CpSet {
        let mut bmp = Vec::new();
        let mut astral = Vec::new();
        for &(lo, hi) in ranges {
            if lo <= 0xFFFF {
                bmp.push((lo as u16, hi.min(0xFFFF) as u16));
            }
            if hi > 0xFFFF {
                astral.push((lo.max(0x10000), hi));
            }
        }
        let mut first = bmp.clone();
        for &(lo, hi) in &astral {
            first.push((lead(lo), lead(hi)));
        }
        normalize_ranges(&mut first);
        CpSet {
            bmp: CharSet::new(bmp),
            astral,
            first,
        }
    }

    #[inline]
    pub(super) fn contains(&self, c: u32) -> bool {
        match u16::try_from(c) {
            Ok(unit) => self.bmp.contains(unit),
            Err(_) => {
                let i = self.astral.partition_point(|&(_, hi)| hi < c);
                self.astral.get(i).is_some_and(|&(lo, _)| lo <= c)
            }
        }
    }
}

fn lead(c: u32) -> u16 {
    (0xD800 + ((c - 0x10000) >> 10)) as u16
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Unit {
    One(u16),
    Two(u16, u16),
    Set(u32),
    Any,
}

#[derive(Clone, Debug)]
#[repr(align(32))]
pub(super) enum Inst {
    Char {
        m: Unit,
        back: bool,
    },
    CodePoint {
        set: u32,
        back: bool,
    },
    Assert(Assertion),
    Save {
        reg: u32,
    },
    Clear {
        from: u32,
        to: u32,
    },
    Fork {
        next: u32,
        alt: u32,
        next_guard: u32,
        alt_guard: u32,
    },
    Jump {
        to: u32,
    },
    LoopInit {
        reg: u32,
    },
    LoopHead {
        reg: u32,
        min: u32,
        max: u32,
        greedy: bool,
        exit: u32,
        body_guard: u32,
        exit_guard: u32,
    },
    LoopTail {
        reg: u32,
        pos_reg: u32,
        min: u32,
        head: u32,
    },
    Run {
        m: Unit,
        min: u32,
        max: u32,
        greedy: bool,
        back: bool,
        possessive: bool,
        follow: u32,
    },
    BackRef {
        group: u32,
        icase: bool,
        back: bool,
        unicode: bool,
    },
    LookStart {
        negative: bool,
        reg: u32,
        end: u32,
    },
    LookEnd {
        negative: bool,
        reg: u32,
        cap_from: u32,
        cap_to: u32,
    },
    Match,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Step {
    Unit(Unit),
    Repeat(Unit, u32),
    Assert(Assertion),
}

pub(super) struct Program {
    pub(super) insts: Vec<Inst>,
    pub(super) sets: Vec<CharSet>,
    pub(super) cp_sets: Vec<CpSet>,
    pub(super) unicode: bool,
    pub(super) reg_count: usize,
    pub(super) capture_count: usize,
    pub(super) first: Option<CharSet>,
    pub(super) anchored: bool,
    pub(super) simple: Option<Vec<Step>>,
    pub(super) guards: Vec<Guard>,
    pub(super) one_pass: bool,
    pub(super) min_len: usize,
    pub(super) needle: Option<Needle>,
    pub(super) pairs: Option<Pairs>,
    pub(super) word_start: bool,
}

#[derive(Clone, Debug)]
pub(super) struct Pairs {
    bits: Box<[u64; 1024]>,
}

impl Pairs {
    #[inline(always)]
    pub(super) fn allows(&self, input: &[u16], pos: usize) -> bool {
        let (Some(&a), Some(&b)) = (input.get(pos), input.get(pos + 1)) else {
            return true;
        };
        let i = (usize::from(a & 0xFF) << 8) | usize::from(b & 0xFF);
        self.bits
            .get(i >> 6)
            .is_some_and(|w| (w >> (i & 63)) & 1 != 0)
    }
}

#[derive(Clone, Debug)]
pub(super) struct Needle {
    units: Vec<(u16, u16)>,
}

impl Needle {
    pub(super) fn find(&self, input: &[u16], from: usize) -> Option<usize> {
        let (&(a, b), rest) = self.units.split_first()?;
        let last = input.len().checked_sub(self.units.len())?;
        let mut at = from;
        while at <= last {
            at += input
                .get(at..=last)?
                .iter()
                .position(|&c| c == a || c == b)?;
            let tail = input.get(at + 1..at + self.units.len())?;
            if rest.iter().zip(tail).all(|(&(x, y), &c)| c == x || c == y) {
                return Some(at);
            }
            at += 1;
        }
        None
    }
}

fn needle(ast: &Ast) -> Option<Needle> {
    enum Item {
        Node(NodeId),
        Break,
    }
    let mut best: Vec<(u16, u16)> = Vec::new();
    let mut run: Vec<(u16, u16)> = Vec::new();
    let flush = |run: &mut Vec<(u16, u16)>, best: &mut Vec<(u16, u16)>| {
        if run.len() > best.len() {
            *best = std::mem::take(run);
        } else {
            run.clear();
        }
    };
    let mut work = vec![Item::Node(ast.root)];
    let mut budget = 1usize << 14;
    while let Some(item) = work.pop() {
        let Some(left) = budget.checked_sub(1) else {
            break;
        };
        budget = left;
        let id = match item {
            Item::Break => {
                flush(&mut run, &mut best);
                continue;
            }
            Item::Node(id) => id,
        };
        match ast.nodes.get(id) {
            Some(Node::Empty) => {}
            Some(&Node::Char { c, icase }) => {
                let pair = if icase {
                    match *case_table().equivalents(c).as_slice() {
                        [a] => Some((a, a)),
                        [a, b] => Some((a, b)),
                        _ => None,
                    }
                } else {
                    Some((c, c))
                };
                match pair {
                    Some(pair) => run.push(pair),
                    None => flush(&mut run, &mut best),
                }
            }
            Some(Node::Seq(items)) => work.extend(items.iter().rev().map(|&i| Item::Node(i))),
            Some(Node::Capture { body, .. } | Node::Group { body }) => work.push(Item::Node(*body)),
            Some(&Node::Quant { min, body, .. }) if min >= 1 => {
                flush(&mut run, &mut best);
                work.push(Item::Break);
                work.push(Item::Node(body));
            }
            _ => flush(&mut run, &mut best),
        }
    }
    flush(&mut run, &mut best);
    (!best.is_empty()).then_some(Needle { units: best })
}

enum Task {
    Node(NodeId, bool),
    Emit(Inst),
    ForkPending,
    PatchFork,
    JumpPending(usize),
    PatchJumps(usize),
    LoopHead {
        reg: u32,
        min: u32,
        max: u32,
        greedy: bool,
    },
    LoopTail {
        reg: u32,
        pos_reg: u32,
        min: u32,
    },
    OptionalStart {
        greedy: bool,
    },
    PatchOptional,
    LookStart {
        negative: bool,
        reg: u32,
    },
    LookEnd {
        negative: bool,
        reg: u32,
        cap_from: u32,
        cap_to: u32,
    },
}

struct Compiler<'a> {
    ast: &'a Ast,
    insts: Vec<Inst>,
    sets: Vec<CharSet>,
    cp_sets: Vec<CpSet>,
    reg_count: u32,
    pending_forks: Vec<usize>,
    jump_lists: Vec<Vec<usize>>,
    loop_heads: Vec<usize>,
    optionals: Vec<(usize, bool)>,
    looks: Vec<usize>,
    has_backrefs: bool,
}

pub(super) fn compile(ast: &Ast) -> Option<Program> {
    let capture_count = ast.capture_count as usize;
    let mut c = Compiler {
        ast,
        insts: Vec::new(),
        sets: Vec::new(),
        cp_sets: Vec::new(),
        reg_count: u32::try_from(2 * (capture_count + 1)).ok()?,
        pending_forks: Vec::new(),
        jump_lists: Vec::new(),
        loop_heads: Vec::new(),
        optionals: Vec::new(),
        looks: Vec::new(),
        has_backrefs: ast.nodes.iter().any(|n| matches!(n, Node::BackRef { .. })),
    };
    let mut tasks = vec![Task::Emit(Inst::Match), Task::Node(ast.root, false)];
    while let Some(task) = tasks.pop() {
        c.run(task, &mut tasks)?;
    }
    u32::try_from(c.insts.len()).ok()?;
    let sure = infallible(&c.insts);
    mark_possessive(&mut c.insts, &c.sets, &c.cp_sets, &sure);
    let guards = add_guards(&mut c.insts, &c.sets, &c.cp_sets, &sure);
    let first = first_units(&c.insts, &c.sets, &c.cp_sets).map(CharSet::new);
    let pairs = if first.is_some() {
        first_pairs(&c.insts, &c.sets, &c.cp_sets)
    } else {
        None
    };
    let anchored = is_anchored(&c.insts);
    let word_start = starts_at_word(&c.insts, first.as_ref());
    let simple = simple_steps(&c.insts);
    let one_pass = simple.is_none()
        && c.reg_count <= ONE_PASS_REGS
        && is_one_pass(&c.insts, &c.sets, &guards, &sure);
    Some(Program {
        insts: c.insts,
        sets: c.sets,
        cp_sets: c.cp_sets,
        unicode: ast.unicode,
        reg_count: c.reg_count as usize,
        capture_count,
        first,
        anchored,
        simple,
        guards,
        one_pass,
        min_len: ast.min_match.get(ast.root).map_or(0, |&n| n as usize),
        needle: if anchored { None } else { needle(ast) },
        pairs,
        word_start,
    })
}

fn simple_steps(insts: &[Inst]) -> Option<Vec<Step>> {
    let (Inst::Match, body) = insts.split_last()? else {
        return None;
    };
    body.iter()
        .map(|inst| match *inst {
            Inst::Char { m, back: false } => Some(Step::Unit(m)),
            Inst::Run {
                m,
                min,
                max,
                back: false,
                ..
            } if min == max && max < INFINITY => Some(Step::Repeat(m, min)),
            Inst::Assert(a) => Some(Step::Assert(a)),
            _ => None,
        })
        .collect()
}

impl Compiler<'_> {
    fn pc(&self) -> u32 {
        self.insts.len() as u32
    }

    fn new_reg(&mut self, n: u32) -> Option<u32> {
        let r = self.reg_count;
        self.reg_count = self.reg_count.checked_add(n)?;
        Some(r)
    }

    fn unit_for(&mut self, mut ranges: Vec<(u16, u16)>, negated: bool, icase: bool) -> Unit {
        if icase {
            ranges = case_table().close_over(&ranges);
        }
        if negated {
            ranges = negate_ranges(&ranges);
        }
        match ranges.as_slice() {
            [(0, 0xFFFF)] => Unit::Any,
            [(a, b)] if a == b => Unit::One(*a),
            [(a, b), (c, d)] if a == b && c == d => Unit::Two(*a, *c),
            [(a, b)] if u32::from(*b) == u32::from(*a) + 1 => Unit::Two(*a, *b),
            _ => {
                let id = self.sets.len() as u32;
                self.sets.push(CharSet::new(ranges));
                Unit::Set(id)
            }
        }
    }

    fn char_unit(&mut self, c: u16, icase: bool) -> Unit {
        if !icase {
            return Unit::One(c);
        }
        let eq = case_table().equivalents(c);
        match eq.as_slice() {
            [a] => Unit::One(*a),
            [a, b] => Unit::Two(*a, *b),
            _ => self.unit_for(eq.iter().map(|&u| (u, u)).collect(), false, false),
        }
    }

    fn single_unit(&mut self, id: NodeId) -> Option<Unit> {
        match &self.ast.nodes[id] {
            Node::Char { c, icase } => Some(self.char_unit(*c, *icase)),
            Node::Class {
                ranges,
                negated,
                icase,
            } => {
                let (ranges, negated, icase) = (ranges.clone(), *negated, *icase);
                Some(self.unit_for(ranges, negated, icase))
            }
            _ => None,
        }
    }

    fn run(&mut self, task: Task, tasks: &mut Vec<Task>) -> Option<()> {
        match task {
            Task::Node(id, back) => self.node(id, back, tasks)?,
            Task::Emit(inst) => self.insts.push(inst),
            Task::ForkPending => {
                self.pending_forks.push(self.insts.len());
                let next = self.pc() + 1;
                self.insts.push(Inst::Fork {
                    next,
                    alt: 0,
                    next_guard: NO_GUARD,
                    alt_guard: NO_GUARD,
                });
            }
            Task::PatchFork => {
                let at = self.pending_forks.pop()?;
                let here = self.pc();
                if let Some(Inst::Fork { alt, .. }) = self.insts.get_mut(at) {
                    *alt = here;
                }
            }
            Task::JumpPending(list) => {
                let at = self.insts.len();
                self.jump_lists.get_mut(list)?.push(at);
                self.insts.push(Inst::Jump { to: 0 });
            }
            Task::PatchJumps(list) => {
                let here = self.pc();
                let jumps = std::mem::take(self.jump_lists.get_mut(list)?);
                for at in jumps {
                    if let Some(Inst::Jump { to }) = self.insts.get_mut(at) {
                        *to = here;
                    }
                }
            }
            Task::LoopHead {
                reg,
                min,
                max,
                greedy,
            } => {
                self.loop_heads.push(self.insts.len());
                self.insts.push(Inst::LoopHead {
                    reg,
                    min,
                    max,
                    greedy,
                    exit: 0,
                    body_guard: NO_GUARD,
                    exit_guard: NO_GUARD,
                });
            }
            Task::LoopTail { reg, pos_reg, min } => {
                let head = self.loop_heads.pop()?;
                self.insts.push(Inst::LoopTail {
                    reg,
                    pos_reg,
                    min,
                    head: head as u32,
                });
                let here = self.pc();
                if let Some(Inst::LoopHead { exit, .. }) = self.insts.get_mut(head) {
                    *exit = here;
                }
            }
            Task::OptionalStart { greedy } => {
                self.optionals.push((self.insts.len(), greedy));
                self.insts.push(Inst::Fork {
                    next: 0,
                    alt: 0,
                    next_guard: NO_GUARD,
                    alt_guard: NO_GUARD,
                });
            }
            Task::PatchOptional => {
                let (at, greedy) = self.optionals.pop()?;
                let here = self.pc();
                let body = at as u32 + 1;
                if let Some(inst) = self.insts.get_mut(at) {
                    *inst = if greedy {
                        Inst::Fork {
                            next: body,
                            alt: here,
                            next_guard: NO_GUARD,
                            alt_guard: NO_GUARD,
                        }
                    } else {
                        Inst::Fork {
                            next: here,
                            alt: body,
                            next_guard: NO_GUARD,
                            alt_guard: NO_GUARD,
                        }
                    };
                }
            }
            Task::LookStart { negative, reg } => {
                self.looks.push(self.insts.len());
                self.insts.push(Inst::LookStart {
                    negative,
                    reg,
                    end: 0,
                });
            }
            Task::LookEnd {
                negative,
                reg,
                cap_from,
                cap_to,
            } => {
                let start = self.looks.pop()?;
                self.insts.push(Inst::LookEnd {
                    negative,
                    reg,
                    cap_from,
                    cap_to,
                });
                let here = self.pc();
                if let Some(Inst::LookStart { end, .. }) = self.insts.get_mut(start) {
                    *end = here;
                }
            }
        }
        Some(())
    }

    fn node(&mut self, id: NodeId, back: bool, tasks: &mut Vec<Task>) -> Option<()> {
        let ast = self.ast;
        match &ast.nodes[id] {
            Node::Empty => {}
            Node::Char { .. } | Node::Class { .. } => {
                let m = self.single_unit(id)?;
                self.insts.push(Inst::Char { m, back });
            }
            Node::CodePoints { ranges } => {
                let set = u32::try_from(self.cp_sets.len()).ok()?;
                self.cp_sets.push(CpSet::new(ranges));
                self.insts.push(Inst::CodePoint { set, back });
            }
            Node::Assert(a) => self.insts.push(Inst::Assert(*a)),
            Node::Seq(items) => {
                if back {
                    for &item in items {
                        tasks.push(Task::Node(item, back));
                    }
                } else {
                    for &item in items.iter().rev() {
                        tasks.push(Task::Node(item, back));
                    }
                }
            }
            Node::Alt(items) => {
                let items = distinct_alternatives(ast, items);
                if let [only] = items.as_slice() {
                    tasks.push(Task::Node(*only, back));
                    return Some(());
                }
                let list = self.jump_lists.len();
                self.jump_lists.push(Vec::new());
                let n = items.len();
                let mut seq: Vec<Task> = Vec::with_capacity(4 * n + 1);
                for (i, &item) in items.iter().enumerate() {
                    if i + 1 < n {
                        seq.push(Task::ForkPending);
                        seq.push(Task::Node(item, back));
                        seq.push(Task::JumpPending(list));
                        seq.push(Task::PatchFork);
                    } else {
                        seq.push(Task::Node(item, back));
                    }
                }
                seq.push(Task::PatchJumps(list));
                tasks.extend(seq.into_iter().rev());
            }
            Node::Capture { index, body } => {
                let start = 2 * *index;
                let end = start + 1;
                let (first, last) = if back { (end, start) } else { (start, end) };
                tasks.push(Task::Emit(Inst::Save { reg: last }));
                tasks.push(Task::Node(*body, back));
                tasks.push(Task::Emit(Inst::Save { reg: first }));
            }
            Node::Group { body } => tasks.push(Task::Node(*body, back)),
            Node::Look {
                body,
                behind,
                negative,
                cap_from,
                cap_count,
            } => {
                let reg = self.new_reg(2)?;
                let cap_from_reg = 2 * (*cap_from + 1);
                let cap_to_reg = cap_from_reg + 2 * *cap_count;
                tasks.push(Task::LookEnd {
                    negative: *negative,
                    reg,
                    cap_from: cap_from_reg,
                    cap_to: cap_to_reg,
                });
                tasks.push(Task::Node(*body, *behind));
                tasks.push(Task::LookStart {
                    negative: *negative,
                    reg,
                });
            }
            Node::BackRef { indices, icase } => {
                for &group in indices.iter().rev() {
                    self.insts.push(Inst::BackRef {
                        group,
                        icase: *icase,
                        back,
                        unicode: ast.unicode,
                    });
                }
            }
            Node::Quant {
                min,
                max,
                greedy,
                body,
            } => {
                self.quantifier(*min, *max, *greedy, *body, back, tasks)?;
            }
        }
        Some(())
    }

    fn quantifier(
        &mut self,
        min: u32,
        max: u32,
        greedy: bool,
        body: NodeId,
        back: bool,
        tasks: &mut Vec<Task>,
    ) -> Option<()> {
        if max == 0 {
            return Some(());
        }
        let ast = self.ast;
        if let Some(m) = self.single_unit(body) {
            self.insts.push(Inst::Run {
                m,
                min,
                max,
                greedy,
                back,
                possessive: false,
                follow: NO_GUARD,
            });
            return Some(());
        }
        let can_be_empty = ast.min_match[body] == 0;
        let (cap_lo, cap_hi) = ast.caps[body];
        let has_captures = cap_lo <= cap_hi;
        if min == 0 && max == 1 && !can_be_empty {
            tasks.push(Task::PatchOptional);
            tasks.push(Task::Node(body, back));
            tasks.push(Task::OptionalStart { greedy });
            return Some(());
        }
        let needs_counter = min > 0 || max < INFINITY;
        let reg = if needs_counter {
            self.new_reg(1)?
        } else {
            NO_REG
        };
        let pos_reg = if can_be_empty {
            self.new_reg(1)?
        } else {
            NO_REG
        };
        tasks.push(Task::LoopTail { reg, pos_reg, min });
        tasks.push(Task::Node(body, back));
        if can_be_empty {
            tasks.push(Task::Emit(Inst::Save { reg: pos_reg }));
        }
        if has_captures {
            let mut clear_from = 2 * cap_lo;
            if !self.has_backrefs
                && matches!(ast.nodes.get(body), Some(Node::Capture { index, .. }) if *index == cap_lo)
            {
                clear_from += 2;
            }
            if clear_from < 2 * cap_hi + 2 {
                tasks.push(Task::Emit(Inst::Clear {
                    from: clear_from,
                    to: 2 * cap_hi + 2,
                }));
            }
        }
        tasks.push(Task::LoopHead {
            reg,
            min,
            max,
            greedy,
        });
        if needs_counter {
            tasks.push(Task::Emit(Inst::LoopInit { reg }));
        }
        Some(())
    }
}

fn add_unit(m: Unit, sets: &[CharSet], out: &mut Vec<(u16, u16)>) -> bool {
    match m {
        Unit::One(c) => out.push((c, c)),
        Unit::Two(a, b) => {
            out.push((a, a));
            out.push((b, b));
        }
        Unit::Set(id) => match sets.get(id as usize) {
            Some(set) => out.extend_from_slice(&set.ranges),
            None => return false,
        },
        Unit::Any => return false,
    }
    true
}

fn first_units(insts: &[Inst], sets: &[CharSet], cp_sets: &[CpSet]) -> Option<Vec<(u16, u16)>> {
    first_units_from(insts, sets, cp_sets, 0)
}

fn first_units_from(
    insts: &[Inst],
    sets: &[CharSet],
    cp_sets: &[CpSet],
    start: usize,
) -> Option<Vec<(u16, u16)>> {
    let mut seen = vec![false; insts.len()];
    let mut work = vec![start];
    let mut out: Vec<(u16, u16)> = Vec::new();
    while let Some(pc) = work.pop() {
        if pc >= insts.len() || seen[pc] {
            continue;
        }
        seen[pc] = true;
        match &insts[pc] {
            Inst::Char { m, back: false } => {
                if !add_unit(*m, sets, &mut out) {
                    return None;
                }
            }
            Inst::CodePoint { set, back: false } => {
                out.extend_from_slice(&cp_sets.get(*set as usize)?.first);
            }
            Inst::Run {
                m,
                min,
                back: false,
                ..
            } => {
                if !add_unit(*m, sets, &mut out) {
                    return None;
                }
                if *min == 0 {
                    work.push(pc + 1);
                }
            }
            Inst::Assert(_) | Inst::Save { .. } | Inst::Clear { .. } | Inst::LoopInit { .. } => {
                work.push(pc + 1)
            }
            Inst::Fork { next, alt, .. } => {
                work.push(*next as usize);
                work.push(*alt as usize);
            }
            Inst::Jump { to } => work.push(*to as usize),
            Inst::LoopHead { exit, .. } => {
                work.push(pc + 1);
                work.push(*exit as usize);
            }
            Inst::LoopTail { head, .. } => work.push(*head as usize),
            Inst::LookStart { end, .. } => work.push(*end as usize),
            _ => return None,
        }
    }
    let mut ranges = out;
    normalize_ranges(&mut ranges);
    if ranges == [(0, 0xFFFF)] {
        return None;
    }
    Some(ranges)
}

fn starts_at_word(insts: &[Inst], first: Option<&CharSet>) -> bool {
    let mut pc = 0;
    loop {
        match insts.get(pc) {
            Some(Inst::Save { .. } | Inst::Clear { .. }) => pc += 1,
            Some(Inst::Assert(Assertion::Boundary)) => break,
            _ => return false,
        }
    }
    first.is_some_and(|f| f.ranges.iter().all(|&(lo, hi)| (lo..=hi).all(is_word_char)))
}

fn byte_mask(ranges: &[(u16, u16)]) -> [u64; 4] {
    let mut mask = [0u64; 4];
    for &(lo, hi) in ranges {
        if hi - lo >= 0xFF {
            return [u64::MAX; 4];
        }
        let mut c = lo;
        loop {
            let b = usize::from(c & 0xFF);
            if let Some(w) = mask.get_mut(b >> 6) {
                *w |= 1u64 << (b & 63);
            }
            if c == hi {
                break;
            }
            c += 1;
        }
    }
    mask
}

fn mask_bytes(mask: &[u64; 4]) -> impl Iterator<Item = usize> + '_ {
    (0..256).filter(|&b| mask.get(b >> 6).is_some_and(|w| (w >> (b & 63)) & 1 != 0))
}

fn first_pairs(insts: &[Inst], sets: &[CharSet], cp_sets: &[CpSet]) -> Option<Pairs> {
    let mut seen = vec![false; insts.len()];
    let mut work = vec![0usize];
    let mut bits = Box::new([0u64; 1024]);
    let mut budget: usize = 1 << 22;
    while let Some(pc) = work.pop() {
        if pc >= insts.len() || seen[pc] {
            continue;
        }
        seen[pc] = true;
        let (m, run_again, then) = match &insts[pc] {
            Inst::Char { m, back: false } => (*m, false, true),
            &Inst::Run {
                m,
                min,
                max,
                back: false,
                ..
            } => {
                if min == 0 {
                    work.push(pc + 1);
                }
                (m, max >= 2, min <= 1)
            }
            Inst::Assert(_) | Inst::Save { .. } | Inst::Clear { .. } | Inst::LoopInit { .. } => {
                work.push(pc + 1);
                continue;
            }
            Inst::Fork { next, alt, .. } => {
                work.push(*next as usize);
                work.push(*alt as usize);
                continue;
            }
            Inst::Jump { to } => {
                work.push(*to as usize);
                continue;
            }
            Inst::LoopHead { exit, .. } => {
                work.push(pc + 1);
                work.push(*exit as usize);
                continue;
            }
            Inst::LoopTail { head, .. } => {
                work.push(*head as usize);
                continue;
            }
            Inst::LookStart { end, .. } => {
                work.push(*end as usize);
                continue;
            }
            _ => return None,
        };
        let mut lead = Vec::new();
        if !add_unit(m, sets, &mut lead) {
            return None;
        }
        let mut next = Vec::new();
        if run_again && !add_unit(m, sets, &mut next) {
            return None;
        }
        let second = if then {
            match first_units_from(insts, sets, cp_sets, pc + 1) {
                Some(follow) => {
                    next.extend(follow);
                    byte_mask(&next)
                }
                None => [u64::MAX; 4],
            }
        } else {
            byte_mask(&next)
        };
        let first = byte_mask(&lead);
        for a in mask_bytes(&first) {
            for b in mask_bytes(&second) {
                budget = budget.checked_sub(1)?;
                let i = (a << 8) | b;
                if let Some(w) = bits.get_mut(i >> 6) {
                    *w |= 1u64 << (i & 63);
                }
            }
        }
    }
    let set: u32 = bits.iter().map(|w| w.count_ones()).sum();
    (set <= 1 << 14).then_some(Pairs { bits })
}

fn mark_possessive(insts: &mut [Inst], sets: &[CharSet], cp_sets: &[CpSet], sure: &[bool]) {
    let mut stamp = vec![0u32; insts.len()];
    let mut work = Vec::new();
    let mut budget: usize = 1 << 17;
    for pc in 0..insts.len() {
        let Some(&Inst::Run {
            m,
            min,
            max,
            greedy: true,
            back: false,
            ..
        }) = insts.get(pc)
        else {
            continue;
        };
        if min >= max {
            continue;
        }
        if sure.get(pc + 1).copied().unwrap_or(false) {
            if let Some(Inst::Run { possessive, .. }) = insts.get_mut(pc) {
                *possessive = true;
            }
            continue;
        }
        let generation = pc as u32 + 1;
        let Some(follow) = follow_units(
            insts,
            sets,
            cp_sets,
            pc + 1,
            generation,
            &mut stamp,
            &mut work,
            &mut budget,
        ) else {
            continue;
        };
        if !unit_overlaps(m, sets, &follow)
            && let Some(Inst::Run { possessive, .. }) = insts.get_mut(pc)
        {
            *possessive = true;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn follow_units(
    insts: &[Inst],
    sets: &[CharSet],
    cp_sets: &[CpSet],
    from: usize,
    generation: u32,
    stamp: &mut [u32],
    work: &mut Vec<usize>,
    budget: &mut usize,
) -> Option<Vec<(u16, u16)>> {
    work.clear();
    work.push(from);
    let mut out: Vec<(u16, u16)> = Vec::new();
    while let Some(pc) = work.pop() {
        let seen = stamp.get_mut(pc)?;
        if *seen == generation {
            continue;
        }
        *seen = generation;
        *budget = budget.checked_sub(1)?;
        match insts.get(pc)? {
            Inst::Char { m, back: false } => push_unit(*m, sets, &mut out)?,
            Inst::CodePoint { set, back: false } => {
                out.extend_from_slice(&cp_sets.get(*set as usize)?.first)
            }
            Inst::Run {
                m,
                min,
                back: false,
                ..
            } => {
                push_unit(*m, sets, &mut out)?;
                if *min == 0 {
                    work.push(pc + 1);
                }
            }
            Inst::Assert(Assertion::EndOfInput) => {}
            Inst::Assert(Assertion::EndOfLine) => {
                out.extend_from_slice(LINE_TERMINATOR_RANGES);
                work.push(pc + 1);
            }
            Inst::Assert(_) | Inst::Save { .. } | Inst::Clear { .. } | Inst::LoopInit { .. } => {
                work.push(pc + 1)
            }
            Inst::Fork { next, alt, .. } => {
                work.push(*next as usize);
                work.push(*alt as usize);
            }
            Inst::Jump { to } => work.push(*to as usize),
            Inst::LoopHead { exit, .. } => {
                work.push(pc + 1);
                work.push(*exit as usize);
            }
            _ => return None,
        }
    }
    normalize_ranges(&mut out);
    Some(out)
}

fn add_guards(
    insts: &mut [Inst],
    sets: &[CharSet],
    cp_sets: &[CpSet],
    sure: &[bool],
) -> Vec<Guard> {
    let mut guards = Vec::new();
    let mut never = NO_GUARD;
    let mut stamp = vec![0u32; insts.len()];
    let mut work = Vec::new();
    let mut generation = 0u32;
    let mut budget: usize = 1 << 17;
    let mut guard = |from: u32, budget: &mut usize, insts: &[Inst], guards: &mut Vec<Guard>| {
        generation = generation.wrapping_add(1);
        match guard_from(
            insts,
            sets,
            cp_sets,
            from as usize,
            generation,
            &mut stamp,
            &mut work,
            budget,
        ) {
            Some(g) => {
                guards.push(g);
                (guards.len() - 1) as u32
            }
            None => NO_GUARD,
        }
    };
    for pc in 0..insts.len() {
        match insts.get(pc) {
            Some(&Inst::Fork { next, alt, .. }) => {
                let ng = guard(next, &mut budget, insts, &mut guards);
                let ag = if ng == NO_GUARD && sure.get(next as usize).copied().unwrap_or(false) {
                    if never == NO_GUARD {
                        guards.push(Guard {
                            first: CharSet::new(Vec::new()),
                            at_end: false,
                        });
                        never = (guards.len() - 1) as u32;
                    }
                    never
                } else {
                    guard(alt, &mut budget, insts, &mut guards)
                };
                if let Some(Inst::Fork {
                    next_guard,
                    alt_guard,
                    ..
                }) = insts.get_mut(pc)
                {
                    *next_guard = ng;
                    *alt_guard = ag;
                }
            }
            Some(&Inst::Run {
                min,
                max,
                back: false,
                possessive: false,
                ..
            }) if min < max => {
                let fg = guard(pc as u32 + 1, &mut budget, insts, &mut guards);
                if let Some(Inst::Run { follow, .. }) = insts.get_mut(pc) {
                    *follow = fg;
                }
            }
            Some(&Inst::LoopHead { exit, .. }) => {
                let bg = guard(pc as u32 + 1, &mut budget, insts, &mut guards);
                let eg = guard(exit, &mut budget, insts, &mut guards);
                if let Some(Inst::LoopHead {
                    body_guard,
                    exit_guard,
                    ..
                }) = insts.get_mut(pc)
                {
                    *body_guard = bg;
                    *exit_guard = eg;
                }
            }
            _ => {}
        }
    }
    guards
}

#[allow(clippy::too_many_arguments)]
fn guard_from(
    insts: &[Inst],
    sets: &[CharSet],
    cp_sets: &[CpSet],
    from: usize,
    generation: u32,
    stamp: &mut [u32],
    work: &mut Vec<usize>,
    budget: &mut usize,
) -> Option<Guard> {
    work.clear();
    work.push(from);
    let mut out: Vec<(u16, u16)> = Vec::new();
    let mut at_end = false;
    while let Some(pc) = work.pop() {
        let seen = stamp.get_mut(pc)?;
        if *seen == generation {
            continue;
        }
        *seen = generation;
        *budget = budget.checked_sub(1)?;
        match insts.get(pc)? {
            Inst::Char { m, back: false } => push_unit(*m, sets, &mut out)?,
            Inst::CodePoint { set, back: false } => {
                out.extend_from_slice(&cp_sets.get(*set as usize)?.first)
            }
            Inst::Run {
                m,
                min,
                back: false,
                ..
            } => {
                push_unit(*m, sets, &mut out)?;
                if *min == 0 {
                    work.push(pc + 1);
                }
            }
            Inst::Assert(Assertion::EndOfInput) => at_end = true,
            Inst::Assert(_) | Inst::Save { .. } | Inst::Clear { .. } | Inst::LoopInit { .. } => {
                work.push(pc + 1)
            }
            Inst::Fork { next, alt, .. } => {
                work.push(*next as usize);
                work.push(*alt as usize);
            }
            Inst::Jump { to } => work.push(*to as usize),
            Inst::LoopHead { exit, .. } => {
                work.push(pc + 1);
                work.push(*exit as usize);
            }
            Inst::LookStart { end, .. } => work.push(*end as usize),
            _ => return None,
        }
    }
    normalize_ranges(&mut out);
    if at_end && out == [(0, 0xFFFF)] {
        return None;
    }
    Some(Guard {
        first: CharSet::new(out),
        at_end,
    })
}

fn push_unit(m: Unit, sets: &[CharSet], out: &mut Vec<(u16, u16)>) -> Option<()> {
    match m {
        Unit::One(c) => out.push((c, c)),
        Unit::Two(a, b) => {
            out.push((a, a));
            out.push((b, b));
        }
        Unit::Set(id) => out.extend_from_slice(&sets.get(id as usize)?.ranges),
        Unit::Any => out.push((0, 0xFFFF)),
    }
    Some(())
}

fn unit_overlaps(m: Unit, sets: &[CharSet], ranges: &[(u16, u16)]) -> bool {
    let has = |x: u16| {
        let i = ranges.partition_point(|&(_, hi)| hi < x);
        ranges.get(i).is_some_and(|&(lo, _)| lo <= x)
    };
    match m {
        Unit::One(a) => has(a),
        Unit::Two(a, b) => has(a) || has(b),
        Unit::Any => !ranges.is_empty(),
        Unit::Set(id) => {
            let Some(set) = sets.get(id as usize) else {
                return true;
            };
            let (mut i, mut j) = (0, 0);
            while let (Some(&(a_lo, a_hi)), Some(&(b_lo, b_hi))) =
                (set.ranges.get(i), ranges.get(j))
            {
                if a_hi < b_lo {
                    i += 1;
                } else if b_hi < a_lo {
                    j += 1;
                } else {
                    return true;
                }
            }
            false
        }
    }
}

fn infallible(insts: &[Inst]) -> Vec<bool> {
    let n = insts.len();
    let mut sure = vec![false; n];
    let at = |sure: &[bool], pc: u32| sure.get(pc as usize).copied().unwrap_or(false);
    for _ in 0..8 {
        let mut changed = false;
        for pc in (0..n).rev() {
            if sure.get(pc).copied().unwrap_or(true) {
                continue;
            }
            let next = pc as u32 + 1;
            let yes = match insts.get(pc) {
                Some(Inst::Match) => true,
                Some(Inst::Save { .. } | Inst::Clear { .. } | Inst::LoopInit { .. }) => {
                    at(&sure, next)
                }
                Some(&Inst::Jump { to }) => at(&sure, to),
                Some(&Inst::Run { min: 0, .. }) => at(&sure, next),
                Some(&Inst::Fork { next, alt, .. }) => at(&sure, next) || at(&sure, alt),
                Some(&Inst::LoopHead { min: 0, exit, .. }) => at(&sure, exit),
                Some(&Inst::LoopTail {
                    pos_reg: NO_REG,
                    head,
                    ..
                }) => match insts.get(head as usize) {
                    Some(&Inst::LoopHead { min, exit, .. }) => min <= 1 && at(&sure, exit),
                    _ => false,
                },
                _ => false,
            };
            if yes {
                if let Some(slot) = sure.get_mut(pc) {
                    *slot = true;
                }
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    sure
}

fn is_one_pass(insts: &[Inst], sets: &[CharSet], guards: &[Guard], sure: &[bool]) -> bool {
    let guard = |g: u32| guards.get(g as usize);
    insts.iter().all(|inst| match *inst {
        Inst::Char { back: false, .. }
        | Inst::Assert(_)
        | Inst::Save { .. }
        | Inst::Clear { .. }
        | Inst::Jump { .. }
        | Inst::Match => true,
        Inst::Run {
            min,
            max,
            greedy,
            back: false,
            possessive,
            ..
        } => min == max || (greedy && possessive),
        Inst::Fork {
            next,
            next_guard,
            alt_guard,
            ..
        } => match (guard(next_guard), guard(alt_guard)) {
            (_, Some(a)) if a.is_never() => true,
            (Some(n), Some(a)) if n.excludes(a) => true,
            (Some(n), _) => sure_once_allowed(insts, sets, sure, next, n),
            _ => false,
        },
        Inst::LoopInit { .. } => true,
        Inst::LoopTail { reg, pos_reg, .. } => reg == NO_REG || pos_reg == NO_REG,
        Inst::LoopHead {
            min,
            max,
            exit,
            body_guard,
            exit_guard,
            ..
        } => {
            (min == max && max < INFINITY)
                || matches!((guard(body_guard), guard(exit_guard)), (Some(b), Some(e)) if b.excludes(e))
                || sure.get(exit as usize).copied().unwrap_or(false)
        }
        _ => false,
    })
}

fn sure_once_allowed(
    insts: &[Inst],
    sets: &[CharSet],
    sure: &[bool],
    from: u32,
    g: &Guard,
) -> bool {
    if g.at_end {
        return false;
    }
    let mut pc = from as usize;
    for _ in 0..insts.len() {
        match insts.get(pc) {
            Some(Inst::Save { .. } | Inst::Clear { .. }) => pc += 1,
            Some(&Inst::Jump { to }) if to as usize > pc => pc = to as usize,
            Some(&Inst::Char { m, back: false }) => {
                let takes_all = match m {
                    Unit::Any => true,
                    Unit::One(a) => ranges_cover(&[(a, a)], &g.first.ranges),
                    Unit::Two(a, b) => {
                        let mut pair = vec![(a, a), (b, b)];
                        normalize_ranges(&mut pair);
                        ranges_cover(&pair, &g.first.ranges)
                    }
                    Unit::Set(id) => sets
                        .get(id as usize)
                        .is_some_and(|set| ranges_cover(&set.ranges, &g.first.ranges)),
                };
                return takes_all && sure.get(pc + 1).copied().unwrap_or(false);
            }
            _ => return false,
        }
    }
    false
}

fn distinct_alternatives(ast: &Ast, items: &[NodeId]) -> Vec<NodeId> {
    let no_groups = |id: NodeId| ast.caps.get(id).is_some_and(|&(lo, hi)| lo > hi);
    let mut kept: Vec<NodeId> = Vec::with_capacity(items.len());
    for (i, &item) in items.iter().enumerate() {
        let repeated = i < 16
            && no_groups(item)
            && kept
                .iter()
                .any(|&k| no_groups(k) && same_tree(ast, k, item));
        if !repeated {
            kept.push(item);
        }
    }
    kept
}

fn same_tree(ast: &Ast, a: NodeId, b: NodeId) -> bool {
    let mut work = vec![(a, b)];
    let mut budget = 256u32;
    while let Some((x, y)) = work.pop() {
        let Some(left) = budget.checked_sub(1) else {
            return false;
        };
        budget = left;
        let (Some(nx), Some(ny)) = (ast.nodes.get(x), ast.nodes.get(y)) else {
            return false;
        };
        let same = match (nx, ny) {
            (Node::Empty, Node::Empty) => true,
            (Node::Char { c, icase }, Node::Char { c: c2, icase: i2 }) => c == c2 && icase == i2,
            (
                Node::Class {
                    ranges,
                    negated,
                    icase,
                },
                Node::Class {
                    ranges: r2,
                    negated: n2,
                    icase: i2,
                },
            ) => ranges == r2 && negated == n2 && icase == i2,
            (Node::CodePoints { ranges }, Node::CodePoints { ranges: r2 }) => ranges == r2,
            (Node::Assert(p), Node::Assert(q)) => p == q,
            (Node::Seq(xs), Node::Seq(ys)) | (Node::Alt(xs), Node::Alt(ys))
                if xs.len() == ys.len() =>
            {
                work.extend(xs.iter().copied().zip(ys.iter().copied()));
                true
            }
            (Node::Group { body }, Node::Group { body: b2 }) => {
                work.push((*body, *b2));
                true
            }
            (
                Node::Quant {
                    min,
                    max,
                    greedy,
                    body,
                },
                Node::Quant {
                    min: m2,
                    max: x2,
                    greedy: g2,
                    body: b2,
                },
            ) if min == m2 && max == x2 && greedy == g2 => {
                work.push((*body, *b2));
                true
            }
            (
                Node::BackRef { indices, icase },
                Node::BackRef {
                    indices: j2,
                    icase: i2,
                },
            ) => indices == j2 && icase == i2,
            (
                Node::Look {
                    body,
                    behind,
                    negative,
                    cap_count: 0,
                    ..
                },
                Node::Look {
                    body: b2,
                    behind: h2,
                    negative: n2,
                    cap_count: 0,
                    ..
                },
            ) if behind == h2 && negative == n2 => {
                work.push((*body, *b2));
                true
            }
            _ => false,
        };
        if !same {
            return false;
        }
    }
    true
}

fn is_anchored(insts: &[Inst]) -> bool {
    let mut seen = vec![false; insts.len()];
    let mut work = vec![0usize];
    while let Some(pc) = work.pop() {
        if pc >= insts.len() {
            return false;
        }
        if seen[pc] {
            continue;
        }
        seen[pc] = true;
        match &insts[pc] {
            Inst::Assert(Assertion::StartOfInput) => {}
            Inst::Assert(_) | Inst::Save { .. } | Inst::Clear { .. } | Inst::LoopInit { .. } => {
                work.push(pc + 1)
            }
            Inst::Fork { next, alt, .. } => {
                work.push(*next as usize);
                work.push(*alt as usize);
            }
            Inst::Jump { to } => work.push(*to as usize),
            Inst::LoopHead { exit, .. } => {
                work.push(pc + 1);
                work.push(*exit as usize);
            }
            Inst::LoopTail { head, .. } => work.push(*head as usize),
            _ => return false,
        }
    }
    true
}
