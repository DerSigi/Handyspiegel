#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
extern "C" {
    fn garble(
        _: *mut ::core::ffi::c_uchar,
        _: *mut ::core::ffi::c_uchar,
        _: *mut ::core::ffi::c_uchar,
        _: *mut ::core::ffi::c_uchar,
        _: *mut ::core::ffi::c_uchar,
    );
}
pub type __uint8_t = u8;
pub type __uint32_t = u32;
pub type uint8_t = __uint8_t;
pub type uint32_t = __uint32_t;
#[no_mangle]
pub unsafe extern "C" fn rol8(
    mut input: ::core::ffi::c_uchar,
    mut count: ::core::ffi::c_int,
) -> ::core::ffi::c_uchar {
    return ((input as ::core::ffi::c_int) << count & 0xff as ::core::ffi::c_int
        | (input as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            >> 8 as ::core::ffi::c_int - count) as ::core::ffi::c_uchar;
}
#[no_mangle]
pub unsafe extern "C" fn rol8x(
    mut input: ::core::ffi::c_uchar,
    mut count: ::core::ffi::c_int,
) -> uint32_t {
    return ((input as ::core::ffi::c_int) << count
        | input as ::core::ffi::c_int >> 8 as ::core::ffi::c_int - count) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn sap_hash(
    mut blockIn: *mut ::core::ffi::c_uchar,
    mut keyOut: *mut ::core::ffi::c_uchar,
) {
    let mut block_words: *mut uint32_t = blockIn as *mut uint32_t;
    let mut out_words: *mut uint32_t = keyOut as *mut uint32_t;
    let mut buffer0: [::core::ffi::c_uchar; 20] = [
        0x96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x18 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xdf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbe as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xec as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ];
    let mut buffer1: [::core::ffi::c_uchar; 210] = [0; 210];
    let mut buffer2: [::core::ffi::c_uchar; 35] = [
        0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x54 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x18 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x36 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x83 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x51 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xfe as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xde as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ];
    let mut buffer3: [::core::ffi::c_uchar; 132] = [0; 132];
    let mut buffer4: [::core::ffi::c_uchar; 21] = [
        0xed as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x25 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x27 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ];
    let mut i0_index: [::core::ffi::c_int; 11] = [
        18 as ::core::ffi::c_int,
        22 as ::core::ffi::c_int,
        23 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        5 as ::core::ffi::c_int,
        19 as ::core::ffi::c_int,
        32 as ::core::ffi::c_int,
        31 as ::core::ffi::c_int,
        10 as ::core::ffi::c_int,
        21 as ::core::ffi::c_int,
        30 as ::core::ffi::c_int,
    ];
    let mut w: uint8_t = 0;
    let mut x: uint8_t = 0;
    let mut y: uint8_t = 0;
    let mut z: uint8_t = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < 210 as ::core::ffi::c_int {
        let mut in_word: uint32_t =
            *block_words.offset((i % 64 as ::core::ffi::c_int >> 2 as ::core::ffi::c_int) as isize);
        let mut in_byte: uint32_t = in_word
            >> ((3 as ::core::ffi::c_int - i % 4 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
            & 0xff as uint32_t;
        buffer1[i as usize] = in_byte as ::core::ffi::c_uchar;
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < 840 as ::core::ffi::c_int {
        x = buffer1[((i - 155 as ::core::ffi::c_int) as ::core::ffi::c_uint
            & 0xffffffff as ::core::ffi::c_uint)
            .wrapping_rem(210 as ::core::ffi::c_uint) as usize] as uint8_t;
        y = buffer1[((i - 57 as ::core::ffi::c_int) as ::core::ffi::c_uint
            & 0xffffffff as ::core::ffi::c_uint)
            .wrapping_rem(210 as ::core::ffi::c_uint) as usize] as uint8_t;
        z = buffer1[((i - 13 as ::core::ffi::c_int) as ::core::ffi::c_uint
            & 0xffffffff as ::core::ffi::c_uint)
            .wrapping_rem(210 as ::core::ffi::c_uint) as usize] as uint8_t;
        w = buffer1[(i as ::core::ffi::c_uint & 0xffffffff as ::core::ffi::c_uint)
            .wrapping_rem(210 as ::core::ffi::c_uint) as usize] as uint8_t;
        buffer1[(i % 210 as ::core::ffi::c_int) as usize] =
            (rol8(y as ::core::ffi::c_uchar, 5 as ::core::ffi::c_int) as ::core::ffi::c_int
                + (rol8(z as ::core::ffi::c_uchar, 3 as ::core::ffi::c_int) as ::core::ffi::c_int
                    ^ w as ::core::ffi::c_int)
                - rol8(x as ::core::ffi::c_uchar, 7 as ::core::ffi::c_int) as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int) as ::core::ffi::c_uchar;
        i += 1;
    }
    garble(
        &raw mut buffer0 as *mut ::core::ffi::c_uchar,
        &raw mut buffer1 as *mut ::core::ffi::c_uchar,
        &raw mut buffer2 as *mut ::core::ffi::c_uchar,
        &raw mut buffer3 as *mut ::core::ffi::c_uchar,
        &raw mut buffer4 as *mut ::core::ffi::c_uchar,
    );
    i = 0 as ::core::ffi::c_int;
    while i < 16 as ::core::ffi::c_int {
        *keyOut.offset(i as isize) = 0xe1 as ::core::ffi::c_uchar;
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < 11 as ::core::ffi::c_int {
        if i == 3 as ::core::ffi::c_int {
            *keyOut.offset(i as isize) = 0x3d as ::core::ffi::c_uchar;
        } else {
            *keyOut.offset(i as isize) = (*keyOut.offset(i as isize) as ::core::ffi::c_int
                + buffer3[(i0_index[i as usize] * 4 as ::core::ffi::c_int) as usize]
                    as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int)
                as ::core::ffi::c_uchar;
        }
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < 20 as ::core::ffi::c_int {
        let ref mut fresh0 = *keyOut.offset((i % 16 as ::core::ffi::c_int) as isize);
        *fresh0 = (*fresh0 as ::core::ffi::c_int ^ buffer0[i as usize] as ::core::ffi::c_int)
            as ::core::ffi::c_uchar;
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < 35 as ::core::ffi::c_int {
        let ref mut fresh1 = *keyOut.offset((i % 16 as ::core::ffi::c_int) as isize);
        *fresh1 = (*fresh1 as ::core::ffi::c_int ^ buffer2[i as usize] as ::core::ffi::c_int)
            as ::core::ffi::c_uchar;
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < 210 as ::core::ffi::c_int {
        let ref mut fresh2 = *keyOut.offset((i % 16 as ::core::ffi::c_int) as isize);
        *fresh2 = (*fresh2 as ::core::ffi::c_int ^ buffer1[i as usize] as ::core::ffi::c_int)
            as ::core::ffi::c_uchar;
        i += 1;
    }
    j = 0 as ::core::ffi::c_int;
    while j < 16 as ::core::ffi::c_int {
        i = 0 as ::core::ffi::c_int;
        while i < 16 as ::core::ffi::c_int {
            x = *keyOut.offset(
                ((i - 7 as ::core::ffi::c_int) as ::core::ffi::c_uint
                    & 0xffffffff as ::core::ffi::c_uint)
                    .wrapping_rem(16 as ::core::ffi::c_uint) as isize,
            ) as uint8_t;
            y = *keyOut.offset((i % 16 as ::core::ffi::c_int) as isize) as uint8_t;
            z = *keyOut.offset(
                ((i - 37 as ::core::ffi::c_int) as ::core::ffi::c_uint
                    & 0xffffffff as ::core::ffi::c_uint)
                    .wrapping_rem(16 as ::core::ffi::c_uint) as isize,
            ) as uint8_t;
            w = *keyOut.offset(
                ((i - 177 as ::core::ffi::c_int) as ::core::ffi::c_uint
                    & 0xffffffff as ::core::ffi::c_uint)
                    .wrapping_rem(16 as ::core::ffi::c_uint) as isize,
            ) as uint8_t;
            *keyOut.offset(i as isize) = (rol8(x as ::core::ffi::c_uchar, 1 as ::core::ffi::c_int)
                as ::core::ffi::c_int
                ^ y as ::core::ffi::c_int
                ^ rol8(z as ::core::ffi::c_uchar, 6 as ::core::ffi::c_int) as ::core::ffi::c_int
                ^ rol8(w as ::core::ffi::c_uchar, 5 as ::core::ffi::c_int) as ::core::ffi::c_int)
                as ::core::ffi::c_uchar;
            i += 1;
        }
        j += 1;
    }
}
