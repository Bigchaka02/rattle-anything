use std::ffi::{CStr, CString, c_char};

use serde_json::{Value, json};

pub mod port;

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

pub mod wire;

fn arg<T: serde::de::DeserializeOwned>(args: &[Value], i: usize) -> Result<T, String> {
    serde_json::from_value(args.get(i).cloned().unwrap_or(Value::Null))
        .map_err(|e| format!("argument {i}: {e}"))
}

#[allow(dead_code)]
fn num(args: &[Value], i: usize) -> Result<f64, String> {
    match args.get(i) {
        Some(Value::Object(o)) => match o.get("$num").and_then(Value::as_str) {
            Some("NaN") => Ok(f64::NAN),
            Some("Infinity") => Ok(f64::INFINITY),
            Some("-Infinity") => Ok(f64::NEG_INFINITY),
            Some("-0") => Ok(-0.0),
            _ => Err(format!("argument {i}: not a number")),
        },
        _ => arg(args, i),
    }
}

#[allow(dead_code)]
fn num_vec(args: &[Value], i: usize) -> Result<Vec<f64>, String> {
    match args.get(i) {
        Some(Value::Array(items)) => (0..items.len()).map(|j| num(items, j)).collect(),
        _ => arg(args, i),
    }
}

#[allow(dead_code)]
fn opt_num(args: &[Value], i: usize) -> Result<Option<f64>, String> {
    match args.get(i) {
        None | Some(Value::Null) => Ok(None),
        Some(_) => num(args, i).map(Some),
    }
}

#[allow(dead_code)]
fn out_num(x: f64) -> Value {
    if x.is_nan() {
        json!({"$num": "NaN"})
    } else if x.is_infinite() {
        json!({"$num": if x > 0.0 { "Infinity" } else { "-Infinity" }})
    } else if x == 0.0 && x.is_sign_negative() {
        json!({"$num": "-0"})
    } else {
        json!(x)
    }
}

fn dispatch(name: &str, args: &[Value]) -> Result<Value, String> {
    match name {
        "Slugify" => {
            let out = port::slugify(arg(args, 0)?, arg(args, 1)?)?;
            Ok(serde_json::to_value(out).map_err(|e| e.to_string())?)
        }
        "WordFreq" => {
            let out = port::word_freq(arg(args, 0)?)?;
            Ok(serde_json::to_value(out).map_err(|e| e.to_string())?)
        }
        "ParsePort" => {
            let out = port::parse_port(arg(args, 0)?)?;
            Ok(serde_json::to_value(out).map_err(|e| e.to_string())?)
        }
        "Mean" => {
            let out = port::mean(num_vec(args, 0)?)?;
            Ok(out_num(out))
        }
        "Midpoint" => {
            let out = port::midpoint(arg(args, 0)?, arg(args, 1)?)?;
            Ok(serde_json::to_value(out).map_err(|e| e.to_string())?)
        }
        "Initials" => {
            let out = port::initials(arg(args, 0)?)?;
            Ok(serde_json::to_value(out).map_err(|e| e.to_string())?)
        }
        "SplitPair" => {
            let out = port::split_pair(arg(args, 0)?, arg(args, 1)?)?;
            Ok(serde_json::to_value(out).map_err(|e| e.to_string())?)
        }
        _ => Err(format!("no function `{name}`")),
    }
}

pub fn call_json(name: &str, args: &str) -> String {
    let result = std::panic::catch_unwind(|| {
        let args: Vec<Value> = serde_json::from_str(args).map_err(|e| e.to_string())?;
        dispatch(name, &args)
    });
    match result {
        Ok(Ok(value)) => json!({"ok": value}),
        Ok(Err(message)) => json!({"error": message}),
        Err(panic) => {
            let message = panic
                .downcast_ref::<&str>()
                .map(ToString::to_string)
                .or_else(|| panic.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "panic".into());
            json!({"panic": message})
        }
    }
    .to_string()
}

/// # Safety
///
/// `name` and `args` must be NUL-terminated strings, valid for the call.
// SAFETY: exported unmangled under a name only rattle-anything defines.
#[unsafe(no_mangle)]
// SAFETY: callers uphold the contract under `# Safety`.
pub unsafe extern "C" fn rattle_anything_call(
    name: *const c_char,
    args: *const c_char,
) -> *mut c_char {
    let text = |ptr: *const c_char| -> String {
        if ptr.is_null() {
            return String::new();
        }
        // SAFETY: the caller passes NUL-terminated strings that live for the call (see above).
        unsafe { CStr::from_ptr(ptr) }
            .to_string_lossy()
            .into_owned()
    };
    let answer = call_json(&text(name), &text(args));
    CString::new(answer).map_or(std::ptr::null_mut(), CString::into_raw)
}

/// # Safety
///
/// `ptr` must come from `rattle_anything_call` and not be freed before; NULL is ignored.
// SAFETY: exported unmangled under a name only rattle-anything defines.
#[unsafe(no_mangle)]
// SAFETY: callers uphold the contract under `# Safety`.
pub unsafe extern "C" fn rattle_anything_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        // SAFETY: `ptr` was made by `CString::into_raw` in `rattle_anything_call` (see above).
        drop(unsafe { CString::from_raw(ptr) });
    }
}

#[allow(dead_code)]
fn run<T>(f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|panic| {
        let text = panic
            .downcast_ref::<&str>()
            .map(ToString::to_string)
            .or_else(|| panic.downcast_ref::<String>().cloned())
            .unwrap_or_default();
        Err(format!("Rust panic: {text}"))
    })
}

/// # Safety
///
/// `ptr` points at `len` readable bytes, or `len` is 0.
#[allow(dead_code)]
// SAFETY: unsafe to call; callers uphold the contract above.
unsafe fn go_str(ptr: *const u8, len: usize) -> String {
    if len == 0 {
        return String::new();
    }
    // SAFETY: the caller passes a Go string's bytes and its length (see above).
    String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(ptr, len) }).into_owned()
}

/// # Safety
///
/// `err` is a valid pointer to write to.
#[allow(dead_code)]
// SAFETY: unsafe to call; callers uphold the contract above.
unsafe fn fail(err: *mut *mut c_char, message: String) -> i32 {
    let message = CString::new(message.replace('\0', " ")).unwrap_or_default();
    // SAFETY: `err` is a valid out-pointer (see above).
    unsafe { *err = message.into_raw() };
    1
}

/// # Safety
///
/// Called by the generated Go wrapper with valid pointers.
// SAFETY: exported unmangled under a name only rattle-anything defines.
#[unsafe(no_mangle)]
// SAFETY: callers uphold the contract under `# Safety`.
pub unsafe extern "C" fn rattle_anything_t_Slugify(
    s_ptr: *const u8,
    s_len: usize,
    max: i64,
    out: *mut u8,
    out_cap: usize,
    out_len: *mut usize,
    err: *mut *mut c_char,
) -> i32 {
    // SAFETY: Go passes the string's bytes and length.
    let s = unsafe { go_str(s_ptr, s_len) };
    match run(|| port::slugify(s, max)) {
        Ok(value) => {
            let bytes = value.as_bytes();
            // SAFETY: Go passes a buffer of `out_cap` bytes and a valid `out_len`.
            unsafe {
                *out_len = bytes.len();
                if bytes.len() > out_cap {
                    return 2;
                }
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, bytes.len());
            }
            0
        }
        // SAFETY: Go passes a valid `err`.
        Err(message) => unsafe { fail(err, message) },
    }
}

/// # Safety
///
/// Called by the generated Go wrapper with valid pointers.
// SAFETY: exported unmangled under a name only rattle-anything defines.
#[unsafe(no_mangle)]
// SAFETY: callers uphold the contract under `# Safety`.
pub unsafe extern "C" fn rattle_anything_t_ParsePort(
    s_ptr: *const u8,
    s_len: usize,
    out: *mut i64,
    err: *mut *mut c_char,
) -> i32 {
    // SAFETY: Go passes the string's bytes and length.
    let s = unsafe { go_str(s_ptr, s_len) };
    match run(|| port::parse_port(s)) {
        Ok(value) => {
            // SAFETY: Go passes a valid `out`.
            unsafe { *out = value };
            0
        }
        // SAFETY: Go passes a valid `err`.
        Err(message) => unsafe { fail(err, message) },
    }
}

/// # Safety
///
/// Called by the generated Go wrapper with valid pointers.
// SAFETY: exported unmangled under a name only rattle-anything defines.
#[unsafe(no_mangle)]
// SAFETY: callers uphold the contract under `# Safety`.
pub unsafe extern "C" fn rattle_anything_t_Initials(
    name_ptr: *const u8,
    name_len: usize,
    out: *mut u8,
    out_cap: usize,
    out_len: *mut usize,
    err: *mut *mut c_char,
) -> i32 {
    // SAFETY: Go passes the string's bytes and length.
    let name = unsafe { go_str(name_ptr, name_len) };
    match run(|| port::initials(name)) {
        Ok(value) => {
            let bytes = value.as_bytes();
            // SAFETY: Go passes a buffer of `out_cap` bytes and a valid `out_len`.
            unsafe {
                *out_len = bytes.len();
                if bytes.len() > out_cap {
                    return 2;
                }
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, bytes.len());
            }
            0
        }
        // SAFETY: Go passes a valid `err`.
        Err(message) => unsafe { fail(err, message) },
    }
}

static S_WORDFREQ_OUT: wire::Schema = wire::Schema::Map(&wire::Schema::I64);

/// # Safety
///
/// Called by the generated Go wrapper with valid pointers.
// SAFETY: exported unmangled under a name only rattle-anything defines.
#[unsafe(no_mangle)]
// SAFETY: callers uphold the contract under `# Safety`.
pub unsafe extern "C" fn rattle_anything_w_WordFreq(
    in_ptr: *const u8,
    in_len: usize,
    out: *mut u8,
    out_cap: usize,
    out_len: *mut usize,
    err: *mut *mut c_char,
) -> i32 {
    let input: &[u8] = if in_len == 0 {
        &[]
    } else {
        // SAFETY: Go passes its buffer and length.
        unsafe { std::slice::from_raw_parts(in_ptr, in_len) }
    };
    let result = run(|| {
        let r = &mut wire::Reader::new(input);
        let text: String = r.string()?;
        let w = &mut wire::Writer::default();
        let out = &port::word_freq(text)?;
        wire::write_value(w, out, &S_WORDFREQ_OUT)?;
        Ok(std::mem::take(&mut w.0))
    });
    match result {
        Ok(bytes) => {
            // SAFETY: Go passes a buffer of `out_cap` bytes and a valid `out_len`.
            unsafe {
                *out_len = bytes.len();
                if bytes.len() > out_cap {
                    return 2;
                }
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, bytes.len());
            }
            0
        }
        // SAFETY: Go passes a valid `err`.
        Err(message) => unsafe { fail(err, message) },
    }
}

/// # Safety
///
/// Called by the generated Go wrapper with valid pointers.
// SAFETY: exported unmangled under a name only rattle-anything defines.
#[unsafe(no_mangle)]
// SAFETY: callers uphold the contract under `# Safety`.
pub unsafe extern "C" fn rattle_anything_w_Mean(
    in_ptr: *const u8,
    in_len: usize,
    out: *mut u8,
    out_cap: usize,
    out_len: *mut usize,
    err: *mut *mut c_char,
) -> i32 {
    let input: &[u8] = if in_len == 0 {
        &[]
    } else {
        // SAFETY: Go passes its buffer and length.
        unsafe { std::slice::from_raw_parts(in_ptr, in_len) }
    };
    let result = run(|| {
        let r = &mut wire::Reader::new(input);
        let xs: Vec<f64> = r.list(|r| r.f64())?;
        let w = &mut wire::Writer::default();
        let out = &port::mean(xs)?;
        w.f64(*out);
        Ok(std::mem::take(&mut w.0))
    });
    match result {
        Ok(bytes) => {
            // SAFETY: Go passes a buffer of `out_cap` bytes and a valid `out_len`.
            unsafe {
                *out_len = bytes.len();
                if bytes.len() > out_cap {
                    return 2;
                }
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, bytes.len());
            }
            0
        }
        // SAFETY: Go passes a valid `err`.
        Err(message) => unsafe { fail(err, message) },
    }
}
static S_MIDPOINT_0: wire::Schema =
    wire::Schema::Struct(&[("x", wire::Schema::F64), ("y", wire::Schema::F64)]);
static S_MIDPOINT_1: wire::Schema =
    wire::Schema::Struct(&[("x", wire::Schema::F64), ("y", wire::Schema::F64)]);
static S_MIDPOINT_OUT: wire::Schema =
    wire::Schema::Struct(&[("x", wire::Schema::F64), ("y", wire::Schema::F64)]);

/// # Safety
///
/// Called by the generated Go wrapper with valid pointers.
// SAFETY: exported unmangled under a name only rattle-anything defines.
#[unsafe(no_mangle)]
// SAFETY: callers uphold the contract under `# Safety`.
pub unsafe extern "C" fn rattle_anything_w_Midpoint(
    in_ptr: *const u8,
    in_len: usize,
    out: *mut u8,
    out_cap: usize,
    out_len: *mut usize,
    err: *mut *mut c_char,
) -> i32 {
    let input: &[u8] = if in_len == 0 {
        &[]
    } else {
        // SAFETY: Go passes its buffer and length.
        unsafe { std::slice::from_raw_parts(in_ptr, in_len) }
    };
    let result = run(|| {
        let r = &mut wire::Reader::new(input);
        let a: Value = wire::read_value(r, &S_MIDPOINT_0)?;
        let b: Value = wire::read_value(r, &S_MIDPOINT_1)?;
        let w = &mut wire::Writer::default();
        let out = &port::midpoint(a, b)?;
        wire::write_value(w, out, &S_MIDPOINT_OUT)?;
        Ok(std::mem::take(&mut w.0))
    });
    match result {
        Ok(bytes) => {
            // SAFETY: Go passes a buffer of `out_cap` bytes and a valid `out_len`.
            unsafe {
                *out_len = bytes.len();
                if bytes.len() > out_cap {
                    return 2;
                }
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, bytes.len());
            }
            0
        }
        // SAFETY: Go passes a valid `err`.
        Err(message) => unsafe { fail(err, message) },
    }
}
static S_SPLITPAIR_OUT: wire::Schema =
    wire::Schema::Tuple(&[wire::Schema::Str, wire::Schema::Str, wire::Schema::Bool]);

/// # Safety
///
/// Called by the generated Go wrapper with valid pointers.
// SAFETY: exported unmangled under a name only rattle-anything defines.
#[unsafe(no_mangle)]
// SAFETY: callers uphold the contract under `# Safety`.
pub unsafe extern "C" fn rattle_anything_w_SplitPair(
    in_ptr: *const u8,
    in_len: usize,
    out: *mut u8,
    out_cap: usize,
    out_len: *mut usize,
    err: *mut *mut c_char,
) -> i32 {
    let input: &[u8] = if in_len == 0 {
        &[]
    } else {
        // SAFETY: Go passes its buffer and length.
        unsafe { std::slice::from_raw_parts(in_ptr, in_len) }
    };
    let result = run(|| {
        let r = &mut wire::Reader::new(input);
        let s: String = r.string()?;
        let sep: String = r.string()?;
        let w = &mut wire::Writer::default();
        let out = &port::split_pair(s, sep)?;
        wire::write_value(w, out, &S_SPLITPAIR_OUT)?;
        Ok(std::mem::take(&mut w.0))
    });
    match result {
        Ok(bytes) => {
            // SAFETY: Go passes a buffer of `out_cap` bytes and a valid `out_len`.
            unsafe {
                *out_len = bytes.len();
                if bytes.len() > out_cap {
                    return 2;
                }
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, bytes.len());
            }
            0
        }
        // SAFETY: Go passes a valid `err`.
        Err(message) => unsafe { fail(err, message) },
    }
}
/// # Safety
///
/// `ptr` points at `len` readable values, or `len` is 0.
// SAFETY: unsafe to call; callers uphold the contract above.
unsafe fn batch_in<'a, T>(ptr: *const T, len: usize) -> &'a [T] {
    if len == 0 || ptr.is_null() {
        return &[];
    }
    // SAFETY: the caller passes a valid pointer and length (see above).
    unsafe { std::slice::from_raw_parts(ptr, len) }
}

/// # Safety
///
/// `bytes` holds `bytes_len` bytes and `lens` holds `count` lengths that sum to at most it.
// SAFETY: unsafe to call; callers uphold the contract above.
unsafe fn batch_strings(
    bytes: *const u8,
    bytes_len: usize,
    lens: *const usize,
    count: usize,
) -> Vec<String> {
    // SAFETY: as documented above.
    let (bytes, lens) = unsafe { (batch_in(bytes, bytes_len), batch_in(lens, count)) };
    let mut at = 0;
    lens.iter()
        .map(|&n| {
            let end = (at + n).min(bytes.len());
            let s = String::from_utf8_lossy(&bytes[at.min(end)..end]).into_owned();
            at = end;
            s
        })
        .collect()
}

/// # Safety
///
/// `out` points at `cap` writable values, or `cap` is 0.
// SAFETY: unsafe to call; callers uphold the contract above.
unsafe fn batch_out<T: Copy>(out: *mut T, cap: usize, values: &[T]) {
    if cap == 0 || out.is_null() {
        return;
    }
    // SAFETY: Go passes a slice of `cap` values (see above).
    let out = unsafe { std::slice::from_raw_parts_mut(out, cap) };
    for (o, v) in out.iter_mut().zip(values) {
        *o = *v;
    }
}

/// # Safety
///
/// `res` comes from a batch's `run` and is taken once; `buf` holds `len` bytes, the results'
/// total from `run`, and `lens` holds `cap` values.
// SAFETY: exported unmangled under a name only rattle-anything defines.
#[unsafe(no_mangle)]
// SAFETY: callers uphold the contract under `# Safety`.
pub unsafe extern "C" fn rattle_anything_b_take_strings(
    res: *mut Vec<String>,
    buf: *mut u8,
    len: usize,
    lens: *mut usize,
    cap: usize,
) {
    use rayon::prelude::*;
    if res.is_null() {
        return;
    }
    // SAFETY: `res` was boxed by `run` and is taken once (see above).
    let values: Vec<String> = *unsafe { Box::from_raw(res) };
    let sizes: Vec<usize> = values.iter().map(String::len).collect();
    // SAFETY: Go passes `lens` of `cap` values (see above).
    unsafe { batch_out(lens, cap, &sizes) };
    if len > 0 && !buf.is_null() {
        // SAFETY: Go passes `len` writable bytes, for this call only (see above).
        let mut rest = unsafe { std::slice::from_raw_parts_mut(buf, len) };
        let mut parts = Vec::with_capacity(values.len());
        for n in &sizes {
            let all = std::mem::take(&mut rest);
            let (head, tail) = all.split_at_mut((*n).min(all.len()));
            parts.push(head);
            rest = tail;
        }
        parts
            .into_par_iter()
            .zip(values.par_iter())
            .with_min_len(256)
            .for_each(|(dst, v)| dst.copy_from_slice(&v.as_bytes()[..dst.len()]));
    }
    values.into_par_iter().with_min_len(256).for_each(drop);
}

pub struct SlugifyDefaultIndex {
    items: Vec<String>,
}

impl SlugifyDefaultIndex {
    pub fn new(items: Vec<String>) -> Self {
        Self { items }
    }

    pub fn run(&self, max: i64) -> Result<Vec<String>, String> {
        use rayon::prelude::*;
        self.items
            .par_iter()
            .map(|item| port::slugify(item.clone(), max))
            .collect::<Vec<_>>()
            .into_iter()
            .collect()
    }
}

/// # Safety
///
/// Called by the generated Go wrapper with valid pointers.
// SAFETY: exported unmangled under a name only rattle-anything defines.
#[unsafe(no_mangle)]
// SAFETY: callers uphold the contract under `# Safety`.
pub unsafe extern "C" fn rattle_anything_b_Slugify_new(
    bytes: *const u8,
    bytes_len: usize,
    lens: *const usize,
    count: usize,
) -> *mut SlugifyDefaultIndex {
    // SAFETY: Go passes its items' memory (see above).
    let items = unsafe { batch_strings(bytes, bytes_len, lens, count) };
    std::panic::catch_unwind(|| SlugifyDefaultIndex::new(items))
        .map_or(std::ptr::null_mut(), |index| Box::into_raw(Box::new(index)))
}

/// # Safety
///
/// `h` comes from `rattle_anything_b_Slugify_new`, once.
// SAFETY: exported unmangled under a name only rattle-anything defines.
#[unsafe(no_mangle)]
// SAFETY: callers uphold the contract under `# Safety`.
pub unsafe extern "C" fn rattle_anything_b_Slugify_free(h: *mut SlugifyDefaultIndex) {
    if !h.is_null() {
        // SAFETY: `h` was boxed by `_new` and is freed once.
        drop(unsafe { Box::from_raw(h) });
    }
}

/// # Safety
///
/// Called by the generated Go wrapper with a live handle and valid pointers.
// SAFETY: exported unmangled under a name only rattle-anything defines.
#[unsafe(no_mangle)]
// SAFETY: callers uphold the contract under `# Safety`.
pub unsafe extern "C" fn rattle_anything_b_Slugify_run(
    h: *const SlugifyDefaultIndex,
    max: i64,
    res: *mut *mut Vec<String>,
    total: *mut usize,
    err: *mut *mut c_char,
) -> i32 {
    // SAFETY: Go keeps the batch alive during the call.
    let index = unsafe { &*h };
    match run(|| index.run(max)) {
        Ok(values) => {
            // SAFETY: Go passes valid `res` and `total`, and takes the results with
            // `rattle_anything_b_take_strings`.
            unsafe {
                *total = values.iter().map(String::len).sum();
                *res = Box::into_raw(Box::new(values));
            }
            0
        }
        // SAFETY: Go passes a valid `err`.
        Err(message) => unsafe { fail(err, message) },
    }
}

pub struct ParsePortDefaultIndex {
    items: Vec<String>,
}

impl ParsePortDefaultIndex {
    pub fn new(items: Vec<String>) -> Self {
        Self { items }
    }

    pub fn run(&self) -> Result<Vec<i64>, String> {
        use rayon::prelude::*;
        self.items
            .par_iter()
            .map(|item| port::parse_port(item.clone()))
            .collect::<Vec<_>>()
            .into_iter()
            .collect()
    }
}

/// # Safety
///
/// Called by the generated Go wrapper with valid pointers.
// SAFETY: exported unmangled under a name only rattle-anything defines.
#[unsafe(no_mangle)]
// SAFETY: callers uphold the contract under `# Safety`.
pub unsafe extern "C" fn rattle_anything_b_ParsePort_new(
    bytes: *const u8,
    bytes_len: usize,
    lens: *const usize,
    count: usize,
) -> *mut ParsePortDefaultIndex {
    // SAFETY: Go passes its items' memory (see above).
    let items = unsafe { batch_strings(bytes, bytes_len, lens, count) };
    std::panic::catch_unwind(|| ParsePortDefaultIndex::new(items))
        .map_or(std::ptr::null_mut(), |index| Box::into_raw(Box::new(index)))
}

/// # Safety
///
/// `h` comes from `rattle_anything_b_ParsePort_new`, once.
// SAFETY: exported unmangled under a name only rattle-anything defines.
#[unsafe(no_mangle)]
// SAFETY: callers uphold the contract under `# Safety`.
pub unsafe extern "C" fn rattle_anything_b_ParsePort_free(h: *mut ParsePortDefaultIndex) {
    if !h.is_null() {
        // SAFETY: `h` was boxed by `_new` and is freed once.
        drop(unsafe { Box::from_raw(h) });
    }
}

/// # Safety
///
/// Called by the generated Go wrapper with a live handle and valid pointers.
// SAFETY: exported unmangled under a name only rattle-anything defines.
#[unsafe(no_mangle)]
// SAFETY: callers uphold the contract under `# Safety`.
pub unsafe extern "C" fn rattle_anything_b_ParsePort_run(
    h: *const ParsePortDefaultIndex,
    out: *mut i64,
    cap: usize,
    err: *mut *mut c_char,
) -> i32 {
    // SAFETY: Go keeps the batch alive during the call.
    let index = unsafe { &*h };
    match run(|| index.run()) {
        Ok(values) => {
            // SAFETY: Go passes a slice of `cap` values.
            unsafe { batch_out(out, cap, &values) };
            0
        }
        // SAFETY: Go passes a valid `err`.
        Err(message) => unsafe { fail(err, message) },
    }
}

/// # Safety
///
/// Called by the generated Go wrapper with a live handle and valid pointers.
// SAFETY: exported unmangled under a name only rattle-anything defines.
#[unsafe(no_mangle)]
// SAFETY: callers uphold the contract under `# Safety`.
pub unsafe extern "C" fn rattle_anything_b_ParsePort_rank(
    h: *const ParsePortDefaultIndex,
    min: f64,
    order_out: *mut u32,
    cap: usize,
    n: *mut usize,
    err: *mut *mut c_char,
) -> i32 {
    // SAFETY: Go keeps the batch alive during the call.
    let index = unsafe { &*h };
    match run(|| index.run()) {
        Ok(out) => {
            let mut hits: Vec<(f64, u32)> = out
                .into_iter()
                .enumerate()
                .map(|(i, r)| (r as f64, u32::try_from(i).unwrap_or(u32::MAX)))
                .filter(|(r, _)| *r >= min)
                .collect();
            hits.sort_by(|a, b| b.0.total_cmp(&a.0));
            let order: Vec<u32> = hits.into_iter().map(|(_, i)| i).collect();
            // SAFETY: Go passes `order_out` of `cap` values and a valid `n`.
            unsafe {
                batch_out(order_out, cap, &order);
                *n = order.len().min(cap);
            }
            0
        }
        // SAFETY: Go passes a valid `err`.
        Err(message) => unsafe { fail(err, message) },
    }
}
