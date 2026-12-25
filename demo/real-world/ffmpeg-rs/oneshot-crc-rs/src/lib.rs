pub mod port;

mod __rattle_anything_c_abi {
    pub(super) fn bytes<'a>(ptr: *const u8, len: usize) -> &'a [u8] {
        if ptr.is_null() || len == 0 {
            return &[];
        }

        // SAFETY: the C API passes `len` readable bytes at `ptr` that stay valid for the call;
        // NULL is handled above.
        unsafe { std::slice::from_raw_parts(ptr, len) }
    }

    pub(super) fn len<T: TryInto<usize>>(n: T) -> usize {
        n.try_into().unwrap_or(0)
    }
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn oneshot_crc(id: std::ffi::c_int, crc: u32, buf: *const u8, len: usize) -> u32 {
    port::oneshot_crc(
        id,
        crc,
        crate::__rattle_anything_c_abi::bytes(
            buf.cast::<u8>(),
            crate::__rattle_anything_c_abi::len(len),
        ),
    )
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_oneshot_crc(
    id: std::ffi::c_int,
    crc: u32,
    buf: *const u8,
    len: usize,
) -> u32 {
    port::oneshot_crc(
        id,
        crc,
        crate::__rattle_anything_c_abi::bytes(
            buf.cast::<u8>(),
            crate::__rattle_anything_c_abi::len(len),
        ),
    )
}

#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn oneshot_crc_custom(
    le: std::ffi::c_int,
    bits: std::ffi::c_int,
    poly: u32,
    table_size: std::ffi::c_int,
    crc: u32,
    buf: *const u8,
    len: usize,
) -> i64 {
    port::oneshot_crc_custom(
        le,
        bits,
        poly,
        table_size,
        crc,
        crate::__rattle_anything_c_abi::bytes(
            buf.cast::<u8>(),
            crate::__rattle_anything_c_abi::len(len),
        ),
    )
}

// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rattle_anything_oneshot_crc_custom(
    le: std::ffi::c_int,
    bits: std::ffi::c_int,
    poly: u32,
    table_size: std::ffi::c_int,
    crc: u32,
    buf: *const u8,
    len: usize,
) -> i64 {
    port::oneshot_crc_custom(
        le,
        bits,
        poly,
        table_size,
        crc,
        crate::__rattle_anything_c_abi::bytes(
            buf.cast::<u8>(),
            crate::__rattle_anything_c_abi::len(len),
        ),
    )
}
