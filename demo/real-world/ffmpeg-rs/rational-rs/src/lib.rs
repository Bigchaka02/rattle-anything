pub mod port;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AVRational {
    pub num: std::ffi::c_int,
    pub den: std::ffi::c_int,
}

mod __rattle_anything_c_abi {
    pub(super) fn out<'a, T>(ptr: *mut T) -> Option<&'a mut T> {
        // SAFETY: the C API passes NULL or a valid, aligned pointer used by nothing else
        // during the call.
        unsafe { ptr.as_mut() }
    }
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn av_reduce(
    dst_num: *mut std::ffi::c_int,
    dst_den: *mut std::ffi::c_int,
    num: i64,
    den: i64,
    max: i64,
) -> std::ffi::c_int {
    port::av_reduce(
        crate::__rattle_anything_c_abi::out(dst_num),
        crate::__rattle_anything_c_abi::out(dst_den),
        num,
        den,
        max,
    )
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_av_reduce(
    dst_num: *mut std::ffi::c_int,
    dst_den: *mut std::ffi::c_int,
    num: i64,
    den: i64,
    max: i64,
) -> std::ffi::c_int {
    port::av_reduce(
        crate::__rattle_anything_c_abi::out(dst_num),
        crate::__rattle_anything_c_abi::out(dst_den),
        num,
        den,
        max,
    )
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn av_mul_q(b: AVRational, c: AVRational) -> crate::AVRational {
    port::av_mul_q(b, c)
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_av_mul_q(b: AVRational, c: AVRational) -> crate::AVRational {
    port::av_mul_q(b, c)
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn av_div_q(b: AVRational, c: AVRational) -> crate::AVRational {
    port::av_div_q(b, c)
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_av_div_q(b: AVRational, c: AVRational) -> crate::AVRational {
    port::av_div_q(b, c)
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn av_add_q(b: AVRational, c: AVRational) -> crate::AVRational {
    port::av_add_q(b, c)
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_av_add_q(b: AVRational, c: AVRational) -> crate::AVRational {
    port::av_add_q(b, c)
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn av_sub_q(b: AVRational, c: AVRational) -> crate::AVRational {
    port::av_sub_q(b, c)
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_av_sub_q(b: AVRational, c: AVRational) -> crate::AVRational {
    port::av_sub_q(b, c)
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn av_d2q(d: f64, max: std::ffi::c_int) -> crate::AVRational {
    port::av_d2q(d, max)
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_av_d2q(d: f64, max: std::ffi::c_int) -> crate::AVRational {
    port::av_d2q(d, max)
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn av_nearer_q(q: AVRational, q1: AVRational, q2: AVRational) -> std::ffi::c_int {
    port::av_nearer_q(q, q1, q2)
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_av_nearer_q(
    q: AVRational,
    q1: AVRational,
    q2: AVRational,
) -> std::ffi::c_int {
    port::av_nearer_q(q, q1, q2)
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn av_q2intfloat(q: AVRational) -> u32 {
    port::av_q2intfloat(q)
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_av_q2intfloat(q: AVRational) -> u32 {
    port::av_q2intfloat(q)
}
