use super::parser::{Assertion, Ast, INFINITY, Node, NodeId};
use super::unicode::{LINE_TERMINATOR_RANGES, case_table, negate_ranges, normalize_ranges};

pub(super) const UNSET: u32 = u32::MAX;

pub(super) const NO_REG: u32 = u32::MAX;

pub(super) const NO_GUARD: u32 = u32::MAX;

pub(super) const ONE_PASS_REGS: u32 = 32;

#[derive(Clone, Debug)]
pub(super) struct Guard {
    first: CharSet,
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
    },
    BackRef {
        group: u32,
        icase: bool,
        back: bool,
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
    pub(super) reg_count: usize,
    pub(super) capture_count: usize,
    pub(super) first: Option<CharSet>,
    pub(super) anchored: bool,
    pub(super) simple: Option<Vec<Step>>,
    pub(super) guards: Vec<Guard>,
    pub(super) one_pass: bool,
    pub(super) min_len: usize,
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
    mark_possessive(&mut c.insts, &c.sets, &sure);
    let guards = add_guards(&mut c.insts, &c.sets, &sure);
    let first = first_units(&c.insts, &c.sets).map(CharSet::new);
    let anchored = is_anchored(&c.insts);
    let simple = simple_steps(&c.insts);
    let one_pass = simple.is_none()
        && c.reg_count <= ONE_PASS_REGS
        && is_one_pass(&c.insts, &c.sets, &guards, &sure);
    Some(Program {
        insts: c.insts,
        sets: c.sets,
        reg_count: c.reg_count as usize,
        capture_count,
        first,
        anchored,
        simple,
        guards,
        one_pass,
        min_len: ast.min_match.get(ast.root).map_or(0, |&n| n as usize),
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

fn first_units(insts: &[Inst], sets: &[CharSet]) -> Option<Vec<(u16, u16)>> {
    let mut seen = vec![false; insts.len()];
    let mut work = vec![0usize];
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

fn mark_possessive(insts: &mut [Inst], sets: &[CharSet], sure: &[bool]) {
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

fn follow_units(
    insts: &[Inst],
    sets: &[CharSet],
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

fn add_guards(insts: &mut [Inst], sets: &[CharSet], sure: &[bool]) -> Vec<Guard> {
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

fn guard_from(
    insts: &[Inst],
    sets: &[CharSet],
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
