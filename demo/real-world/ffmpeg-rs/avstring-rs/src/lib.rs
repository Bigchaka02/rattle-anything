pub mod port;

use std::ffi::c_char;

#[derive(Clone, Debug)]
pub struct CChars<'a> {
    ptr: std::ptr::NonNull<std::ffi::c_char>,
    life: std::marker::PhantomData<&'a std::ffi::CStr>,
}

impl<'a> CChars<'a> {
    pub fn new(s: &'a std::ffi::CStr) -> Self {
        Self {
            ptr: std::ptr::NonNull::from(s).cast(),
            life: std::marker::PhantomData,
        }
    }

    pub fn peek(&self) -> u8 {
        // SAFETY: `ptr` points into a NUL-terminated string valid for `'a`, at or before its NUL.
        unsafe { *self.ptr.as_ptr() as u8 }
    }

    pub fn to_bytes(&self) -> &'a [u8] {
        // SAFETY: as in `peek`; the rest of the string is itself NUL-terminated.
        unsafe { std::ffi::CStr::from_ptr(self.ptr.as_ptr()) }.to_bytes()
    }
}

impl Iterator for CChars<'_> {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        let b = self.peek();
        if b == 0 {
            return None;
        }
        // SAFETY: `b` is not the NUL, so the next byte is still inside the string.
        self.ptr = unsafe { self.ptr.add(1) };
        Some(b)
    }
}

impl std::iter::FusedIterator for CChars<'_> {}

mod __rattle_anything_c_abi {
    pub(super) fn c_chars<'a>(ptr: *const std::ffi::c_char) -> Option<super::CChars<'a>> {
        std::ptr::NonNull::new(ptr.cast_mut()).map(|ptr| super::CChars {
            ptr,
            life: std::marker::PhantomData,
        })
    }
    use std::ffi::{CStr, c_char};

    pub(super) fn c_str<'a>(ptr: *const c_char) -> Option<&'a [u8]> {
        if ptr.is_null() {
            return None;
        }

        // SAFETY: the C API takes NUL-terminated strings that stay valid for the call;
        // NULL is handled above.
        Some(unsafe { CStr::from_ptr(ptr) }.to_bytes())
    }

    pub(super) fn bytes_mut<'a>(ptr: *mut u8, len: usize) -> &'a mut [u8] {
        if ptr.is_null() || len == 0 {
            return &mut [];
        }

        // SAFETY: the C API passes `len` writable bytes at `ptr`, used by nothing else during the
        // call; NULL is handled above.
        unsafe { std::slice::from_raw_parts_mut(ptr, len) }
    }

    pub(super) fn offset_in<T>(slot: *mut *const T, base: *const u8) -> Option<Option<usize>> {
        // SAFETY: the C API passes NULL or a valid, aligned pointer to a pointer, used by nothing
        // else during the call; NULL is handled by `as_ref`.
        let target = unsafe { slot.as_ref() }?;
        Some((!target.is_null()).then(|| target.addr().wrapping_sub(base.addr())))
    }

    pub(super) fn set_offset<T>(
        slot: *mut *const T,
        base: *const u8,
        offset: Option<Option<usize>>,
    ) {
        // SAFETY: as in `offset_in`.
        if let (Some(target), Some(offset)) = (unsafe { slot.as_mut() }, offset) {
            *target = offset.map_or(std::ptr::null(), |o| base.wrapping_add(o).cast());
        }
    }

    pub(super) fn len<T: TryInto<usize>>(n: T) -> usize {
        n.try_into().unwrap_or(0)
    }
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn av_strstart(
    str: *const c_char,
    pfx: *const c_char,
    ptr: *mut *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut ptr_offset = crate::__rattle_anything_c_abi::offset_in(ptr, str.cast::<u8>());
    let result = port::av_strstart(
        crate::__rattle_anything_c_abi::c_chars(str),
        crate::__rattle_anything_c_abi::c_chars(pfx),
        ptr_offset.as_mut(),
    );
    crate::__rattle_anything_c_abi::set_offset(ptr, str.cast::<u8>(), ptr_offset);
    result
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_av_strstart(
    str: *const c_char,
    pfx: *const c_char,
    ptr: *mut *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut ptr_offset = crate::__rattle_anything_c_abi::offset_in(ptr, str.cast::<u8>());
    let result = port::av_strstart(
        crate::__rattle_anything_c_abi::c_chars(str),
        crate::__rattle_anything_c_abi::c_chars(pfx),
        ptr_offset.as_mut(),
    );
    crate::__rattle_anything_c_abi::set_offset(ptr, str.cast::<u8>(), ptr_offset);
    result
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn av_stristart(
    str: *const c_char,
    pfx: *const c_char,
    ptr: *mut *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut ptr_offset = crate::__rattle_anything_c_abi::offset_in(ptr, str.cast::<u8>());
    let result = port::av_stristart(
        crate::__rattle_anything_c_abi::c_chars(str),
        crate::__rattle_anything_c_abi::c_chars(pfx),
        ptr_offset.as_mut(),
    );
    crate::__rattle_anything_c_abi::set_offset(ptr, str.cast::<u8>(), ptr_offset);
    result
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_av_stristart(
    str: *const c_char,
    pfx: *const c_char,
    ptr: *mut *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut ptr_offset = crate::__rattle_anything_c_abi::offset_in(ptr, str.cast::<u8>());
    let result = port::av_stristart(
        crate::__rattle_anything_c_abi::c_chars(str),
        crate::__rattle_anything_c_abi::c_chars(pfx),
        ptr_offset.as_mut(),
    );
    crate::__rattle_anything_c_abi::set_offset(ptr, str.cast::<u8>(), ptr_offset);
    result
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn av_stristr(s1: *const c_char, s2: *const c_char) -> *mut std::ffi::c_char {
    match port::av_stristr(
        crate::__rattle_anything_c_abi::c_chars(s1),
        crate::__rattle_anything_c_abi::c_chars(s2),
    ) {
        Some(offset) => s1.cast_mut().cast::<u8>().wrapping_add(offset).cast(),
        None => std::ptr::null_mut::<std::ffi::c_char>(),
    }
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_av_stristr(
    s1: *const c_char,
    s2: *const c_char,
) -> *mut std::ffi::c_char {
    match port::av_stristr(
        crate::__rattle_anything_c_abi::c_chars(s1),
        crate::__rattle_anything_c_abi::c_chars(s2),
    ) {
        Some(offset) => s1.cast_mut().cast::<u8>().wrapping_add(offset).cast(),
        None => std::ptr::null_mut::<std::ffi::c_char>(),
    }
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn av_strnstr(
    haystack: *const c_char,
    needle: *const c_char,
    hay_length: usize,
) -> *mut std::ffi::c_char {
    match port::av_strnstr(
        crate::__rattle_anything_c_abi::c_str(haystack),
        crate::__rattle_anything_c_abi::c_str(needle),
        hay_length,
    ) {
        Some(offset) => haystack.cast_mut().cast::<u8>().wrapping_add(offset).cast(),
        None => std::ptr::null_mut::<std::ffi::c_char>(),
    }
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_av_strnstr(
    haystack: *const c_char,
    needle: *const c_char,
    hay_length: usize,
) -> *mut std::ffi::c_char {
    match port::av_strnstr(
        crate::__rattle_anything_c_abi::c_str(haystack),
        crate::__rattle_anything_c_abi::c_str(needle),
        hay_length,
    ) {
        Some(offset) => haystack.cast_mut().cast::<u8>().wrapping_add(offset).cast(),
        None => std::ptr::null_mut::<std::ffi::c_char>(),
    }
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn av_strlcpy(dst: *mut std::ffi::c_char, src: *const c_char, size: usize) -> usize {
    port::av_strlcpy(
        crate::__rattle_anything_c_abi::bytes_mut(
            dst.cast::<u8>(),
            crate::__rattle_anything_c_abi::len(size),
        ),
        crate::__rattle_anything_c_abi::c_str(src),
    )
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_av_strlcpy(
    dst: *mut std::ffi::c_char,
    src: *const c_char,
    size: usize,
) -> usize {
    port::av_strlcpy(
        crate::__rattle_anything_c_abi::bytes_mut(
            dst.cast::<u8>(),
            crate::__rattle_anything_c_abi::len(size),
        ),
        crate::__rattle_anything_c_abi::c_str(src),
    )
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn av_strlcat(dst: *mut std::ffi::c_char, src: *const c_char, size: usize) -> usize {
    port::av_strlcat(
        crate::__rattle_anything_c_abi::bytes_mut(
            dst.cast::<u8>(),
            crate::__rattle_anything_c_abi::len(size),
        ),
        crate::__rattle_anything_c_abi::c_str(src),
    )
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_av_strlcat(
    dst: *mut std::ffi::c_char,
    src: *const c_char,
    size: usize,
) -> usize {
    port::av_strlcat(
        crate::__rattle_anything_c_abi::bytes_mut(
            dst.cast::<u8>(),
            crate::__rattle_anything_c_abi::len(size),
        ),
        crate::__rattle_anything_c_abi::c_str(src),
    )
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn av_strcasecmp(a: *const c_char, b: *const c_char) -> std::ffi::c_int {
    port::av_strcasecmp(
        crate::__rattle_anything_c_abi::c_chars(a),
        crate::__rattle_anything_c_abi::c_chars(b),
    )
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_av_strcasecmp(
    a: *const c_char,
    b: *const c_char,
) -> std::ffi::c_int {
    port::av_strcasecmp(
        crate::__rattle_anything_c_abi::c_chars(a),
        crate::__rattle_anything_c_abi::c_chars(b),
    )
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn av_strncasecmp(a: *const c_char, b: *const c_char, n: usize) -> std::ffi::c_int {
    port::av_strncasecmp(
        crate::__rattle_anything_c_abi::c_chars(a),
        crate::__rattle_anything_c_abi::c_chars(b),
        n,
    )
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_av_strncasecmp(
    a: *const c_char,
    b: *const c_char,
    n: usize,
) -> std::ffi::c_int {
    port::av_strncasecmp(
        crate::__rattle_anything_c_abi::c_chars(a),
        crate::__rattle_anything_c_abi::c_chars(b),
        n,
    )
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn av_match_name(name: *const c_char, names: *const c_char) -> std::ffi::c_int {
    port::av_match_name(
        crate::__rattle_anything_c_abi::c_str(name),
        crate::__rattle_anything_c_abi::c_str(names),
    )
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_av_match_name(
    name: *const c_char,
    names: *const c_char,
) -> std::ffi::c_int {
    port::av_match_name(
        crate::__rattle_anything_c_abi::c_str(name),
        crate::__rattle_anything_c_abi::c_str(names),
    )
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn av_match_list(
    name: *const c_char,
    list: *const c_char,
    separator: std::ffi::c_char,
) -> std::ffi::c_int {
    port::av_match_list(
        crate::__rattle_anything_c_abi::c_str(name),
        crate::__rattle_anything_c_abi::c_str(list),
        separator,
    )
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_av_match_list(
    name: *const c_char,
    list: *const c_char,
    separator: std::ffi::c_char,
) -> std::ffi::c_int {
    port::av_match_list(
        crate::__rattle_anything_c_abi::c_str(name),
        crate::__rattle_anything_c_abi::c_str(list),
        separator,
    )
}
