#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
extern "C" {
    fn rol8(x: uint8_t, y: ::core::ffi::c_int) -> uint8_t;
    fn rol8x(x: uint8_t, y: ::core::ffi::c_int) -> uint32_t;
}
pub type __uint8_t = u8;
pub type __uint32_t = u32;
pub type uint8_t = __uint8_t;
pub type uint32_t = __uint32_t;
#[no_mangle]
pub unsafe extern "C" fn weird_ror8(mut input: uint8_t, mut count: ::core::ffi::c_int) -> uint32_t {
    if count == 0 as ::core::ffi::c_int {
        return 0 as uint32_t;
    }
    return (input as ::core::ffi::c_int >> count & 0xff as ::core::ffi::c_int
        | (input as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int - count) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn weird_rol8(mut input: uint8_t, mut count: ::core::ffi::c_int) -> uint32_t {
    if count == 0 as ::core::ffi::c_int {
        return 0 as uint32_t;
    }
    return ((input as ::core::ffi::c_int) << count & 0xff as ::core::ffi::c_int
        | (input as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            >> 8 as ::core::ffi::c_int - count) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn weird_rol32(
    mut input: uint8_t,
    mut count: ::core::ffi::c_int,
) -> uint32_t {
    if count == 0 as ::core::ffi::c_int {
        return 0 as uint32_t;
    }
    return ((input as ::core::ffi::c_int) << count
        ^ input as ::core::ffi::c_int >> 8 as ::core::ffi::c_int - count) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn garble(
    mut buffer0: *mut ::core::ffi::c_uchar,
    mut buffer1: *mut ::core::ffi::c_uchar,
    mut buffer2: *mut ::core::ffi::c_uchar,
    mut buffer3: *mut ::core::ffi::c_uchar,
    mut buffer4: *mut ::core::ffi::c_uchar,
) {
    let mut tmp: ::core::ffi::c_uint = 0;
    let mut tmp2: ::core::ffi::c_uint = 0;
    let mut tmp3: ::core::ffi::c_uint = 0;
    let mut A: ::core::ffi::c_uint = 0;
    let mut B: ::core::ffi::c_uint = 0;
    let mut C: ::core::ffi::c_uint = 0;
    let mut D: ::core::ffi::c_uint = 0;
    let mut E: ::core::ffi::c_uint = 0;
    let mut M: ::core::ffi::c_uint = 0;
    let mut J: ::core::ffi::c_uint = 0;
    let mut G: ::core::ffi::c_uint = 0;
    let mut F: ::core::ffi::c_uint = 0;
    let mut H: ::core::ffi::c_uint = 0;
    let mut K: ::core::ffi::c_uint = 0;
    let mut R: ::core::ffi::c_uint = 0;
    let mut S: ::core::ffi::c_uint = 0;
    let mut T: ::core::ffi::c_uint = 0;
    let mut U: ::core::ffi::c_uint = 0;
    let mut V: ::core::ffi::c_uint = 0;
    let mut W: ::core::ffi::c_uint = 0;
    let mut X: ::core::ffi::c_uint = 0;
    let mut Y: ::core::ffi::c_uint = 0;
    let mut Z: ::core::ffi::c_uint = 0;
    *buffer2.offset(12 as ::core::ffi::c_int as isize) = (0x14 as ::core::ffi::c_int
        + ((*buffer1.offset(64 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & 92 as ::core::ffi::c_int
            | *buffer1.offset(99 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                / 3 as ::core::ffi::c_int
                & 35 as ::core::ffi::c_int)
            & *buffer4.offset(
                rol8x(
                    *buffer4.offset(
                        (*buffer1.offset(206 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                            % 21 as ::core::ffi::c_int) as isize,
                    ) as uint8_t,
                    4 as ::core::ffi::c_int,
                )
                .wrapping_rem(21 as uint32_t) as isize,
            ) as ::core::ffi::c_int))
        as ::core::ffi::c_uchar;
    *buffer1.offset(4 as ::core::ffi::c_int as isize) =
        (*buffer1.offset(99 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            / 5 as ::core::ffi::c_int
            * (*buffer1.offset(99 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                / 5 as ::core::ffi::c_int)
            * 2 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    *buffer2.offset(34 as ::core::ffi::c_int as isize) = 0xb8 as ::core::ffi::c_uchar;
    let ref mut fresh0 = *buffer1.offset(153 as ::core::ffi::c_int as isize);
    *fresh0 = (*fresh0 as ::core::ffi::c_int
        ^ *buffer2.offset(
            (*buffer1.offset(203 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 35 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            * *buffer2.offset(
                (*buffer1.offset(203 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 35 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int
            * *buffer1.offset(190 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        as ::core::ffi::c_uchar;
    let ref mut fresh1 = *buffer0.offset(3 as ::core::ffi::c_int as isize);
    *fresh1 = (*fresh1 as ::core::ffi::c_int
        - (*buffer4.offset(
            (*buffer1.offset(205 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 21 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            >> 1 as ::core::ffi::c_int
            & 80 as ::core::ffi::c_int
            | 0xe6440 as ::core::ffi::c_int)) as ::core::ffi::c_uchar;
    *buffer0.offset(16 as ::core::ffi::c_int as isize) = 0x93 as ::core::ffi::c_uchar;
    *buffer0.offset(13 as ::core::ffi::c_int as isize) = 0x62 as ::core::ffi::c_uchar;
    let ref mut fresh2 = *buffer1.offset(33 as ::core::ffi::c_int as isize);
    *fresh2 = (*fresh2 as ::core::ffi::c_int
        - (*buffer4.offset(
            (*buffer1.offset(36 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 21 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            & 0xf6 as ::core::ffi::c_int)) as ::core::ffi::c_uchar;
    tmp2 = *buffer2.offset(
        (*buffer1.offset(67 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 35 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_uint;
    *buffer2.offset(12 as ::core::ffi::c_int as isize) = 0x7 as ::core::ffi::c_uchar;
    tmp = *buffer0.offset(
        (*buffer1.offset(181 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 20 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_uint;
    let ref mut fresh3 = *buffer1.offset(2 as ::core::ffi::c_int as isize);
    *fresh3 = (*fresh3 as ::core::ffi::c_int - 3136 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    *buffer0.offset(19 as ::core::ffi::c_int as isize) = *buffer4.offset(
        (*buffer1.offset(58 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 21 as ::core::ffi::c_int) as isize,
    );
    *buffer3.offset(0 as ::core::ffi::c_int as isize) = (92 as ::core::ffi::c_int
        - *buffer2.offset(
            (*buffer1.offset(32 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 35 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int)
        as ::core::ffi::c_uchar;
    *buffer3.offset(4 as ::core::ffi::c_int as isize) = (*buffer2.offset(
        (*buffer1.offset(15 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 35 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        + 0x9e as ::core::ffi::c_int)
        as ::core::ffi::c_uchar;
    let ref mut fresh4 = *buffer1.offset(34 as ::core::ffi::c_int as isize);
    *fresh4 = (*fresh4 as ::core::ffi::c_int
        + *buffer4.offset(
            ((*buffer2.offset(
                (*buffer1.offset(15 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 35 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int
                + 0x9e as ::core::ffi::c_int
                & 0xff as ::core::ffi::c_int)
                % 21 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            / 5 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    let ref mut fresh5 = *buffer0.offset(19 as ::core::ffi::c_int as isize);
    *fresh5 = (*fresh5 as ::core::ffi::c_uint).wrapping_add(
        (0xfffffee6 as ::core::ffi::c_uint).wrapping_sub(
            (*buffer0.offset(
                (*buffer3.offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 20 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int
                >> 1 as ::core::ffi::c_int
                & 102 as ::core::ffi::c_int) as ::core::ffi::c_uint,
        ),
    ) as ::core::ffi::c_uchar as ::core::ffi::c_uchar;
    *buffer1.offset(15 as ::core::ffi::c_int as isize) = (3 as ::core::ffi::c_int
        * ((*buffer1.offset(72 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            >> (*buffer4.offset(
                (*buffer1.offset(190 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 21 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int
                & 7 as ::core::ffi::c_int)
            ^ (*buffer1.offset(72 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                << (7 as ::core::ffi::c_int
                    - (*buffer4.offset(
                        (*buffer1.offset(190 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                            % 21 as ::core::ffi::c_int) as isize,
                    ) as ::core::ffi::c_int
                        - 1 as ::core::ffi::c_int)
                    & 7 as ::core::ffi::c_int))
            - 3 as ::core::ffi::c_int
                * *buffer4.offset(
                    (*buffer1.offset(126 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        % 21 as ::core::ffi::c_int) as isize,
                ) as ::core::ffi::c_int)
        ^ *buffer1.offset(15 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        as ::core::ffi::c_uchar;
    let ref mut fresh6 = *buffer0.offset(15 as ::core::ffi::c_int as isize);
    *fresh6 = (*fresh6 as ::core::ffi::c_int
        ^ *buffer2.offset(
            (*buffer1.offset(181 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 35 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            * *buffer2.offset(
                (*buffer1.offset(181 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 35 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int
            * *buffer2.offset(
                (*buffer1.offset(181 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 35 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    let ref mut fresh7 = *buffer2.offset(4 as ::core::ffi::c_int as isize);
    *fresh7 = (*fresh7 as ::core::ffi::c_int
        ^ *buffer1.offset(202 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            / 3 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    A = (92 as ::core::ffi::c_int
        - *buffer0.offset(
            (*buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 20 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int) as ::core::ffi::c_uint;
    E = A & 0xc6 as ::core::ffi::c_uint
        | (!(*buffer1.offset(105 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            & 0xc6 as ::core::ffi::c_int) as ::core::ffi::c_uint
        | A & !(*buffer1.offset(105 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            as ::core::ffi::c_uint;
    let ref mut fresh8 = *buffer2.offset(1 as ::core::ffi::c_int as isize);
    *fresh8 = (*fresh8 as ::core::ffi::c_uint).wrapping_add(E.wrapping_mul(E).wrapping_mul(E))
        as ::core::ffi::c_uchar as ::core::ffi::c_uchar;
    let ref mut fresh9 = *buffer0.offset(19 as ::core::ffi::c_int as isize);
    *fresh9 = (*fresh9 as ::core::ffi::c_int
        ^ (224 as ::core::ffi::c_int
            | *buffer4.offset(
                (*buffer1.offset(92 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 21 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int
                & 27 as ::core::ffi::c_int)
            * *buffer2.offset(
                (*buffer1.offset(41 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 35 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int
            / 3 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    let ref mut fresh10 = *buffer1.offset(140 as ::core::ffi::c_int as isize);
    *fresh10 = (*fresh10 as uint32_t).wrapping_add(weird_ror8(
        92 as uint8_t,
        *buffer1.offset(5 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & 7 as ::core::ffi::c_int,
    )) as ::core::ffi::c_uchar as ::core::ffi::c_uchar;
    let ref mut fresh11 = *buffer2.offset(12 as ::core::ffi::c_int as isize);
    *fresh11 = (*fresh11 as ::core::ffi::c_int
        + ((!(*buffer1.offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            ^ *buffer2.offset(
                (*buffer1.offset(12 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 35 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int
            | *buffer1.offset(182 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            & 192 as ::core::ffi::c_int
            | (!(*buffer1.offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                ^ *buffer2.offset(
                    (*buffer1.offset(12 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        % 35 as ::core::ffi::c_int) as isize,
                ) as ::core::ffi::c_int)
                & *buffer1.offset(182 as ::core::ffi::c_int as isize) as ::core::ffi::c_int))
        as ::core::ffi::c_uchar;
    let ref mut fresh12 = *buffer1.offset(36 as ::core::ffi::c_int as isize);
    *fresh12 = (*fresh12 as ::core::ffi::c_int + 125 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    *buffer1.offset(124 as ::core::ffi::c_int as isize) = rol8x(
        ((74 as ::core::ffi::c_int
            & *buffer1.offset(138 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            | (74 as ::core::ffi::c_int
                | *buffer1.offset(138 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                & *buffer0.offset(15 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            & *buffer0.offset(
                (*buffer1.offset(43 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 20 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int
            | (74 as ::core::ffi::c_int
                & *buffer1.offset(138 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                | (74 as ::core::ffi::c_int
                    | *buffer1.offset(138 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                    & *buffer0.offset(15 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                | *buffer0.offset(
                    (*buffer1.offset(43 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        % 20 as ::core::ffi::c_int) as isize,
                ) as ::core::ffi::c_int)
                & 95 as ::core::ffi::c_int) as uint8_t,
        4 as ::core::ffi::c_int,
    ) as ::core::ffi::c_uchar;
    *buffer3.offset(8 as ::core::ffi::c_int as isize) = ((*buffer0.offset(
        (*buffer3.offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 20 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        & 95 as ::core::ffi::c_int
        & (*buffer4.offset(
            (*buffer1.offset(68 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 21 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            & 46 as ::core::ffi::c_int)
            << 1 as ::core::ffi::c_int
        | 16 as ::core::ffi::c_int)
        ^ 92 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar;
    A = (*buffer1.offset(177 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        + *buffer4.offset(
            (*buffer1.offset(79 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 21 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int) as ::core::ffi::c_uint;
    D = (A >> 1 as ::core::ffi::c_int
        | (3 as ::core::ffi::c_int
            * *buffer1.offset(148 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            / 5 as ::core::ffi::c_int) as ::core::ffi::c_uint)
        & *buffer2.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint
        | A >> 1 as ::core::ffi::c_int
            & (3 as ::core::ffi::c_int
                * *buffer1.offset(148 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                / 5 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    *buffer3.offset(12 as ::core::ffi::c_int as isize) =
        (-(34 as ::core::ffi::c_int) as ::core::ffi::c_uint).wrapping_sub(D)
            as ::core::ffi::c_uchar;
    A = (8 as ::core::ffi::c_int
        - (*buffer2.offset(22 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & 7 as ::core::ffi::c_int)) as ::core::ffi::c_uint;
    B = (*buffer1.offset(33 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        >> (A & 7 as ::core::ffi::c_uint)) as ::core::ffi::c_uint;
    C = ((*buffer1.offset(33 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        << (*buffer2.offset(22 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & 7 as ::core::ffi::c_int)) as ::core::ffi::c_uint;
    let ref mut fresh13 = *buffer2.offset(16 as ::core::ffi::c_int as isize);
    *fresh13 = (*fresh13 as ::core::ffi::c_uint).wrapping_add(
        ((*buffer2.offset(
            (*buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 35 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            & 159 as ::core::ffi::c_int
            | *buffer0.offset(
                (*buffer3.offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 20 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int
            | 8 as ::core::ffi::c_int) as ::core::ffi::c_uint)
            .wrapping_sub(B ^ C | 128 as ::core::ffi::c_uint),
    ) as ::core::ffi::c_uchar as ::core::ffi::c_uchar;
    let ref mut fresh14 = *buffer0.offset(14 as ::core::ffi::c_int as isize);
    *fresh14 = (*fresh14 as ::core::ffi::c_int
        ^ *buffer2.offset(
            (*buffer3.offset(12 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 35 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    A = weird_rol8(
        *buffer4.offset(
            (*buffer0.offset(
                (*buffer1.offset(201 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 20 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int
                % 21 as ::core::ffi::c_int) as isize,
        ) as uint8_t,
        (*buffer2.offset(
            (*buffer1.offset(112 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 35 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int)
            << 1 as ::core::ffi::c_int
            & 7 as ::core::ffi::c_int,
    ) as ::core::ffi::c_uint;
    D = (*buffer0.offset(
        (*buffer1.offset(208 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 20 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        & 131 as ::core::ffi::c_int
        | *buffer0.offset(
            (*buffer1.offset(164 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 20 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            & 124 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    let ref mut fresh15 = *buffer1.offset(19 as ::core::ffi::c_int as isize);
    *fresh15 = (*fresh15 as ::core::ffi::c_uint).wrapping_add(
        A & D.wrapping_div(5 as ::core::ffi::c_uint)
            | (A | D.wrapping_div(5 as ::core::ffi::c_uint)) & 37 as ::core::ffi::c_uint,
    ) as ::core::ffi::c_uchar as ::core::ffi::c_uchar;
    *buffer2.offset(8 as ::core::ffi::c_int as isize) = weird_ror8(
        140 as uint8_t,
        (*buffer4.offset(
            (*buffer1.offset(45 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 21 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            + 92 as ::core::ffi::c_int)
            * (*buffer4.offset(
                (*buffer1.offset(45 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 21 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int
                + 92 as ::core::ffi::c_int)
            & 7 as ::core::ffi::c_int,
    ) as ::core::ffi::c_uchar;
    *buffer1.offset(190 as ::core::ffi::c_int as isize) = 56 as ::core::ffi::c_uchar;
    let ref mut fresh16 = *buffer2.offset(8 as ::core::ffi::c_int as isize);
    *fresh16 = (*fresh16 as ::core::ffi::c_int
        ^ *buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        as ::core::ffi::c_uchar;
    *buffer1.offset(53 as ::core::ffi::c_int as isize) = !((*buffer0.offset(
        (*buffer1.offset(83 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 20 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        | 204 as ::core::ffi::c_int)
        / 5 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar;
    let ref mut fresh17 = *buffer0.offset(13 as ::core::ffi::c_int as isize);
    *fresh17 = (*fresh17 as ::core::ffi::c_int
        + *buffer0.offset(
            (*buffer1.offset(41 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 20 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    *buffer0.offset(10 as ::core::ffi::c_int as isize) = ((*buffer2.offset(
        (*buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 35 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        & *buffer1.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        | (*buffer2.offset(
            (*buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 35 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            | *buffer1.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            & *buffer3.offset(12 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        / 15 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar;
    A = ((56 as ::core::ffi::c_int
        | *buffer4.offset(
            (*buffer1.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 21 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            & 68 as ::core::ffi::c_int
        | *buffer2.offset(
            (*buffer3.offset(8 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 35 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int)
        & 42 as ::core::ffi::c_int
        | (*buffer4.offset(
            (*buffer1.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 21 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            & 68 as ::core::ffi::c_int
            | 56 as ::core::ffi::c_int)
            & *buffer2.offset(
                (*buffer3.offset(8 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 35 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int) as ::core::ffi::c_uint;
    *buffer3.offset(16 as ::core::ffi::c_int as isize) =
        A.wrapping_mul(A).wrapping_add(110 as ::core::ffi::c_uint) as ::core::ffi::c_uchar;
    *buffer3.offset(20 as ::core::ffi::c_int as isize) = (202 as ::core::ffi::c_int
        - *buffer3.offset(16 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        as ::core::ffi::c_uchar;
    *buffer3.offset(24 as ::core::ffi::c_int as isize) =
        *buffer1.offset(151 as ::core::ffi::c_int as isize);
    let ref mut fresh18 = *buffer2.offset(13 as ::core::ffi::c_int as isize);
    *fresh18 = (*fresh18 as ::core::ffi::c_int
        ^ *buffer4.offset(
            (*buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 21 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    B = (*buffer2.offset(
        (*buffer1.offset(179 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 35 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        - 38 as ::core::ffi::c_int
        & 177 as ::core::ffi::c_int
        | *buffer3.offset(12 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & 177 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    C = (*buffer2.offset(
        (*buffer1.offset(179 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 35 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        - 38 as ::core::ffi::c_int
        & *buffer3.offset(12 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    *buffer3.offset(28 as ::core::ffi::c_int as isize) = (30 as ::core::ffi::c_uint)
        .wrapping_add((B | C).wrapping_mul(B | C))
        as ::core::ffi::c_uchar;
    *buffer3.offset(32 as ::core::ffi::c_int as isize) =
        (*buffer3.offset(28 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            + 62 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    A = ((*buffer3.offset(20 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        + (*buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & 74 as ::core::ffi::c_int)
        | !(*buffer4.offset(
            (*buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 21 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int))
        & 121 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    B = (*buffer3.offset(20 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        + (*buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & 74 as ::core::ffi::c_int)
        & !(*buffer4.offset(
            (*buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 21 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int)) as ::core::ffi::c_uint;
    tmp3 = A | B;
    C = ((A | B) ^ 0xffffffa6 as ::core::ffi::c_uint
        | *buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
        & 4 as ::core::ffi::c_uint
        | ((A | B) ^ 0xffffffa6 as ::core::ffi::c_uint)
            & *buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint;
    *buffer1.offset(47 as ::core::ffi::c_int as isize) = ((*buffer2.offset(
        (*buffer1.offset(89 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 35 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_uint)
        .wrapping_add(C)
        ^ *buffer1.offset(47 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
        as ::core::ffi::c_uchar;
    *buffer3.offset(36 as ::core::ffi::c_int as isize) = ((rol8(
        (tmp & 179 as ::core::ffi::c_uint).wrapping_add(68 as ::core::ffi::c_uint) as uint8_t,
        2 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int
        & *buffer0.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        as ::core::ffi::c_uint
        | tmp2
            & !(*buffer0.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                as ::core::ffi::c_uint)
        .wrapping_sub(15 as ::core::ffi::c_uint)
        as ::core::ffi::c_uchar;
    let ref mut fresh19 = *buffer1.offset(123 as ::core::ffi::c_int as isize);
    *fresh19 = (*fresh19 as ::core::ffi::c_int ^ 221 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    A = (*buffer4.offset(
        (*buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 21 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        / 3 as ::core::ffi::c_int
        - *buffer2.offset(
            (*buffer3.offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 35 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int) as ::core::ffi::c_uint;
    C = ((*buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        & 163 as ::core::ffi::c_int)
        + 92 as ::core::ffi::c_int
        & 246 as ::core::ffi::c_int
        | *buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & 92 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    E = (C | *buffer3.offset(24 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
        & 54 as ::core::ffi::c_uint
        | C & *buffer3.offset(24 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint;
    *buffer3.offset(40 as ::core::ffi::c_int as isize) = A.wrapping_sub(E) as ::core::ffi::c_uchar;
    *buffer3.offset(44 as ::core::ffi::c_int as isize) = (tmp3
        ^ 81 as ::core::ffi::c_uint
        ^ ((*buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            >> 1 as ::core::ffi::c_int
            & 101 as ::core::ffi::c_int)
            + 26 as ::core::ffi::c_int) as ::core::ffi::c_uint)
        as ::core::ffi::c_uchar;
    *buffer3.offset(48 as ::core::ffi::c_int as isize) = (*buffer2.offset(
        (*buffer3.offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 35 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        & 27 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar;
    *buffer3.offset(52 as ::core::ffi::c_int as isize) = 27 as ::core::ffi::c_uchar;
    *buffer3.offset(56 as ::core::ffi::c_int as isize) = 199 as ::core::ffi::c_uchar;
    *buffer3.offset(64 as ::core::ffi::c_int as isize) = (*buffer3
        .offset(4 as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int
        + ((((*buffer3.offset(40 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            | *buffer3.offset(24 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            & 177 as ::core::ffi::c_int
            | *buffer3.offset(40 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & *buffer3.offset(24 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            & (*buffer4.offset(
                (*buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 20 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int
                & 177 as ::core::ffi::c_int
                | 176 as ::core::ffi::c_int
                | *buffer4.offset(
                    (*buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        % 21 as ::core::ffi::c_int) as isize,
                ) as ::core::ffi::c_int
                    & !(3 as ::core::ffi::c_int))
            | ((*buffer3.offset(40 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & *buffer3.offset(24 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                | (*buffer3.offset(40 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    | *buffer3.offset(24 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                    & 177 as ::core::ffi::c_int)
                & 199 as ::core::ffi::c_int
                | ((*buffer4.offset(
                    (*buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        % 21 as ::core::ffi::c_int) as isize,
                ) as ::core::ffi::c_int
                    & 1 as ::core::ffi::c_int)
                    + 176 as ::core::ffi::c_int
                    | *buffer4.offset(
                        (*buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                            % 21 as ::core::ffi::c_int) as isize,
                    ) as ::core::ffi::c_int
                        & !(3 as ::core::ffi::c_int))
                    & *buffer3.offset(56 as ::core::ffi::c_int as isize) as ::core::ffi::c_int))
            & !(*buffer3.offset(52 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            | *buffer3.offset(48 as ::core::ffi::c_int as isize) as ::core::ffi::c_int))
        as ::core::ffi::c_uchar;
    let ref mut fresh20 = *buffer2.offset(33 as ::core::ffi::c_int as isize);
    *fresh20 = (*fresh20 as ::core::ffi::c_int
        ^ *buffer1.offset(26 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        as ::core::ffi::c_uchar;
    let ref mut fresh21 = *buffer1.offset(106 as ::core::ffi::c_int as isize);
    *fresh21 = (*fresh21 as ::core::ffi::c_int
        ^ (*buffer3.offset(20 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            ^ 133 as ::core::ffi::c_int)) as ::core::ffi::c_uchar;
    *buffer2.offset(30 as ::core::ffi::c_int as isize) =
        (*buffer3.offset(64 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            / 3 as ::core::ffi::c_int
            - (275 as ::core::ffi::c_int
                | *buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    & 247 as ::core::ffi::c_int)
            ^ *buffer0.offset(
                (*buffer1.offset(122 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 20 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    *buffer1.offset(22 as ::core::ffi::c_int as isize) = (*buffer2.offset(
        (*buffer1.offset(90 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 35 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        & 95 as ::core::ffi::c_int
        | 68 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar;
    A = (*buffer4.offset(
        (*buffer3.offset(36 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 21 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        & 184 as ::core::ffi::c_int
        | *buffer2.offset(
            (*buffer3.offset(44 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 35 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            & !(184 as ::core::ffi::c_int)) as ::core::ffi::c_uint;
    let ref mut fresh22 = *buffer2.offset(18 as ::core::ffi::c_int as isize);
    *fresh22 = (*fresh22 as ::core::ffi::c_uint)
        .wrapping_add(A.wrapping_mul(A).wrapping_mul(A) >> 1 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar as ::core::ffi::c_uchar;
    let ref mut fresh23 = *buffer2.offset(5 as ::core::ffi::c_int as isize);
    *fresh23 = (*fresh23 as ::core::ffi::c_int
        - *buffer4.offset(
            (*buffer1.offset(92 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 21 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    A = ((*buffer1.offset(41 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        & !(24 as ::core::ffi::c_int)
        | *buffer2.offset(
            (*buffer1.offset(183 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 35 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            & 24 as ::core::ffi::c_int)
        & *buffer3.offset(16 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            + 53 as ::core::ffi::c_int
        | *buffer3.offset(20 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & *buffer2.offset(
                (*buffer3.offset(20 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 35 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int) as ::core::ffi::c_uint;
    B = (*buffer1.offset(17 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        & !(*buffer3.offset(44 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        | *buffer0.offset(
            (*buffer1.offset(59 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 20 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            & *buffer3.offset(44 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    let ref mut fresh24 = *buffer2.offset(18 as ::core::ffi::c_int as isize);
    *fresh24 = (*fresh24 as ::core::ffi::c_uint ^ A.wrapping_mul(B)) as ::core::ffi::c_uchar;
    A = (weird_ror8(
        *buffer1.offset(11 as ::core::ffi::c_int as isize) as uint8_t,
        *buffer2.offset(
            (*buffer1.offset(28 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 35 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            & 7 as ::core::ffi::c_int,
    ) & 7 as uint32_t) as ::core::ffi::c_uint;
    B = ((*buffer0.offset(
        (*buffer1.offset(93 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 20 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        & !(*buffer0.offset(14 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        | *buffer0.offset(14 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & 150 as ::core::ffi::c_int)
        & !(28 as ::core::ffi::c_int)
        | *buffer1.offset(7 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & 28 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    *buffer2.offset(22 as ::core::ffi::c_int as isize) = (((B as uint32_t
        | weird_rol8(
            *buffer2.offset(
                (*buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 35 as ::core::ffi::c_int) as isize,
            ) as uint8_t,
            A as ::core::ffi::c_int,
        ))
        & *buffer2.offset(33 as ::core::ffi::c_int as isize) as uint32_t
        | B as uint32_t
            & weird_rol8(
                *buffer2.offset(
                    (*buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        % 35 as ::core::ffi::c_int) as isize,
                ) as uint8_t,
                A as ::core::ffi::c_int,
            ))
    .wrapping_add(74 as uint32_t)
        & 0xff as uint32_t)
        as ::core::ffi::c_uchar;
    A = *buffer4.offset(
        ((*buffer0.offset(
            (*buffer1.offset(39 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 20 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            ^ 217 as ::core::ffi::c_int)
            % 21 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_uint;
    let ref mut fresh25 = *buffer0.offset(15 as ::core::ffi::c_int as isize);
    *fresh25 = (*fresh25 as ::core::ffi::c_uint).wrapping_sub(
        ((*buffer3.offset(20 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            | *buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            & 214 as ::core::ffi::c_int
            | *buffer3.offset(20 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & *buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            as ::core::ffi::c_uint
            & A
            | (((*buffer3.offset(20 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                | *buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                & 214 as ::core::ffi::c_int
                | *buffer3.offset(20 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    & *buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                as ::core::ffi::c_uint
                | A)
                & *buffer3.offset(32 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint,
    ) as ::core::ffi::c_uchar as ::core::ffi::c_uchar;
    B = ((*buffer2.offset(
        (*buffer1.offset(57 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 35 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        & *buffer0.offset(
            (*buffer3.offset(64 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 20 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
        | (*buffer0.offset(
            (*buffer3.offset(64 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 20 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            | *buffer2.offset(
                (*buffer1.offset(57 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 35 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int)
            & 95 as ::core::ffi::c_int
        | *buffer3.offset(64 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & 45 as ::core::ffi::c_int
        | 82 as ::core::ffi::c_int)
        & 32 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    C = ((*buffer2.offset(
        (*buffer1.offset(57 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 35 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        & *buffer0.offset(
            (*buffer3.offset(64 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 20 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
        | (*buffer2.offset(
            (*buffer1.offset(57 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 35 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            | *buffer0.offset(
                (*buffer3.offset(64 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 20 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int)
            & 95 as ::core::ffi::c_int)
        & (*buffer3.offset(64 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & 45 as ::core::ffi::c_int
            | 82 as ::core::ffi::c_int)) as ::core::ffi::c_uint;
    D = (*buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        / 3 as ::core::ffi::c_int
        - (*buffer3.offset(64 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            | *buffer1.offset(22 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        ^ *buffer3.offset(28 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            + 62 as ::core::ffi::c_int) as ::core::ffi::c_uint
        ^ (B | C);
    T = *buffer0
        .offset((D & 0xff as ::core::ffi::c_uint).wrapping_rem(20 as ::core::ffi::c_uint) as isize)
        as ::core::ffi::c_uint;
    *buffer3.offset(68 as ::core::ffi::c_int as isize) = (*buffer0.offset(
        (*buffer1.offset(99 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 20 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        * *buffer0.offset(
            (*buffer1.offset(99 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 20 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
        * *buffer0.offset(
            (*buffer1.offset(99 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 20 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
        * *buffer0.offset(
            (*buffer1.offset(99 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 20 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
        | *buffer2.offset(
            (*buffer3.offset(64 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 35 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int)
        as ::core::ffi::c_uchar;
    U = *buffer0.offset(
        (*buffer1.offset(50 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 20 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_uint;
    W = *buffer2.offset(
        (*buffer1.offset(138 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 35 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_uint;
    X = *buffer4.offset(
        (*buffer1.offset(39 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 21 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_uint;
    Y = *buffer0.offset(
        (*buffer1.offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 20 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_uint;
    Z = *buffer4.offset(
        (*buffer1.offset(202 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 21 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_uint;
    V = *buffer0.offset(
        (*buffer1.offset(151 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 20 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_uint;
    S = *buffer2.offset(
        (*buffer1.offset(14 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 35 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_uint;
    R = *buffer0.offset(
        (*buffer1.offset(145 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 20 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_uint;
    A = (*buffer2.offset(
        (*buffer3.offset(68 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 35 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        & *buffer0.offset(
            (*buffer1.offset(209 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 20 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
        | (*buffer2.offset(
            (*buffer3.offset(68 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 35 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            | *buffer0.offset(
                (*buffer1.offset(209 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 20 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int)
            & 24 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    B = weird_rol8(
        *buffer4.offset(
            (*buffer1.offset(127 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 21 as ::core::ffi::c_int) as isize,
        ) as uint8_t,
        *buffer2.offset(
            (*buffer3.offset(68 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 35 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            & 7 as ::core::ffi::c_int,
    ) as ::core::ffi::c_uint;
    C = A & *buffer0.offset(10 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint
        | B & !(*buffer0.offset(10 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            as ::core::ffi::c_uint;
    D = (7 as ::core::ffi::c_int
        ^ (*buffer4.offset(
            (*buffer2.offset(
                (*buffer3.offset(36 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 35 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int
                % 21 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int)
            << 1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    *buffer3.offset(72 as ::core::ffi::c_int as isize) = (C & 71 as ::core::ffi::c_uint
        | D & !(71 as ::core::ffi::c_int) as ::core::ffi::c_uint)
        as ::core::ffi::c_uchar;
    let ref mut fresh26 = *buffer2.offset(2 as ::core::ffi::c_int as isize);
    *fresh26 = (*fresh26 as ::core::ffi::c_int
        + (((*buffer0.offset(
            (*buffer3.offset(20 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 20 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int)
            << 1 as ::core::ffi::c_int
            & 159 as ::core::ffi::c_int
            | *buffer4.offset(
                (*buffer1.offset(190 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 21 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int
                & !(159 as ::core::ffi::c_int))
            & ((*buffer4.offset(
                (*buffer3.offset(64 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 21 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int
                & 110 as ::core::ffi::c_int
                | *buffer0.offset(
                    (*buffer1.offset(25 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        % 20 as ::core::ffi::c_int) as isize,
                ) as ::core::ffi::c_int
                    & !(110 as ::core::ffi::c_int))
                & !(150 as ::core::ffi::c_int)
                | *buffer1.offset(25 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    & 150 as ::core::ffi::c_int))) as ::core::ffi::c_uchar;
    let ref mut fresh27 = *buffer2.offset(14 as ::core::ffi::c_int as isize);
    *fresh27 = (*fresh27 as ::core::ffi::c_int
        - (*buffer2.offset(
            (*buffer3.offset(20 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 35 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            & (*buffer3.offset(72 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                ^ *buffer2.offset(
                    (*buffer1.offset(100 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        % 35 as ::core::ffi::c_int) as isize,
                ) as ::core::ffi::c_int)
            & !(34 as ::core::ffi::c_int)
            | *buffer1.offset(97 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & 34 as ::core::ffi::c_int)) as ::core::ffi::c_uchar;
    *buffer0.offset(17 as ::core::ffi::c_int as isize) = 115 as ::core::ffi::c_uchar;
    let ref mut fresh28 = *buffer1.offset(23 as ::core::ffi::c_int as isize);
    *fresh28 = (*fresh28 as ::core::ffi::c_int
        ^ (((*buffer4.offset(
            (*buffer1.offset(17 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 21 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            | *buffer0.offset(
                (*buffer3.offset(20 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 20 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int)
            & *buffer3.offset(72 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            | *buffer4.offset(
                (*buffer1.offset(17 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 21 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int
                & *buffer0.offset(
                    (*buffer3.offset(20 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        % 20 as ::core::ffi::c_int) as isize,
                ) as ::core::ffi::c_int)
            & *buffer1.offset(50 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                / 3 as ::core::ffi::c_int
            | ((*buffer4.offset(
                (*buffer1.offset(17 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 21 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int
                | *buffer0.offset(
                    (*buffer3.offset(20 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        % 20 as ::core::ffi::c_int) as isize,
                ) as ::core::ffi::c_int)
                & *buffer3.offset(72 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                | *buffer4.offset(
                    (*buffer1.offset(17 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        % 21 as ::core::ffi::c_int) as isize,
                ) as ::core::ffi::c_int
                    & *buffer0.offset(
                        (*buffer3.offset(20 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                            % 20 as ::core::ffi::c_int) as isize,
                    ) as ::core::ffi::c_int
                | *buffer1.offset(50 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    / 3 as ::core::ffi::c_int)
                & 246 as ::core::ffi::c_int)
            << 1 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    *buffer0.offset(13 as ::core::ffi::c_int as isize) = ((((*buffer0.offset(
        (*buffer3.offset(40 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 20 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        | *buffer1.offset(10 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        & 82 as ::core::ffi::c_int
        | *buffer0.offset(
            (*buffer3.offset(40 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 20 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            & *buffer1.offset(10 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        & 209 as ::core::ffi::c_int
        | (*buffer0.offset(
            (*buffer1.offset(39 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 20 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int)
            << 1 as ::core::ffi::c_int
            & 46 as ::core::ffi::c_int)
        >> 1 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar;
    let ref mut fresh29 = *buffer2.offset(33 as ::core::ffi::c_int as isize);
    *fresh29 = (*fresh29 as ::core::ffi::c_int
        - (*buffer1.offset(113 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & 9 as ::core::ffi::c_int)) as ::core::ffi::c_uchar;
    let ref mut fresh30 = *buffer2.offset(28 as ::core::ffi::c_int as isize);
    *fresh30 = (*fresh30 as ::core::ffi::c_int
        - ((2 as ::core::ffi::c_int
            | *buffer1.offset(110 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & 222 as ::core::ffi::c_int)
            >> 1 as ::core::ffi::c_int
            & !(223 as ::core::ffi::c_int)
            | *buffer3.offset(20 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & 223 as ::core::ffi::c_int)) as ::core::ffi::c_uchar;
    J = weird_rol8(
        (V | Z) as uint8_t,
        (U & 7 as ::core::ffi::c_uint) as ::core::ffi::c_int,
    ) as ::core::ffi::c_uint;
    A = *buffer2.offset(16 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint & T
        | W & !(*buffer2.offset(16 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            as ::core::ffi::c_uint;
    B = (*buffer1.offset(33 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        & 17 as ::core::ffi::c_int) as ::core::ffi::c_uint
        | X & !(17 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    E = (Y | A.wrapping_add(B).wrapping_div(5 as ::core::ffi::c_uint)) & 147 as ::core::ffi::c_uint
        | Y & A.wrapping_add(B).wrapping_div(5 as ::core::ffi::c_uint);
    M = (*buffer3.offset(40 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        & *buffer4.offset(
            ((*buffer3.offset(8 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
                .wrapping_add(J)
                .wrapping_add(E)
                & 0xff as ::core::ffi::c_uint)
                .wrapping_rem(21 as ::core::ffi::c_uint) as isize,
        ) as ::core::ffi::c_int
        | (*buffer3.offset(40 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            | *buffer4.offset(
                ((*buffer3.offset(8 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
                    .wrapping_add(J)
                    .wrapping_add(E)
                    & 0xff as ::core::ffi::c_uint)
                    .wrapping_rem(21 as ::core::ffi::c_uint) as isize,
            ) as ::core::ffi::c_int)
            & *buffer2.offset(23 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    *buffer0.offset(15 as ::core::ffi::c_int as isize) = ((*buffer4.offset(
        (*buffer3.offset(20 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 21 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        - 48 as ::core::ffi::c_int
        & !(*buffer1.offset(184 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        | *buffer4.offset(
            (*buffer3.offset(20 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 21 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            - 48 as ::core::ffi::c_int
            & 189 as ::core::ffi::c_int
        | 189 as ::core::ffi::c_int
            & !(*buffer1.offset(184 as ::core::ffi::c_int as isize) as ::core::ffi::c_int))
        as ::core::ffi::c_uint
        & M.wrapping_mul(M).wrapping_mul(M))
        as ::core::ffi::c_uchar;
    let ref mut fresh31 = *buffer2.offset(22 as ::core::ffi::c_int as isize);
    *fresh31 = (*fresh31 as ::core::ffi::c_int
        + *buffer1.offset(183 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        as ::core::ffi::c_uchar;
    *buffer3.offset(76 as ::core::ffi::c_int as isize) = (3 as ::core::ffi::c_int
        * *buffer4.offset(
            (*buffer1.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 21 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
        ^ *buffer3.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        as ::core::ffi::c_uchar;
    A = *buffer2.offset(
        ((*buffer3.offset(8 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
            .wrapping_add(J.wrapping_add(E))
            & 0xff as ::core::ffi::c_uint)
            .wrapping_rem(35 as ::core::ffi::c_uint) as isize,
    ) as ::core::ffi::c_uint;
    F = (*buffer4.offset(
        (*buffer1.offset(178 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 21 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_uint
        & A
        | (*buffer4.offset(
            (*buffer1.offset(178 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 21 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_uint
            | A)
            & 209 as ::core::ffi::c_uint)
        .wrapping_mul(*buffer0.offset(
            (*buffer1.offset(13 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 20 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_uint)
        .wrapping_mul(
            (*buffer4.offset(
                (*buffer1.offset(26 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 21 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int
                >> 1 as ::core::ffi::c_int) as ::core::ffi::c_uint,
        );
    G = F
        .wrapping_add(0x733ffff9 as ::core::ffi::c_int as ::core::ffi::c_uint)
        .wrapping_mul(198 as ::core::ffi::c_uint)
        .wrapping_sub(
            F.wrapping_add(0x733ffff9 as ::core::ffi::c_int as ::core::ffi::c_uint)
                .wrapping_mul(396 as ::core::ffi::c_uint)
                .wrapping_add(212 as ::core::ffi::c_uint)
                & 212 as ::core::ffi::c_uint,
        )
        .wrapping_add(85 as ::core::ffi::c_uint);
    *buffer3.offset(80 as ::core::ffi::c_int as isize) =
        (*buffer3.offset(36 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
            .wrapping_add(G ^ 148 as ::core::ffi::c_uint)
            .wrapping_add((G ^ 107 as ::core::ffi::c_uint) << 1 as ::core::ffi::c_int)
            .wrapping_sub(127 as ::core::ffi::c_uint) as ::core::ffi::c_uchar;
    *buffer3.offset(84 as ::core::ffi::c_int as isize) = (*buffer2.offset(
        (*buffer3.offset(64 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 35 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        & 245 as ::core::ffi::c_int
        | *buffer2.offset(
            (*buffer3.offset(20 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 35 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            & 10 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar;
    A = (*buffer0.offset(
        (*buffer3.offset(68 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 20 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        | 81 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    let ref mut fresh32 = *buffer2.offset(18 as ::core::ffi::c_int as isize);
    *fresh32 = (*fresh32 as ::core::ffi::c_uint).wrapping_sub(
        A.wrapping_mul(A).wrapping_mul(A)
            & !(*buffer0.offset(15 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                as ::core::ffi::c_uint
            | (*buffer3.offset(80 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                / 15 as ::core::ffi::c_int
                & *buffer0.offset(15 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
    ) as ::core::ffi::c_uchar as ::core::ffi::c_uchar;
    *buffer3.offset(88 as ::core::ffi::c_int as isize) = (*buffer3
        .offset(8 as ::core::ffi::c_int as isize)
        as ::core::ffi::c_uint)
        .wrapping_add(J)
        .wrapping_add(E)
        .wrapping_sub(*buffer0.offset(
            (*buffer1.offset(160 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 20 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_uint)
        .wrapping_add(
            (*buffer4.offset(
                (*buffer0.offset(
                    ((*buffer3.offset(8 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
                        .wrapping_add(J)
                        .wrapping_add(E)
                        & 255 as ::core::ffi::c_uint)
                        .wrapping_rem(20 as ::core::ffi::c_uint) as isize,
                ) as ::core::ffi::c_int
                    % 21 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int
                / 3 as ::core::ffi::c_int) as ::core::ffi::c_uint,
        ) as ::core::ffi::c_uchar;
    B = (R ^ *buffer3.offset(72 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
        & !(198 as ::core::ffi::c_int) as ::core::ffi::c_uint
        | S.wrapping_mul(S) & 198 as ::core::ffi::c_uint;
    F = (*buffer4.offset(
        (*buffer1.offset(69 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 21 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        & *buffer1.offset(172 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        as ::core::ffi::c_uint
        | (*buffer4.offset(
            (*buffer1.offset(69 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 21 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            | *buffer1.offset(172 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            as ::core::ffi::c_uint
            & (*buffer3.offset(12 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
                .wrapping_sub(B)
                .wrapping_add(77 as ::core::ffi::c_uint);
    *buffer0.offset(16 as ::core::ffi::c_int as isize) = (147 as ::core::ffi::c_uint).wrapping_sub(
        *buffer3.offset(72 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint
            & (F & 251 as ::core::ffi::c_uint | 1 as ::core::ffi::c_uint)
            | (F & 250 as ::core::ffi::c_uint
                | *buffer3.offset(72 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
                & 198 as ::core::ffi::c_uint,
    ) as ::core::ffi::c_uchar;
    C = (*buffer4.offset(
        (*buffer1.offset(168 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 21 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        & *buffer0.offset(
            (*buffer1.offset(29 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 20 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
        & 7 as ::core::ffi::c_int
        | (*buffer4.offset(
            (*buffer1.offset(168 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 21 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            | *buffer0.offset(
                (*buffer1.offset(29 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 20 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int)
            & 6 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    F = (*buffer4.offset(
        (*buffer1.offset(155 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 21 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        & *buffer1.offset(105 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        | (*buffer4.offset(
            (*buffer1.offset(155 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 21 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            | *buffer1.offset(105 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            & 141 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    let ref mut fresh33 = *buffer0.offset(3 as ::core::ffi::c_int as isize);
    *fresh33 = (*fresh33 as ::core::ffi::c_int
        - *buffer4.offset(
            weird_rol32(F as uint8_t, C as ::core::ffi::c_int).wrapping_rem(21 as uint32_t)
                as isize,
        ) as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    *buffer1.offset(5 as ::core::ffi::c_int as isize) =
        (weird_ror8(
            *buffer0.offset(12 as ::core::ffi::c_int as isize) as uint8_t,
            *buffer0.offset(
                (*buffer1.offset(61 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 20 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int
                / 5 as ::core::ffi::c_int
                & 7 as ::core::ffi::c_int,
        ) ^ (!(*buffer2.offset(
            (*buffer3.offset(84 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 35 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int) as uint32_t
            & 0xffffffff as uint32_t)
            .wrapping_div(5 as uint32_t)) as ::core::ffi::c_uchar;
    let ref mut fresh34 = *buffer1.offset(198 as ::core::ffi::c_int as isize);
    *fresh34 = (*fresh34 as ::core::ffi::c_int
        + *buffer1.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        as ::core::ffi::c_uchar;
    A = (162 as ::core::ffi::c_int
        | *buffer2.offset(
            (*buffer3.offset(64 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 35 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int) as ::core::ffi::c_uint;
    let ref mut fresh35 = *buffer1.offset(164 as ::core::ffi::c_int as isize);
    *fresh35 = (*fresh35 as ::core::ffi::c_uint)
        .wrapping_add(A.wrapping_mul(A).wrapping_div(5 as ::core::ffi::c_uint))
        as ::core::ffi::c_uchar as ::core::ffi::c_uchar;
    G = weird_ror8(
        139 as uint8_t,
        *buffer3.offset(80 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & 7 as ::core::ffi::c_int,
    ) as ::core::ffi::c_uint;
    C = (*buffer4.offset(
        (*buffer3.offset(64 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 21 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        * *buffer4.offset(
            (*buffer3.offset(64 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 21 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
        * *buffer4.offset(
            (*buffer3.offset(64 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 21 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
        & 95 as ::core::ffi::c_int
        | *buffer0.offset(
            (*buffer3.offset(40 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 20 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            & !(95 as ::core::ffi::c_int)) as ::core::ffi::c_uint;
    *buffer3.offset(92 as ::core::ffi::c_int as isize) = (G & 12 as ::core::ffi::c_uint
        | (*buffer0.offset(
            (*buffer3.offset(20 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 20 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            & 12 as ::core::ffi::c_int) as ::core::ffi::c_uint
        | G & *buffer0.offset(
            (*buffer3.offset(20 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 20 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_uint
        | C) as ::core::ffi::c_uchar;
    let ref mut fresh36 = *buffer2.offset(12 as ::core::ffi::c_int as isize);
    *fresh36 = (*fresh36 as ::core::ffi::c_int
        + (*buffer1.offset(103 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & 32 as ::core::ffi::c_int
            | *buffer3.offset(92 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & (*buffer1.offset(103 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    | 60 as ::core::ffi::c_int)
            | 16 as ::core::ffi::c_int)
            / 3 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    *buffer3.offset(96 as ::core::ffi::c_int as isize) =
        *buffer1.offset(143 as ::core::ffi::c_int as isize);
    *buffer3.offset(100 as ::core::ffi::c_int as isize) = 27 as ::core::ffi::c_uchar;
    *buffer3.offset(104 as ::core::ffi::c_int as isize) =
        ((*buffer3.offset(40 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & !(*buffer2.offset(8 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            | *buffer1.offset(35 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & *buffer2.offset(8 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            & *buffer3.offset(64 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            ^ 119 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    *buffer3.offset(108 as ::core::ffi::c_int as isize) = (238 as ::core::ffi::c_int
        & ((*buffer3.offset(40 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & !(*buffer2.offset(8 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            | *buffer1.offset(35 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & *buffer2.offset(8 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            & *buffer3.offset(64 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            << 1 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar;
    *buffer3.offset(112 as ::core::ffi::c_int as isize) =
        (!(*buffer3.offset(64 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            & *buffer3.offset(84 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                / 3 as ::core::ffi::c_int
            ^ 49 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    *buffer3.offset(116 as ::core::ffi::c_int as isize) = (98 as ::core::ffi::c_int
        & (!(*buffer3.offset(64 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            & *buffer3.offset(84 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                / 3 as ::core::ffi::c_int)
            << 1 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar;
    A = (*buffer1.offset(35 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        & *buffer2.offset(8 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        | *buffer3.offset(40 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & !(*buffer2.offset(8 as ::core::ffi::c_int as isize) as ::core::ffi::c_int))
        as ::core::ffi::c_uint;
    B = A & *buffer3.offset(64 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint
        | (*buffer3.offset(84 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            / 3 as ::core::ffi::c_int
            & !(*buffer3.offset(64 as ::core::ffi::c_int as isize) as ::core::ffi::c_int))
            as ::core::ffi::c_uint;
    *buffer1.offset(143 as ::core::ffi::c_int as isize) =
        (*buffer3.offset(96 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint).wrapping_sub(
            B & (86 as ::core::ffi::c_int
                + ((*buffer1.offset(172 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    & 64 as ::core::ffi::c_int)
                    >> 1 as ::core::ffi::c_int)) as ::core::ffi::c_uint
                | (((*buffer1.offset(172 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    & 65 as ::core::ffi::c_int)
                    >> 1 as ::core::ffi::c_int
                    ^ 86 as ::core::ffi::c_int
                    | (!(*buffer3.offset(64 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int)
                        & *buffer3.offset(84 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int
                            / 3 as ::core::ffi::c_int
                        | (*buffer3.offset(40 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int
                            & !(*buffer2.offset(8 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_int)
                            | *buffer1.offset(35 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_int
                                & *buffer2.offset(8 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_int)
                            & *buffer3.offset(64 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_int))
                    & *buffer3.offset(100 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                    as ::core::ffi::c_uint,
        ) as ::core::ffi::c_uchar;
    *buffer2.offset(29 as ::core::ffi::c_int as isize) = 162 as ::core::ffi::c_uchar;
    A = ((*buffer4.offset(
        (*buffer3.offset(88 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 21 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        & 160 as ::core::ffi::c_int
        | *buffer0.offset(
            (*buffer1.offset(125 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 20 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            & 95 as ::core::ffi::c_int)
        >> 1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    B = (*buffer2.offset(
        (*buffer1.offset(149 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 35 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        ^ *buffer1.offset(43 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            * *buffer1.offset(43 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    let ref mut fresh37 = *buffer0.offset(15 as ::core::ffi::c_int as isize);
    *fresh37 = (*fresh37 as ::core::ffi::c_uint)
        .wrapping_add(B & A | (A | B) & 115 as ::core::ffi::c_uint)
        as ::core::ffi::c_uchar as ::core::ffi::c_uchar;
    *buffer3.offset(120 as ::core::ffi::c_int as isize) =
        (*buffer3.offset(64 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            - *buffer0.offset(
                (*buffer3.offset(40 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 20 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    *buffer1.offset(95 as ::core::ffi::c_int as isize) = *buffer4.offset(
        (*buffer3.offset(20 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 21 as ::core::ffi::c_int) as isize,
    );
    A = weird_ror8(
        *buffer2.offset(
            (*buffer3.offset(80 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 35 as ::core::ffi::c_int) as isize,
        ) as uint8_t,
        *buffer2.offset(
            (*buffer1.offset(17 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 35 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            * *buffer2.offset(
                (*buffer1.offset(17 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 35 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int
            * *buffer2.offset(
                (*buffer1.offset(17 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 35 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int
            & 7 as ::core::ffi::c_int,
    ) as ::core::ffi::c_uint;
    let ref mut fresh38 = *buffer0.offset(7 as ::core::ffi::c_int as isize);
    *fresh38 = (*fresh38 as ::core::ffi::c_uint).wrapping_sub(A.wrapping_mul(A))
        as ::core::ffi::c_uchar as ::core::ffi::c_uchar;
    *buffer2.offset(8 as ::core::ffi::c_int as isize) =
        (*buffer2.offset(8 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            - *buffer1.offset(184 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            + *buffer4.offset(
                (*buffer1.offset(202 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 21 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int
                * *buffer4.offset(
                    (*buffer1.offset(202 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        % 21 as ::core::ffi::c_int) as isize,
                ) as ::core::ffi::c_int
                * *buffer4.offset(
                    (*buffer1.offset(202 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        % 21 as ::core::ffi::c_int) as isize,
                ) as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    *buffer0.offset(16 as ::core::ffi::c_int as isize) = ((*buffer2.offset(
        (*buffer1.offset(102 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 35 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int)
        << 1 as ::core::ffi::c_int
        & 132 as ::core::ffi::c_int)
        as ::core::ffi::c_uchar;
    *buffer3.offset(124 as ::core::ffi::c_int as isize) = (*buffer4.offset(
        (*buffer3.offset(40 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 21 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        >> 1 as ::core::ffi::c_int
        ^ *buffer3.offset(68 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        as ::core::ffi::c_uchar;
    let ref mut fresh39 = *buffer0.offset(7 as ::core::ffi::c_int as isize);
    *fresh39 = (*fresh39 as ::core::ffi::c_int
        - (*buffer0.offset(
            (*buffer1.offset(191 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 20 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            - ((*buffer4.offset(
                (*buffer1.offset(80 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 21 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int)
                << 1 as ::core::ffi::c_int
                & !(177 as ::core::ffi::c_int)
                | *buffer4.offset(
                    (*buffer4.offset(
                        (*buffer3.offset(88 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                            % 21 as ::core::ffi::c_int) as isize,
                    ) as ::core::ffi::c_int
                        % 21 as ::core::ffi::c_int) as isize,
                ) as ::core::ffi::c_int
                    & 177 as ::core::ffi::c_int))) as ::core::ffi::c_uchar;
    *buffer0.offset(6 as ::core::ffi::c_int as isize) = *buffer0.offset(
        (*buffer1.offset(119 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 20 as ::core::ffi::c_int) as isize,
    );
    A = (*buffer4.offset(
        (*buffer1.offset(190 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 21 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        & !(209 as ::core::ffi::c_int)
        | *buffer1.offset(118 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & 209 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    B = (*buffer0.offset(
        (*buffer3.offset(120 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 20 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        * *buffer0.offset(
            (*buffer3.offset(120 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 20 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int) as ::core::ffi::c_uint;
    *buffer0.offset(12 as ::core::ffi::c_int as isize) =
        ((*buffer0.offset(
            (*buffer3.offset(84 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 20 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            ^ *buffer2.offset(
                (*buffer1.offset(71 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 35 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int
                + *buffer2.offset(
                    (*buffer1.offset(15 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        % 35 as ::core::ffi::c_int) as isize,
                ) as ::core::ffi::c_int) as ::core::ffi::c_uint
            & (A & B | (A | B) & 27 as ::core::ffi::c_uint)) as ::core::ffi::c_uchar;
    B = (*buffer1.offset(32 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        & *buffer2.offset(
            (*buffer3.offset(88 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 35 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
        | (*buffer1.offset(32 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            | *buffer2.offset(
                (*buffer3.offset(88 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    % 35 as ::core::ffi::c_int) as isize,
            ) as ::core::ffi::c_int)
            & 23 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    D = (*buffer4.offset(
        (*buffer1.offset(57 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 21 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        * 231 as ::core::ffi::c_int
        & 169 as ::core::ffi::c_int) as ::core::ffi::c_uint
        | B & 86 as ::core::ffi::c_uint;
    F = ((*buffer0.offset(
        (*buffer1.offset(82 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 20 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        & !(29 as ::core::ffi::c_int)
        | *buffer4.offset(
            (*buffer3.offset(124 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 21 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
            & 29 as ::core::ffi::c_int)
        & 190 as ::core::ffi::c_int
        | *buffer4.offset(
            D.wrapping_div(5 as ::core::ffi::c_uint)
                .wrapping_rem(21 as ::core::ffi::c_uint) as isize,
        ) as ::core::ffi::c_int
            & !(190 as ::core::ffi::c_int)) as ::core::ffi::c_uint;
    H = (*buffer0.offset(
        (*buffer3.offset(40 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            % 20 as ::core::ffi::c_int) as isize,
    ) as ::core::ffi::c_int
        * *buffer0.offset(
            (*buffer3.offset(40 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 20 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int
        * *buffer0.offset(
            (*buffer3.offset(40 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 20 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int) as ::core::ffi::c_uint;
    K = H & *buffer1.offset(82 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint
        | H & 92 as ::core::ffi::c_uint
        | (*buffer1.offset(82 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & 92 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    *buffer3.offset(128 as ::core::ffi::c_int as isize) =
        ((F & K | (F | K) & 192 as ::core::ffi::c_uint) ^ D.wrapping_div(5 as ::core::ffi::c_uint))
            as ::core::ffi::c_uchar;
    let ref mut fresh40 = *buffer2.offset(25 as ::core::ffi::c_int as isize);
    *fresh40 = (*fresh40 as uint32_t
        ^ ((((*buffer0.offset(
            (*buffer3.offset(120 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                % 20 as ::core::ffi::c_int) as isize,
        ) as ::core::ffi::c_int)
            << 1 as ::core::ffi::c_int)
            * *buffer1.offset(5 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            as uint32_t)
            .wrapping_sub(
                weird_rol8(
                    *buffer3.offset(76 as ::core::ffi::c_int as isize) as uint8_t,
                    *buffer4.offset(
                        (*buffer3.offset(124 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                            % 21 as ::core::ffi::c_int) as isize,
                    ) as ::core::ffi::c_int
                        & 7 as ::core::ffi::c_int,
                ) & (*buffer3.offset(20 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    + 110 as ::core::ffi::c_int) as uint32_t,
            )) as ::core::ffi::c_uchar;
}
