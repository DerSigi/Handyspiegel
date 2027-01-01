#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
extern "C" {
    fn generate_key_schedule(
        key_material: *mut ::core::ffi::c_uchar,
        key_schedule: *mut [uint32_t; 4],
    );
    fn generate_session_key(
        oldSap: *mut ::core::ffi::c_uchar,
        messageIn: *mut ::core::ffi::c_uchar,
        sessionKey: *mut ::core::ffi::c_uchar,
    );
    fn cycle(block: *mut ::core::ffi::c_uchar, key_schedule: *mut [uint32_t; 4]);
    fn z_xor(
        in_0: *mut ::core::ffi::c_uchar,
        out: *mut ::core::ffi::c_uchar,
        blocks: ::core::ffi::c_int,
    );
    fn x_xor(
        in_0: *mut ::core::ffi::c_uchar,
        out: *mut ::core::ffi::c_uchar,
        blocks: ::core::ffi::c_int,
    );
    static mut default_sap: [::core::ffi::c_uchar; 0];
}
pub type __uint32_t = u32;
pub type uint32_t = __uint32_t;
#[no_mangle]
pub unsafe extern "C" fn playfair_decrypt(
    mut message3: *mut ::core::ffi::c_uchar,
    mut cipherText: *mut ::core::ffi::c_uchar,
    mut keyOut: *mut ::core::ffi::c_uchar,
) {
    let mut chunk1: *mut ::core::ffi::c_uchar =
        cipherText.offset(16 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_uchar;
    let mut chunk2: *mut ::core::ffi::c_uchar =
        cipherText.offset(56 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_uchar;
    let mut i: ::core::ffi::c_int = 0;
    let mut blockIn: [::core::ffi::c_uchar; 16] = [0; 16];
    let mut sapKey: [::core::ffi::c_uchar; 16] = [0; 16];
    let mut key_schedule: [[uint32_t; 4]; 11] = [[0; 4]; 11];
    generate_session_key(
        &raw mut default_sap as *mut ::core::ffi::c_uchar,
        message3,
        &raw mut sapKey as *mut ::core::ffi::c_uchar,
    );
    generate_key_schedule(
        &raw mut sapKey as *mut ::core::ffi::c_uchar,
        &raw mut key_schedule as *mut [uint32_t; 4],
    );
    z_xor(
        chunk2,
        &raw mut blockIn as *mut ::core::ffi::c_uchar,
        1 as ::core::ffi::c_int,
    );
    cycle(
        &raw mut blockIn as *mut ::core::ffi::c_uchar,
        &raw mut key_schedule as *mut [uint32_t; 4],
    );
    i = 0 as ::core::ffi::c_int;
    while i < 16 as ::core::ffi::c_int {
        *keyOut.offset(i as isize) = (blockIn[i as usize] as ::core::ffi::c_int
            ^ *chunk1.offset(i as isize) as ::core::ffi::c_int)
            as ::core::ffi::c_uchar;
        i += 1;
    }
    x_xor(keyOut, keyOut, 1 as ::core::ffi::c_int);
    z_xor(keyOut, keyOut, 1 as ::core::ffi::c_int);
}
