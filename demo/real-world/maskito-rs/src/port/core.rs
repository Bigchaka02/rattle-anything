use std::rc::Rc;

use super::err::JsResult;
use super::jstr::{self, S};
use super::rx::{self, Rx};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    pub value: S,
    pub selection: (i64, i64),
}

impl State {
    pub fn new(value: S, from: i64, to: i64) -> Self {
        Self {
            value,
            selection: (from, to),
        }
    }
}

#[derive(Clone, Debug)]
pub struct PreState {
    pub element_state: State,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Validation,
}

pub type Pre = Box<dyn Fn(PreState, Action) -> JsResult<PreState>>;
pub type Post = Box<dyn Fn(State, &State) -> JsResult<State>>;

#[derive(Clone)]
pub enum Item {
    Fixed(S),
    Re(Rx),
}

#[derive(Clone)]
pub enum Expr {
    Re(Rx),
    Pattern(Rc<Vec<Item>>),
}

pub type MaskFn = Box<dyn Fn(&State) -> JsResult<Expr>>;

pub enum Mask {
    Expr(Expr),
    Fn(MaskFn),
}

pub struct Options {
    pub mask: Mask,
    pub preprocessors: Vec<Pre>,
    pub postprocessors: Vec<Post>,
}

impl Options {
    pub fn with_mask(mask: Mask) -> Self {
        Self {
            mask,
            preprocessors: Vec::new(),
            postprocessors: Vec::new(),
        }
    }
}

pub fn identity_post() -> Post {
    Box::new(|state, _| Ok(state))
}

pub fn identity_pre() -> Pre {
    Box::new(|state, _| Ok(state))
}

pub fn transform(initial: &State, options: &Options) -> JsResult<State> {
    let mut pre = PreState {
        element_state: initial.clone(),
    };
    for p in &options.preprocessors {
        pre = p(pre, Action::Validation)?;
    }
    let mut state = mask_model(&pre.element_state, &options.mask)?;
    for p in &options.postprocessors {
        state = p(state, initial)?;
    }
    Ok(state)
}

pub fn transform_value(value: &[u16], options: &Options) -> JsResult<S> {
    Ok(transform(&State::new(value.to_vec(), 0, 0), options)?.value)
}

fn mask_model(state: &State, mask: &Mask) -> JsResult<State> {
    let expression = match mask {
        Mask::Expr(e) => e.clone(),
        Mask::Fn(f) => f(state)?,
    };
    calibrate_value_by_mask(state, &expression)
}

pub fn calibrate_value_by_mask(state: &State, mask: &Expr) -> JsResult<State> {
    if validate_value_with_mask(&state.value, mask)? {
        return Ok(state.clone());
    }
    Ok(match mask {
        Expr::Pattern(items) => {
            let guessed = guess_valid_value_by_pattern(state, items)?;
            State {
                selection: guessed.selection,
                value: jstr::slice(&guessed.value, 0, items.len() as i64),
            }
        }
        Expr::Re(re) => guess_valid_value_by_reg_exp(state, re)?,
    })
}

fn item_at(items: &[Item], i: usize) -> Option<&Item> {
    items
        .get(i)
        .filter(|item| !matches!(item, Item::Fixed(s) if s.is_empty()))
}

fn char_matches(c: &[u16], re: &Rx) -> JsResult<bool> {
    rx::matches(c, re)
}

pub fn validate_value_with_mask(value: &[u16], mask: &Expr) -> JsResult<bool> {
    match mask {
        Expr::Pattern(items) => validate_pattern(value, items),
        Expr::Re(re) => rx::test(re, value),
    }
}

fn validate_pattern(value: &[u16], items: &[Item]) -> JsResult<bool> {
    if value.len() != items.len() {
        return Ok(false);
    }
    for (i, c) in jstr::code_points(value).into_iter().enumerate() {
        let ok = match item_at(items, i) {
            Some(Item::Fixed(f)) => c == f.as_slice(),
            Some(Item::Re(re)) => char_matches(c, re)?,
            None => false,
        };
        if !ok {
            return Ok(false);
        }
    }
    Ok(true)
}

fn push_leading_fixed_characters(items: &[Item], validated: &mut S, new_char: &[u16]) {
    for i in validated.len()..items.len() {
        match item_at(items, i) {
            Some(Item::Fixed(c)) if c.as_slice() != new_char => validated.extend_from_slice(c),
            None if !new_char.is_empty() => {}
            _ => return,
        }
    }
}

fn guess_valid_value_by_pattern(state: &State, items: &[Item]) -> JsResult<State> {
    let mut masked_from: Option<i64> = None;
    let mut masked_to: Option<i64> = None;
    let mut validated: S = Vec::new();
    for (char_index, c) in jstr::code_points(&state.value).into_iter().enumerate() {
        let char_index = char_index as i64;
        let before = validated.len();
        push_leading_fixed_characters(items, &mut validated, c);
        let new_len = validated.len();
        if masked_from.is_none() && char_index >= state.selection.0 {
            masked_from = Some(new_len as i64);
        }
        if masked_to.is_none() && char_index >= state.selection.1 {
            masked_to = Some(new_len as i64);
        }
        match item_at(items, new_len) {
            Some(Item::Fixed(f)) => validated.extend_from_slice(f),
            None => {}
            Some(Item::Re(re)) => {
                if char_matches(c, re)? {
                    validated.extend_from_slice(c);
                } else if !validated[before..].starts_with(c) {
                    validated.truncate(before);
                }
            }
        }
    }
    let len = validated.len();
    push_leading_fixed_characters(items, &mut validated, &[]);
    if !validate_pattern(&validated, items)? {
        validated.truncate(len);
    }
    let len = len as i64;
    Ok(State {
        value: validated,
        selection: (masked_from.unwrap_or(len), masked_to.unwrap_or(len)),
    })
}

fn guess_valid_value_by_reg_exp(state: &State, re: &Rx) -> JsResult<State> {
    let (from, to) = state.selection;
    let mut new_from = from;
    let mut new_to = to;
    let mut validated: S = Vec::new();
    for (i, c) in jstr::code_points(&state.value).into_iter().enumerate() {
        let i = i as i64;
        let before = validated.len();
        if from == i {
            new_from = before as i64;
        }
        if to == i {
            new_to = before as i64;
        }
        validated.extend_from_slice(c);
        if !rx::matches(&validated, re)? {
            validated.truncate(before);
        }
    }
    let len = validated.len() as i64;
    Ok(State {
        selection: (new_from.min(len), new_to.min(len)),
        value: validated,
    })
}
