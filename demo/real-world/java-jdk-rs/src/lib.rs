use serde_json::{Value, json};

pub mod port;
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
        "toRadix" => {
            let out = port::to_radix(arg(args, 0)?, arg(args, 1)?)?;
            Ok(serde_json::to_value(out).map_err(|e| e.to_string())?)
        }
        "parseRadix" => {
            let out = port::parse_radix(arg(args, 0)?, arg(args, 1)?)?;
            Ok(serde_json::to_value(out).map_err(|e| e.to_string())?)
        }
        "toBinary" => {
            let out = port::to_binary(arg(args, 0)?)?;
            Ok(serde_json::to_value(out).map_err(|e| e.to_string())?)
        }
        "toHex" => {
            let out = port::to_hex(arg(args, 0)?)?;
            Ok(serde_json::to_value(out).map_err(|e| e.to_string())?)
        }
        "reverseBits" => {
            let out = port::reverse_bits(arg(args, 0)?)?;
            Ok(serde_json::to_value(out).map_err(|e| e.to_string())?)
        }
        "floorMod" => {
            let out = port::floor_mod(arg(args, 0)?, arg(args, 1)?)?;
            Ok(serde_json::to_value(out).map_err(|e| e.to_string())?)
        }
        "addExact" => {
            let out = port::add_exact(arg(args, 0)?, arg(args, 1)?)?;
            Ok(serde_json::to_value(out).map_err(|e| e.to_string())?)
        }
        "formatDouble" => {
            let out = port::format_double(num(args, 0)?)?;
            Ok(serde_json::to_value(out).map_err(|e| e.to_string())?)
        }
        "urlEncode" => {
            let out = port::url_encode(arg(args, 0)?)?;
            Ok(serde_json::to_value(out).map_err(|e| e.to_string())?)
        }
        "base64" => {
            let out = port::base64(arg(args, 0)?)?;
            Ok(serde_json::to_value(out).map_err(|e| e.to_string())?)
        }
        "upper" => {
            let out = port::upper(arg(args, 0)?)?;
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

// SAFETY: the JNI symbol name of that method; nothing else defines it.
#[unsafe(no_mangle)]
pub extern "system" fn Java_rattleanything_JdkRsNative_call<'local>(
    mut env: jni::JNIEnv<'local>,
    _class: jni::objects::JClass<'local>,
    name: jni::objects::JString<'local>,
    args: jni::objects::JString<'local>,
) -> jni::sys::jstring {
    let read = |env: &mut jni::JNIEnv<'local>, s: &jni::objects::JString<'local>| -> String {
        env.get_string(s).map(Into::into).unwrap_or_default()
    };
    let name = read(&mut env, &name);
    let args = read(&mut env, &args);
    env.new_string(call_json(&name, &args))
        .map_or(std::ptr::null_mut(), jni::objects::JString::into_raw)
}

type Exception = (jni::objects::GlobalRef, jni::objects::JMethodID);
static RATTLE_ANYTHING_ERROR: std::sync::OnceLock<Option<Exception>> = std::sync::OnceLock::new();

fn rattle_anything_error(env: &mut jni::JNIEnv) -> Option<Exception> {
    RATTLE_ANYTHING_ERROR
        .get_or_init(|| {
            let class = env.find_class("rattleanything/RattleAnythingError").ok()?;
            let ctor = env
                .get_method_id(&class, "<init>", "(Ljava/lang/String;Ljava/lang/String;)V")
                .ok()?;
            Some((env.new_global_ref(class).ok()?, ctor))
        })
        .clone()
}

fn split_error(message: &str) -> (&str, &str) {
    message
        .split_once(": ")
        .filter(|(k, _)| {
            k.starts_with(|c: char| c.is_ascii_alphabetic())
                && k.chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '$'))
        })
        .unwrap_or(("RuntimeException", message))
}

#[allow(dead_code)]
fn report(env: &mut jni::JNIEnv, slot: &jni::objects::JObjectArray, message: &str) {
    let (kind, text) = split_error(message);
    if let (Ok(kind), Ok(text)) = (env.new_string(kind), env.new_string(text)) {
        let _ = env.set_object_array_element(slot, 0, &kind);
        let _ = env.set_object_array_element(slot, 1, &text);
    }
}

#[allow(dead_code)]
fn throw(env: &mut jni::JNIEnv, message: &str) {
    let (kind, text) = split_error(message);
    let Some((class, ctor)) = rattle_anything_error(env) else {
        let _ = env.exception_clear();
        let _ = env.throw_new("java/lang/RuntimeException", message);
        return;
    };
    let (Ok(kind), Ok(text)) = (env.new_string(kind), env.new_string(text)) else {
        return;
    };
    let class: &jni::objects::JClass = class.as_obj().into();
    let args = [
        jni::objects::JValue::Object(&kind).as_jni(),
        jni::objects::JValue::Object(&text).as_jni(),
    ];
    // SAFETY: `ctor` is the `(String, String)` constructor of `class`, looked up together, and
    // both arguments are Strings.
    if let Ok(object) = unsafe { env.new_object_unchecked(class, ctor, &args) } {
        let _ = env.throw(jni::objects::JThrowable::from(object));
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
        Err(format!("RuntimeException: Rust panic: {text}"))
    })
}

#[allow(dead_code)]
fn string_arg(env: &mut jni::JNIEnv, s: &jni::objects::JString) -> Option<String> {
    if s.is_null() {
        let _ = env.throw_new("java/lang/NullPointerException", "null String argument");
        return None;
    }
    let raw = env.get_raw();
    let mut stack = [0u16; 128];
    // SAFETY: `raw` is this thread's JNIEnv and `s` a live, non-null String reference; the JVM
    // fills every entry of the function table.
    let len = unsafe { ((**raw).GetStringLength?)(raw, s.as_raw()) };
    let n = usize::try_from(len).unwrap_or(0);
    let mut heap = Vec::new();
    let units: &mut [u16] = if n <= stack.len() {
        &mut stack[..n]
    } else {
        heap.resize(n, 0);
        &mut heap
    };
    // SAFETY: as above; `units` holds exactly `len` UTF-16 code units.
    unsafe { ((**raw).GetStringRegion?)(raw, s.as_raw(), 0, len, units.as_mut_ptr()) };
    Some(String::from_utf16_lossy(units))
}

#[allow(dead_code)]
fn java_string(env: &mut jni::JNIEnv, text: &str) -> jni::sys::jstring {
    let mut stack = [0u16; 128];
    let mut heap = Vec::new();
    let units: &[u16] = if text.len() <= stack.len() {
        let mut n = 0;
        for u in text.encode_utf16() {
            stack[n] = u;
            n += 1;
        }
        &stack[..n]
    } else {
        heap.extend(text.encode_utf16());
        &heap
    };
    let Ok(len) = jni::sys::jsize::try_from(units.len()) else {
        return std::ptr::null_mut();
    };
    let raw = env.get_raw();
    // SAFETY: `raw` is this thread's JNIEnv, valid for the call.
    let Some(new_string) = (unsafe { (**raw).NewString }) else {
        return std::ptr::null_mut();
    };
    // SAFETY: `units` holds `len` UTF-16 code units, read during the call only.
    unsafe { new_string(raw, units.as_ptr(), len) }
}

// SAFETY: the JNI symbol of `rattleanything.JdkRsNative.n_toRadix`; nothing else defines it.
#[unsafe(no_mangle)]
pub extern "system" fn Java_rattleanything_JdkRsNative_n_1toRadix<'local>(
    mut env: jni::JNIEnv<'local>,
    _class: jni::objects::JClass<'local>,
    value: jni::sys::jint,
    radix: jni::sys::jint,
    slot: jni::objects::JObjectArray<'local>,
) -> jni::sys::jstring {
    match run(|| port::to_radix(i64::from(value), i64::from(radix))) {
        Ok(out) => java_string(&mut env, &out),
        Err(message) => {
            report(&mut env, &slot, &message);
            std::ptr::null_mut()
        }
    }
}

// SAFETY: the JNI symbol of `rattleanything.JdkRsNative.n_parseRadix`; nothing else defines it.
#[unsafe(no_mangle)]
pub extern "system" fn Java_rattleanything_JdkRsNative_n_1parseRadix<'local>(
    mut env: jni::JNIEnv<'local>,
    _class: jni::objects::JClass<'local>,
    text: jni::objects::JString<'local>,
    radix: jni::sys::jint,
    slot: jni::objects::JObjectArray<'local>,
) -> jni::sys::jint {
    let Some(text) = string_arg(&mut env, &text) else {
        return 0;
    };
    match run(|| port::parse_radix(text, i64::from(radix))) {
        Ok(out) => out as jni::sys::jint,
        Err(message) => {
            report(&mut env, &slot, &message);
            0
        }
    }
}

// SAFETY: the JNI symbol of `rattleanything.JdkRsNative.n_toBinary`; nothing else defines it.
#[unsafe(no_mangle)]
pub extern "system" fn Java_rattleanything_JdkRsNative_n_1toBinary<'local>(
    mut env: jni::JNIEnv<'local>,
    _class: jni::objects::JClass<'local>,
    value: jni::sys::jint,
    slot: jni::objects::JObjectArray<'local>,
) -> jni::sys::jstring {
    match run(|| port::to_binary(i64::from(value))) {
        Ok(out) => java_string(&mut env, &out),
        Err(message) => {
            report(&mut env, &slot, &message);
            std::ptr::null_mut()
        }
    }
}

// SAFETY: the JNI symbol of `rattleanything.JdkRsNative.n_toHex`; nothing else defines it.
#[unsafe(no_mangle)]
pub extern "system" fn Java_rattleanything_JdkRsNative_n_1toHex<'local>(
    mut env: jni::JNIEnv<'local>,
    _class: jni::objects::JClass<'local>,
    value: jni::sys::jlong,
    slot: jni::objects::JObjectArray<'local>,
) -> jni::sys::jstring {
    match run(|| port::to_hex(value)) {
        Ok(out) => java_string(&mut env, &out),
        Err(message) => {
            report(&mut env, &slot, &message);
            std::ptr::null_mut()
        }
    }
}

// SAFETY: the JNI symbol of `rattleanything.JdkRsNative.n_reverseBits`; nothing else defines it.
#[unsafe(no_mangle)]
pub extern "system" fn Java_rattleanything_JdkRsNative_n_1reverseBits<'local>(
    mut env: jni::JNIEnv<'local>,
    _class: jni::objects::JClass<'local>,
    value: jni::sys::jint,
    slot: jni::objects::JObjectArray<'local>,
) -> jni::sys::jint {
    match run(|| port::reverse_bits(i64::from(value))) {
        Ok(out) => out as jni::sys::jint,
        Err(message) => {
            report(&mut env, &slot, &message);
            0
        }
    }
}

// SAFETY: the JNI symbol of `rattleanything.JdkRsNative.n_floorMod`; nothing else defines it.
#[unsafe(no_mangle)]
pub extern "system" fn Java_rattleanything_JdkRsNative_n_1floorMod<'local>(
    mut env: jni::JNIEnv<'local>,
    _class: jni::objects::JClass<'local>,
    a: jni::sys::jint,
    b: jni::sys::jint,
    slot: jni::objects::JObjectArray<'local>,
) -> jni::sys::jint {
    match run(|| port::floor_mod(i64::from(a), i64::from(b))) {
        Ok(out) => out as jni::sys::jint,
        Err(message) => {
            report(&mut env, &slot, &message);
            0
        }
    }
}

// SAFETY: the JNI symbol of `rattleanything.JdkRsNative.n_addExact`; nothing else defines it.
#[unsafe(no_mangle)]
pub extern "system" fn Java_rattleanything_JdkRsNative_n_1addExact<'local>(
    mut env: jni::JNIEnv<'local>,
    _class: jni::objects::JClass<'local>,
    a: jni::sys::jint,
    b: jni::sys::jint,
    slot: jni::objects::JObjectArray<'local>,
) -> jni::sys::jint {
    match run(|| port::add_exact(i64::from(a), i64::from(b))) {
        Ok(out) => out as jni::sys::jint,
        Err(message) => {
            report(&mut env, &slot, &message);
            0
        }
    }
}

// SAFETY: the JNI symbol of `rattleanything.JdkRsNative.n_formatDouble`; nothing else defines it.
#[unsafe(no_mangle)]
pub extern "system" fn Java_rattleanything_JdkRsNative_n_1formatDouble<'local>(
    mut env: jni::JNIEnv<'local>,
    _class: jni::objects::JClass<'local>,
    value: jni::sys::jdouble,
    slot: jni::objects::JObjectArray<'local>,
) -> jni::sys::jstring {
    match run(|| port::format_double(value)) {
        Ok(out) => java_string(&mut env, &out),
        Err(message) => {
            report(&mut env, &slot, &message);
            std::ptr::null_mut()
        }
    }
}

// SAFETY: the JNI symbol of `rattleanything.JdkRsNative.n_urlEncode`; nothing else defines it.
#[unsafe(no_mangle)]
pub extern "system" fn Java_rattleanything_JdkRsNative_n_1urlEncode<'local>(
    mut env: jni::JNIEnv<'local>,
    _class: jni::objects::JClass<'local>,
    text: jni::objects::JString<'local>,
    slot: jni::objects::JObjectArray<'local>,
) -> jni::sys::jstring {
    let Some(text) = string_arg(&mut env, &text) else {
        return std::ptr::null_mut();
    };
    match run(|| port::url_encode(text)) {
        Ok(out) => java_string(&mut env, &out),
        Err(message) => {
            report(&mut env, &slot, &message);
            std::ptr::null_mut()
        }
    }
}

// SAFETY: the JNI symbol of `rattleanything.JdkRsNative.n_base64`; nothing else defines it.
#[unsafe(no_mangle)]
pub extern "system" fn Java_rattleanything_JdkRsNative_n_1base64<'local>(
    mut env: jni::JNIEnv<'local>,
    _class: jni::objects::JClass<'local>,
    text: jni::objects::JString<'local>,
    slot: jni::objects::JObjectArray<'local>,
) -> jni::sys::jstring {
    let Some(text) = string_arg(&mut env, &text) else {
        return std::ptr::null_mut();
    };
    match run(|| port::base64(text)) {
        Ok(out) => java_string(&mut env, &out),
        Err(message) => {
            report(&mut env, &slot, &message);
            std::ptr::null_mut()
        }
    }
}

// SAFETY: the JNI symbol of `rattleanything.JdkRsNative.n_upper`; nothing else defines it.
#[unsafe(no_mangle)]
pub extern "system" fn Java_rattleanything_JdkRsNative_n_1upper<'local>(
    mut env: jni::JNIEnv<'local>,
    _class: jni::objects::JClass<'local>,
    text: jni::objects::JString<'local>,
    slot: jni::objects::JObjectArray<'local>,
) -> jni::sys::jstring {
    let Some(text) = string_arg(&mut env, &text) else {
        return std::ptr::null_mut();
    };
    match run(|| port::upper(text)) {
        Ok(out) => java_string(&mut env, &out),
        Err(message) => {
            report(&mut env, &slot, &message);
            std::ptr::null_mut()
        }
    }
}
