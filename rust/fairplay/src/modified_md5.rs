#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
extern "C" {
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
}
pub type __uint32_t = u32;
pub type uint32_t = __uint32_t;
pub type size_t = usize;
#[no_mangle]
pub static mut shift: [::core::ffi::c_int; 64] = [
    7 as ::core::ffi::c_int,
    12 as ::core::ffi::c_int,
    17 as ::core::ffi::c_int,
    22 as ::core::ffi::c_int,
    7 as ::core::ffi::c_int,
    12 as ::core::ffi::c_int,
    17 as ::core::ffi::c_int,
    22 as ::core::ffi::c_int,
    7 as ::core::ffi::c_int,
    12 as ::core::ffi::c_int,
    17 as ::core::ffi::c_int,
    22 as ::core::ffi::c_int,
    7 as ::core::ffi::c_int,
    12 as ::core::ffi::c_int,
    17 as ::core::ffi::c_int,
    22 as ::core::ffi::c_int,
    5 as ::core::ffi::c_int,
    9 as ::core::ffi::c_int,
    14 as ::core::ffi::c_int,
    20 as ::core::ffi::c_int,
    5 as ::core::ffi::c_int,
    9 as ::core::ffi::c_int,
    14 as ::core::ffi::c_int,
    20 as ::core::ffi::c_int,
    5 as ::core::ffi::c_int,
    9 as ::core::ffi::c_int,
    14 as ::core::ffi::c_int,
    20 as ::core::ffi::c_int,
    5 as ::core::ffi::c_int,
    9 as ::core::ffi::c_int,
    14 as ::core::ffi::c_int,
    20 as ::core::ffi::c_int,
    4 as ::core::ffi::c_int,
    11 as ::core::ffi::c_int,
    16 as ::core::ffi::c_int,
    23 as ::core::ffi::c_int,
    4 as ::core::ffi::c_int,
    11 as ::core::ffi::c_int,
    16 as ::core::ffi::c_int,
    23 as ::core::ffi::c_int,
    4 as ::core::ffi::c_int,
    11 as ::core::ffi::c_int,
    16 as ::core::ffi::c_int,
    23 as ::core::ffi::c_int,
    4 as ::core::ffi::c_int,
    11 as ::core::ffi::c_int,
    16 as ::core::ffi::c_int,
    23 as ::core::ffi::c_int,
    6 as ::core::ffi::c_int,
    10 as ::core::ffi::c_int,
    15 as ::core::ffi::c_int,
    21 as ::core::ffi::c_int,
    6 as ::core::ffi::c_int,
    10 as ::core::ffi::c_int,
    15 as ::core::ffi::c_int,
    21 as ::core::ffi::c_int,
    6 as ::core::ffi::c_int,
    10 as ::core::ffi::c_int,
    15 as ::core::ffi::c_int,
    21 as ::core::ffi::c_int,
    6 as ::core::ffi::c_int,
    10 as ::core::ffi::c_int,
    15 as ::core::ffi::c_int,
    21 as ::core::ffi::c_int,
];
#[no_mangle]
pub unsafe extern "C" fn F(mut B: uint32_t, mut C: uint32_t, mut D: uint32_t) -> uint32_t {
    return B & C | !B & D;
}
#[no_mangle]
pub unsafe extern "C" fn G(mut B: uint32_t, mut C: uint32_t, mut D: uint32_t) -> uint32_t {
    return B & D | C & !D;
}
#[no_mangle]
pub unsafe extern "C" fn H(mut B: uint32_t, mut C: uint32_t, mut D: uint32_t) -> uint32_t {
    return B ^ C ^ D;
}
#[no_mangle]
pub unsafe extern "C" fn I(mut B: uint32_t, mut C: uint32_t, mut D: uint32_t) -> uint32_t {
    return C ^ (B | !D);
}
#[no_mangle]
pub unsafe extern "C" fn rol(mut input: uint32_t, mut count: ::core::ffi::c_int) -> uint32_t {
    return input << count & 0xffffffff as uint32_t
        | (input & 0xffffffff as uint32_t) >> 32 as ::core::ffi::c_int - count;
}
#[no_mangle]
pub unsafe extern "C" fn swap(mut a: *mut uint32_t, mut b: *mut uint32_t) {
    let mut c: uint32_t = *a;
    *a = *b;
    *b = c;
}
#[no_mangle]
pub unsafe extern "C" fn modified_md5(
    mut originalblockIn: *mut ::core::ffi::c_uchar,
    mut keyIn: *mut ::core::ffi::c_uchar,
    mut keyOut: *mut ::core::ffi::c_uchar,
) {
    let mut blockIn: [::core::ffi::c_uchar; 64] = [0; 64];
    let mut block_words: *mut uint32_t =
        &raw mut blockIn as *mut ::core::ffi::c_uchar as *mut uint32_t;
    let mut key_words: *mut uint32_t = keyIn as *mut uint32_t;
    let mut out_words: *mut uint32_t = keyOut as *mut uint32_t;
    let mut A: uint32_t = 0;
    let mut B: uint32_t = 0;
    let mut C: uint32_t = 0;
    let mut D: uint32_t = 0;
    let mut Z: uint32_t = 0;
    let mut tmp: uint32_t = 0;
    let mut i: ::core::ffi::c_int = 0;
    memcpy(
        &raw mut blockIn as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        originalblockIn as *const ::core::ffi::c_void,
        64 as size_t,
    );
    A = *key_words.offset(0 as ::core::ffi::c_int as isize);
    B = *key_words.offset(1 as ::core::ffi::c_int as isize);
    C = *key_words.offset(2 as ::core::ffi::c_int as isize);
    D = *key_words.offset(3 as ::core::ffi::c_int as isize);
    i = 0 as ::core::ffi::c_int;
    while i < 64 as ::core::ffi::c_int {
        let mut input: uint32_t = 0;
        let mut j: ::core::ffi::c_int = 0;
        if i < 16 as ::core::ffi::c_int {
            j = i;
        } else if i < 32 as ::core::ffi::c_int {
            j = (5 as ::core::ffi::c_int * i + 1 as ::core::ffi::c_int) % 16 as ::core::ffi::c_int;
        } else if i < 48 as ::core::ffi::c_int {
            j = (3 as ::core::ffi::c_int * i + 5 as ::core::ffi::c_int) % 16 as ::core::ffi::c_int;
        } else if i < 64 as ::core::ffi::c_int {
            j = 7 as ::core::ffi::c_int * i % 16 as ::core::ffi::c_int;
        }
        input = ((blockIn[(4 as ::core::ffi::c_int * j) as usize] as ::core::ffi::c_int)
            << 24 as ::core::ffi::c_int
            | (blockIn[(4 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int) as usize]
                as ::core::ffi::c_int)
                << 16 as ::core::ffi::c_int
            | (blockIn[(4 as ::core::ffi::c_int * j + 2 as ::core::ffi::c_int) as usize]
                as ::core::ffi::c_int)
                << 8 as ::core::ffi::c_int
            | blockIn[(4 as ::core::ffi::c_int * j + 3 as ::core::ffi::c_int) as usize]
                as ::core::ffi::c_int) as uint32_t;
        Z = A.wrapping_add(input).wrapping_add(
            (((1 as ::core::ffi::c_longlong) << 32 as ::core::ffi::c_int) as ::core::ffi::c_double
                * fabs(sin((i + 1 as ::core::ffi::c_int) as ::core::ffi::c_double)))
                as ::core::ffi::c_longlong as ::core::ffi::c_int as uint32_t,
        );
        if i < 16 as ::core::ffi::c_int {
            Z = rol(Z.wrapping_add(F(B, C, D)), shift[i as usize]);
        } else if i < 32 as ::core::ffi::c_int {
            Z = rol(Z.wrapping_add(G(B, C, D)), shift[i as usize]);
        } else if i < 48 as ::core::ffi::c_int {
            Z = rol(Z.wrapping_add(H(B, C, D)), shift[i as usize]);
        } else if i < 64 as ::core::ffi::c_int {
            Z = rol(Z.wrapping_add(I(B, C, D)), shift[i as usize]);
        }
        i == 63 as ::core::ffi::c_int;
        Z = Z.wrapping_add(B);
        tmp = D;
        D = C;
        C = B;
        B = Z;
        A = tmp;
        if i == 31 as ::core::ffi::c_int {
            swap(
                block_words.offset((A & 15 as uint32_t) as isize) as *mut uint32_t,
                block_words.offset((B & 15 as uint32_t) as isize) as *mut uint32_t,
            );
            swap(
                block_words.offset((C & 15 as uint32_t) as isize) as *mut uint32_t,
                block_words.offset((D & 15 as uint32_t) as isize) as *mut uint32_t,
            );
            swap(
                block_words.offset(
                    ((A & ((15 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t)
                        >> 4 as ::core::ffi::c_int) as isize,
                ) as *mut uint32_t,
                block_words.offset(
                    ((B & ((15 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t)
                        >> 4 as ::core::ffi::c_int) as isize,
                ) as *mut uint32_t,
            );
            swap(
                block_words.offset(
                    ((A & ((15 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) as uint32_t)
                        >> 8 as ::core::ffi::c_int) as isize,
                ) as *mut uint32_t,
                block_words.offset(
                    ((B & ((15 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) as uint32_t)
                        >> 8 as ::core::ffi::c_int) as isize,
                ) as *mut uint32_t,
            );
            swap(
                block_words.offset(
                    ((A & ((15 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int) as uint32_t)
                        >> 12 as ::core::ffi::c_int) as isize,
                ) as *mut uint32_t,
                block_words.offset(
                    ((B & ((15 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int) as uint32_t)
                        >> 12 as ::core::ffi::c_int) as isize,
                ) as *mut uint32_t,
            );
        }
        i += 1;
    }
    *out_words.offset(0 as ::core::ffi::c_int as isize) =
        (*key_words.offset(0 as ::core::ffi::c_int as isize)).wrapping_add(A);
    *out_words.offset(1 as ::core::ffi::c_int as isize) =
        (*key_words.offset(1 as ::core::ffi::c_int as isize)).wrapping_add(B);
    *out_words.offset(2 as ::core::ffi::c_int as isize) =
        (*key_words.offset(2 as ::core::ffi::c_int as isize)).wrapping_add(C);
    *out_words.offset(3 as ::core::ffi::c_int as isize) =
        (*key_words.offset(3 as ::core::ffi::c_int as isize)).wrapping_add(D);
}
