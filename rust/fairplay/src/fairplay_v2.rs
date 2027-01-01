#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
#[repr(C)]
pub struct evp_md_st { _p: [u8; 0] }
#[repr(C)]
pub struct evp_md_ctx_st { _p: [u8; 0] }
#[repr(C)]
pub struct engine_st { _p: [u8; 0] }
#[repr(C)]
pub struct evp_cipher_ctx_st { _p: [u8; 0] }
#[repr(C)]
pub struct evp_cipher_st { _p: [u8; 0] }
extern "C" {
    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn OPENSSL_cleanse(ptr: *mut ::core::ffi::c_void, len: size_t);
    fn CRYPTO_memcmp(
        in_a: *const ::core::ffi::c_void,
        in_b: *const ::core::ffi::c_void,
        len: size_t,
    ) -> ::core::ffi::c_int;
    fn EVP_MD_CTX_new() -> *mut EVP_MD_CTX;
    fn EVP_MD_CTX_free(ctx: *mut EVP_MD_CTX);
    fn EVP_DigestInit_ex(
        ctx: *mut EVP_MD_CTX,
        type_0: *const EVP_MD,
        impl_0: *mut ENGINE,
    ) -> ::core::ffi::c_int;
    fn EVP_DigestUpdate(
        ctx: *mut EVP_MD_CTX,
        d: *const ::core::ffi::c_void,
        cnt: size_t,
    ) -> ::core::ffi::c_int;
    fn EVP_DigestFinal_ex(
        ctx: *mut EVP_MD_CTX,
        md: *mut ::core::ffi::c_uchar,
        s: *mut ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn EVP_DecryptInit_ex(
        ctx: *mut EVP_CIPHER_CTX,
        cipher: *const EVP_CIPHER,
        impl_0: *mut ENGINE,
        key: *const ::core::ffi::c_uchar,
        iv: *const ::core::ffi::c_uchar,
    ) -> ::core::ffi::c_int;
    fn EVP_DecryptUpdate(
        ctx: *mut EVP_CIPHER_CTX,
        out: *mut ::core::ffi::c_uchar,
        outl: *mut ::core::ffi::c_int,
        in_0: *const ::core::ffi::c_uchar,
        inl: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn EVP_DecryptFinal_ex(
        ctx: *mut EVP_CIPHER_CTX,
        outm: *mut ::core::ffi::c_uchar,
        outl: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn EVP_CIPHER_CTX_new() -> *mut EVP_CIPHER_CTX;
    fn EVP_CIPHER_CTX_free(c: *mut EVP_CIPHER_CTX);
    fn EVP_CIPHER_CTX_set_padding(
        c: *mut EVP_CIPHER_CTX,
        pad: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn EVP_md5() -> *const EVP_MD;
    fn EVP_sha1() -> *const EVP_MD;
    fn EVP_aes_128_ecb() -> *const EVP_CIPHER;
    fn HMAC(
        evp_md: *const EVP_MD,
        key: *const ::core::ffi::c_void,
        key_len: ::core::ffi::c_int,
        data: *const ::core::ffi::c_uchar,
        data_len: size_t,
        md: *mut ::core::ffi::c_uchar,
        md_len: *mut ::core::ffi::c_uint,
    ) -> *mut ::core::ffi::c_uchar;
    fn RAND_bytes(buf: *mut ::core::ffi::c_uchar, num: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
}
pub type __uint8_t = u8;
pub type __uint32_t = u32;
pub type uint8_t = __uint8_t;
pub type uint32_t = __uint32_t;
pub type fairplay_v2_result = ::core::ffi::c_int;
pub const FAIRPLAY_V2_CRYPTO: fairplay_v2_result = -3;
pub const FAIRPLAY_V2_NOMEM: fairplay_v2_result = -2;
pub const FAIRPLAY_V2_INVALID: fairplay_v2_result = -1;
pub const FAIRPLAY_V2_OK: fairplay_v2_result = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fairplay_v2_s {
    pub receiver_sap: [uint8_t; 128],
    pub sender_sap: [uint8_t; 128],
    pub mode: uint8_t,
    pub has_setup: ::core::ffi::c_int,
    pub has_handshake: ::core::ffi::c_int,
}
pub type fairplay_v2_t = fairplay_v2_s;
pub type size_t = usize;
pub type EVP_MD = evp_md_st;
pub type EVP_MD_CTX = evp_md_ctx_st;
pub type ENGINE = engine_st;
pub type EVP_CIPHER_CTX = evp_cipher_ctx_st;
pub type EVP_CIPHER = evp_cipher_st;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
static mut aes_sbox: [uint8_t; 256] = [
    0x63 as ::core::ffi::c_int as uint8_t,
    0x7c as ::core::ffi::c_int as uint8_t,
    0x77 as ::core::ffi::c_int as uint8_t,
    0x7b as ::core::ffi::c_int as uint8_t,
    0xf2 as ::core::ffi::c_int as uint8_t,
    0x6b as ::core::ffi::c_int as uint8_t,
    0x6f as ::core::ffi::c_int as uint8_t,
    0xc5 as ::core::ffi::c_int as uint8_t,
    0x30 as ::core::ffi::c_int as uint8_t,
    0x1 as ::core::ffi::c_int as uint8_t,
    0x67 as ::core::ffi::c_int as uint8_t,
    0x2b as ::core::ffi::c_int as uint8_t,
    0xfe as ::core::ffi::c_int as uint8_t,
    0xd7 as ::core::ffi::c_int as uint8_t,
    0xab as ::core::ffi::c_int as uint8_t,
    0x76 as ::core::ffi::c_int as uint8_t,
    0xca as ::core::ffi::c_int as uint8_t,
    0x82 as ::core::ffi::c_int as uint8_t,
    0xc9 as ::core::ffi::c_int as uint8_t,
    0x7d as ::core::ffi::c_int as uint8_t,
    0xfa as ::core::ffi::c_int as uint8_t,
    0x59 as ::core::ffi::c_int as uint8_t,
    0x47 as ::core::ffi::c_int as uint8_t,
    0xf0 as ::core::ffi::c_int as uint8_t,
    0xad as ::core::ffi::c_int as uint8_t,
    0xd4 as ::core::ffi::c_int as uint8_t,
    0xa2 as ::core::ffi::c_int as uint8_t,
    0xaf as ::core::ffi::c_int as uint8_t,
    0x9c as ::core::ffi::c_int as uint8_t,
    0xa4 as ::core::ffi::c_int as uint8_t,
    0x72 as ::core::ffi::c_int as uint8_t,
    0xc0 as ::core::ffi::c_int as uint8_t,
    0xb7 as ::core::ffi::c_int as uint8_t,
    0xfd as ::core::ffi::c_int as uint8_t,
    0x93 as ::core::ffi::c_int as uint8_t,
    0x26 as ::core::ffi::c_int as uint8_t,
    0x36 as ::core::ffi::c_int as uint8_t,
    0x3f as ::core::ffi::c_int as uint8_t,
    0xf7 as ::core::ffi::c_int as uint8_t,
    0xcc as ::core::ffi::c_int as uint8_t,
    0x34 as ::core::ffi::c_int as uint8_t,
    0xa5 as ::core::ffi::c_int as uint8_t,
    0xe5 as ::core::ffi::c_int as uint8_t,
    0xf1 as ::core::ffi::c_int as uint8_t,
    0x71 as ::core::ffi::c_int as uint8_t,
    0xd8 as ::core::ffi::c_int as uint8_t,
    0x31 as ::core::ffi::c_int as uint8_t,
    0x15 as ::core::ffi::c_int as uint8_t,
    0x4 as ::core::ffi::c_int as uint8_t,
    0xc7 as ::core::ffi::c_int as uint8_t,
    0x23 as ::core::ffi::c_int as uint8_t,
    0xc3 as ::core::ffi::c_int as uint8_t,
    0x18 as ::core::ffi::c_int as uint8_t,
    0x96 as ::core::ffi::c_int as uint8_t,
    0x5 as ::core::ffi::c_int as uint8_t,
    0x9a as ::core::ffi::c_int as uint8_t,
    0x7 as ::core::ffi::c_int as uint8_t,
    0x12 as ::core::ffi::c_int as uint8_t,
    0x80 as ::core::ffi::c_int as uint8_t,
    0xe2 as ::core::ffi::c_int as uint8_t,
    0xeb as ::core::ffi::c_int as uint8_t,
    0x27 as ::core::ffi::c_int as uint8_t,
    0xb2 as ::core::ffi::c_int as uint8_t,
    0x75 as ::core::ffi::c_int as uint8_t,
    0x9 as ::core::ffi::c_int as uint8_t,
    0x83 as ::core::ffi::c_int as uint8_t,
    0x2c as ::core::ffi::c_int as uint8_t,
    0x1a as ::core::ffi::c_int as uint8_t,
    0x1b as ::core::ffi::c_int as uint8_t,
    0x6e as ::core::ffi::c_int as uint8_t,
    0x5a as ::core::ffi::c_int as uint8_t,
    0xa0 as ::core::ffi::c_int as uint8_t,
    0x52 as ::core::ffi::c_int as uint8_t,
    0x3b as ::core::ffi::c_int as uint8_t,
    0xd6 as ::core::ffi::c_int as uint8_t,
    0xb3 as ::core::ffi::c_int as uint8_t,
    0x29 as ::core::ffi::c_int as uint8_t,
    0xe3 as ::core::ffi::c_int as uint8_t,
    0x2f as ::core::ffi::c_int as uint8_t,
    0x84 as ::core::ffi::c_int as uint8_t,
    0x53 as ::core::ffi::c_int as uint8_t,
    0xd1 as ::core::ffi::c_int as uint8_t,
    0 as ::core::ffi::c_int as uint8_t,
    0xed as ::core::ffi::c_int as uint8_t,
    0x20 as ::core::ffi::c_int as uint8_t,
    0xfc as ::core::ffi::c_int as uint8_t,
    0xb1 as ::core::ffi::c_int as uint8_t,
    0x5b as ::core::ffi::c_int as uint8_t,
    0x6a as ::core::ffi::c_int as uint8_t,
    0xcb as ::core::ffi::c_int as uint8_t,
    0xbe as ::core::ffi::c_int as uint8_t,
    0x39 as ::core::ffi::c_int as uint8_t,
    0x4a as ::core::ffi::c_int as uint8_t,
    0x4c as ::core::ffi::c_int as uint8_t,
    0x58 as ::core::ffi::c_int as uint8_t,
    0xcf as ::core::ffi::c_int as uint8_t,
    0xd0 as ::core::ffi::c_int as uint8_t,
    0xef as ::core::ffi::c_int as uint8_t,
    0xaa as ::core::ffi::c_int as uint8_t,
    0xfb as ::core::ffi::c_int as uint8_t,
    0x43 as ::core::ffi::c_int as uint8_t,
    0x4d as ::core::ffi::c_int as uint8_t,
    0x33 as ::core::ffi::c_int as uint8_t,
    0x85 as ::core::ffi::c_int as uint8_t,
    0x45 as ::core::ffi::c_int as uint8_t,
    0xf9 as ::core::ffi::c_int as uint8_t,
    0x2 as ::core::ffi::c_int as uint8_t,
    0x7f as ::core::ffi::c_int as uint8_t,
    0x50 as ::core::ffi::c_int as uint8_t,
    0x3c as ::core::ffi::c_int as uint8_t,
    0x9f as ::core::ffi::c_int as uint8_t,
    0xa8 as ::core::ffi::c_int as uint8_t,
    0x51 as ::core::ffi::c_int as uint8_t,
    0xa3 as ::core::ffi::c_int as uint8_t,
    0x40 as ::core::ffi::c_int as uint8_t,
    0x8f as ::core::ffi::c_int as uint8_t,
    0x92 as ::core::ffi::c_int as uint8_t,
    0x9d as ::core::ffi::c_int as uint8_t,
    0x38 as ::core::ffi::c_int as uint8_t,
    0xf5 as ::core::ffi::c_int as uint8_t,
    0xbc as ::core::ffi::c_int as uint8_t,
    0xb6 as ::core::ffi::c_int as uint8_t,
    0xda as ::core::ffi::c_int as uint8_t,
    0x21 as ::core::ffi::c_int as uint8_t,
    0x10 as ::core::ffi::c_int as uint8_t,
    0xff as ::core::ffi::c_int as uint8_t,
    0xf3 as ::core::ffi::c_int as uint8_t,
    0xd2 as ::core::ffi::c_int as uint8_t,
    0xcd as ::core::ffi::c_int as uint8_t,
    0xc as ::core::ffi::c_int as uint8_t,
    0x13 as ::core::ffi::c_int as uint8_t,
    0xec as ::core::ffi::c_int as uint8_t,
    0x5f as ::core::ffi::c_int as uint8_t,
    0x97 as ::core::ffi::c_int as uint8_t,
    0x44 as ::core::ffi::c_int as uint8_t,
    0x17 as ::core::ffi::c_int as uint8_t,
    0xc4 as ::core::ffi::c_int as uint8_t,
    0xa7 as ::core::ffi::c_int as uint8_t,
    0x7e as ::core::ffi::c_int as uint8_t,
    0x3d as ::core::ffi::c_int as uint8_t,
    0x64 as ::core::ffi::c_int as uint8_t,
    0x5d as ::core::ffi::c_int as uint8_t,
    0x19 as ::core::ffi::c_int as uint8_t,
    0x73 as ::core::ffi::c_int as uint8_t,
    0x60 as ::core::ffi::c_int as uint8_t,
    0x81 as ::core::ffi::c_int as uint8_t,
    0x4f as ::core::ffi::c_int as uint8_t,
    0xdc as ::core::ffi::c_int as uint8_t,
    0x22 as ::core::ffi::c_int as uint8_t,
    0x2a as ::core::ffi::c_int as uint8_t,
    0x90 as ::core::ffi::c_int as uint8_t,
    0x88 as ::core::ffi::c_int as uint8_t,
    0x46 as ::core::ffi::c_int as uint8_t,
    0xee as ::core::ffi::c_int as uint8_t,
    0xb8 as ::core::ffi::c_int as uint8_t,
    0x14 as ::core::ffi::c_int as uint8_t,
    0xde as ::core::ffi::c_int as uint8_t,
    0x5e as ::core::ffi::c_int as uint8_t,
    0xb as ::core::ffi::c_int as uint8_t,
    0xdb as ::core::ffi::c_int as uint8_t,
    0xe0 as ::core::ffi::c_int as uint8_t,
    0x32 as ::core::ffi::c_int as uint8_t,
    0x3a as ::core::ffi::c_int as uint8_t,
    0xa as ::core::ffi::c_int as uint8_t,
    0x49 as ::core::ffi::c_int as uint8_t,
    0x6 as ::core::ffi::c_int as uint8_t,
    0x24 as ::core::ffi::c_int as uint8_t,
    0x5c as ::core::ffi::c_int as uint8_t,
    0xc2 as ::core::ffi::c_int as uint8_t,
    0xd3 as ::core::ffi::c_int as uint8_t,
    0xac as ::core::ffi::c_int as uint8_t,
    0x62 as ::core::ffi::c_int as uint8_t,
    0x91 as ::core::ffi::c_int as uint8_t,
    0x95 as ::core::ffi::c_int as uint8_t,
    0xe4 as ::core::ffi::c_int as uint8_t,
    0x79 as ::core::ffi::c_int as uint8_t,
    0xe7 as ::core::ffi::c_int as uint8_t,
    0xc8 as ::core::ffi::c_int as uint8_t,
    0x37 as ::core::ffi::c_int as uint8_t,
    0x6d as ::core::ffi::c_int as uint8_t,
    0x8d as ::core::ffi::c_int as uint8_t,
    0xd5 as ::core::ffi::c_int as uint8_t,
    0x4e as ::core::ffi::c_int as uint8_t,
    0xa9 as ::core::ffi::c_int as uint8_t,
    0x6c as ::core::ffi::c_int as uint8_t,
    0x56 as ::core::ffi::c_int as uint8_t,
    0xf4 as ::core::ffi::c_int as uint8_t,
    0xea as ::core::ffi::c_int as uint8_t,
    0x65 as ::core::ffi::c_int as uint8_t,
    0x7a as ::core::ffi::c_int as uint8_t,
    0xae as ::core::ffi::c_int as uint8_t,
    0x8 as ::core::ffi::c_int as uint8_t,
    0xba as ::core::ffi::c_int as uint8_t,
    0x78 as ::core::ffi::c_int as uint8_t,
    0x25 as ::core::ffi::c_int as uint8_t,
    0x2e as ::core::ffi::c_int as uint8_t,
    0x1c as ::core::ffi::c_int as uint8_t,
    0xa6 as ::core::ffi::c_int as uint8_t,
    0xb4 as ::core::ffi::c_int as uint8_t,
    0xc6 as ::core::ffi::c_int as uint8_t,
    0xe8 as ::core::ffi::c_int as uint8_t,
    0xdd as ::core::ffi::c_int as uint8_t,
    0x74 as ::core::ffi::c_int as uint8_t,
    0x1f as ::core::ffi::c_int as uint8_t,
    0x4b as ::core::ffi::c_int as uint8_t,
    0xbd as ::core::ffi::c_int as uint8_t,
    0x8b as ::core::ffi::c_int as uint8_t,
    0x8a as ::core::ffi::c_int as uint8_t,
    0x70 as ::core::ffi::c_int as uint8_t,
    0x3e as ::core::ffi::c_int as uint8_t,
    0xb5 as ::core::ffi::c_int as uint8_t,
    0x66 as ::core::ffi::c_int as uint8_t,
    0x48 as ::core::ffi::c_int as uint8_t,
    0x3 as ::core::ffi::c_int as uint8_t,
    0xf6 as ::core::ffi::c_int as uint8_t,
    0xe as ::core::ffi::c_int as uint8_t,
    0x61 as ::core::ffi::c_int as uint8_t,
    0x35 as ::core::ffi::c_int as uint8_t,
    0x57 as ::core::ffi::c_int as uint8_t,
    0xb9 as ::core::ffi::c_int as uint8_t,
    0x86 as ::core::ffi::c_int as uint8_t,
    0xc1 as ::core::ffi::c_int as uint8_t,
    0x1d as ::core::ffi::c_int as uint8_t,
    0x9e as ::core::ffi::c_int as uint8_t,
    0xe1 as ::core::ffi::c_int as uint8_t,
    0xf8 as ::core::ffi::c_int as uint8_t,
    0x98 as ::core::ffi::c_int as uint8_t,
    0x11 as ::core::ffi::c_int as uint8_t,
    0x69 as ::core::ffi::c_int as uint8_t,
    0xd9 as ::core::ffi::c_int as uint8_t,
    0x8e as ::core::ffi::c_int as uint8_t,
    0x94 as ::core::ffi::c_int as uint8_t,
    0x9b as ::core::ffi::c_int as uint8_t,
    0x1e as ::core::ffi::c_int as uint8_t,
    0x87 as ::core::ffi::c_int as uint8_t,
    0xe9 as ::core::ffi::c_int as uint8_t,
    0xce as ::core::ffi::c_int as uint8_t,
    0x55 as ::core::ffi::c_int as uint8_t,
    0x28 as ::core::ffi::c_int as uint8_t,
    0xdf as ::core::ffi::c_int as uint8_t,
    0x8c as ::core::ffi::c_int as uint8_t,
    0xa1 as ::core::ffi::c_int as uint8_t,
    0x89 as ::core::ffi::c_int as uint8_t,
    0xd as ::core::ffi::c_int as uint8_t,
    0xbf as ::core::ffi::c_int as uint8_t,
    0xe6 as ::core::ffi::c_int as uint8_t,
    0x42 as ::core::ffi::c_int as uint8_t,
    0x68 as ::core::ffi::c_int as uint8_t,
    0x41 as ::core::ffi::c_int as uint8_t,
    0x99 as ::core::ffi::c_int as uint8_t,
    0x2d as ::core::ffi::c_int as uint8_t,
    0xf as ::core::ffi::c_int as uint8_t,
    0xb0 as ::core::ffi::c_int as uint8_t,
    0x54 as ::core::ffi::c_int as uint8_t,
    0xbb as ::core::ffi::c_int as uint8_t,
    0x16 as ::core::ffi::c_int as uint8_t,
];
static mut input_masks: [[uint8_t; 16]; 4] = [
    [
        0 as ::core::ffi::c_int as uint8_t,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ],
    [
        0 as ::core::ffi::c_int as uint8_t,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ],
    [
        0x8 as ::core::ffi::c_int as uint8_t,
        0xe as ::core::ffi::c_int as uint8_t,
        0x31 as ::core::ffi::c_int as uint8_t,
        0x5d as ::core::ffi::c_int as uint8_t,
        0xcc as ::core::ffi::c_int as uint8_t,
        0xc1 as ::core::ffi::c_int as uint8_t,
        0x4e as ::core::ffi::c_int as uint8_t,
        0x78 as ::core::ffi::c_int as uint8_t,
        0x90 as ::core::ffi::c_int as uint8_t,
        0x27 as ::core::ffi::c_int as uint8_t,
        0x54 as ::core::ffi::c_int as uint8_t,
        0xd8 as ::core::ffi::c_int as uint8_t,
        0x16 as ::core::ffi::c_int as uint8_t,
        0xda as ::core::ffi::c_int as uint8_t,
        0x41 as ::core::ffi::c_int as uint8_t,
        0x38 as ::core::ffi::c_int as uint8_t,
    ],
    [
        0 as ::core::ffi::c_int as uint8_t,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ],
];
static mut output_masks: [[uint8_t; 16]; 4] = [
    [
        0xd7 as ::core::ffi::c_int as uint8_t,
        0x22 as ::core::ffi::c_int as uint8_t,
        0xa1 as ::core::ffi::c_int as uint8_t,
        0xba as ::core::ffi::c_int as uint8_t,
        0xaa as ::core::ffi::c_int as uint8_t,
        0x10 as ::core::ffi::c_int as uint8_t,
        0x8a as ::core::ffi::c_int as uint8_t,
        0xf5 as ::core::ffi::c_int as uint8_t,
        0xc0 as ::core::ffi::c_int as uint8_t,
        0xd8 as ::core::ffi::c_int as uint8_t,
        0xb as ::core::ffi::c_int as uint8_t,
        0x3c as ::core::ffi::c_int as uint8_t,
        0xff as ::core::ffi::c_int as uint8_t,
        0xed as ::core::ffi::c_int as uint8_t,
        0x93 as ::core::ffi::c_int as uint8_t,
        0xe1 as ::core::ffi::c_int as uint8_t,
    ],
    [
        0x4b as ::core::ffi::c_int as uint8_t,
        0x66 as ::core::ffi::c_int as uint8_t,
        0x8f as ::core::ffi::c_int as uint8_t,
        0x57 as ::core::ffi::c_int as uint8_t,
        0xa9 as ::core::ffi::c_int as uint8_t,
        0x3 as ::core::ffi::c_int as uint8_t,
        0x86 as ::core::ffi::c_int as uint8_t,
        0x9d as ::core::ffi::c_int as uint8_t,
        0xff as ::core::ffi::c_int as uint8_t,
        0xdc as ::core::ffi::c_int as uint8_t,
        0x78 as ::core::ffi::c_int as uint8_t,
        0x12 as ::core::ffi::c_int as uint8_t,
        0xb5 as ::core::ffi::c_int as uint8_t,
        0x70 as ::core::ffi::c_int as uint8_t,
        0x3e as ::core::ffi::c_int as uint8_t,
        0xc5 as ::core::ffi::c_int as uint8_t,
    ],
    [
        0xbc as ::core::ffi::c_int as uint8_t,
        0xb7 as ::core::ffi::c_int as uint8_t,
        0x4b as ::core::ffi::c_int as uint8_t,
        0xb1 as ::core::ffi::c_int as uint8_t,
        0xce as ::core::ffi::c_int as uint8_t,
        0xdd as ::core::ffi::c_int as uint8_t,
        0xd3 as ::core::ffi::c_int as uint8_t,
        0x5e as ::core::ffi::c_int as uint8_t,
        0x9 as ::core::ffi::c_int as uint8_t,
        0xc8 as ::core::ffi::c_int as uint8_t,
        0x2a as ::core::ffi::c_int as uint8_t,
        0x73 as ::core::ffi::c_int as uint8_t,
        0xe6 as ::core::ffi::c_int as uint8_t,
        0x63 as ::core::ffi::c_int as uint8_t,
        0x76 as ::core::ffi::c_int as uint8_t,
        0xee as ::core::ffi::c_int as uint8_t,
    ],
    [
        0x3 as ::core::ffi::c_int as uint8_t,
        0xe9 as ::core::ffi::c_int as uint8_t,
        0x4b as ::core::ffi::c_int as uint8_t,
        0xd9 as ::core::ffi::c_int as uint8_t,
        0x12 as ::core::ffi::c_int as uint8_t,
        0xaf as ::core::ffi::c_int as uint8_t,
        0x45 as ::core::ffi::c_int as uint8_t,
        0x8d as ::core::ffi::c_int as uint8_t,
        0xc7 as ::core::ffi::c_int as uint8_t,
        0x7a as ::core::ffi::c_int as uint8_t,
        0xf2 as ::core::ffi::c_int as uint8_t,
        0x51 as ::core::ffi::c_int as uint8_t,
        0x72 as ::core::ffi::c_int as uint8_t,
        0x6c as ::core::ffi::c_int as uint8_t,
        0x16 as ::core::ffi::c_int as uint8_t,
        0xa5 as ::core::ffi::c_int as uint8_t,
    ],
];
static mut chain_masks: [[uint8_t; 16]; 4] = [
    [
        0x30 as ::core::ffi::c_int as uint8_t,
        0xe1 as ::core::ffi::c_int as uint8_t,
        0xe4 as ::core::ffi::c_int as uint8_t,
        0x4f as ::core::ffi::c_int as uint8_t,
        0xaa as ::core::ffi::c_int as uint8_t,
        0x3 as ::core::ffi::c_int as uint8_t,
        0x6e as ::core::ffi::c_int as uint8_t,
        0x66 as ::core::ffi::c_int as uint8_t,
        0xde as ::core::ffi::c_int as uint8_t,
        0xd2 as ::core::ffi::c_int as uint8_t,
        0x38 as ::core::ffi::c_int as uint8_t,
        0xde as ::core::ffi::c_int as uint8_t,
        0xc6 as ::core::ffi::c_int as uint8_t,
        0x5 as ::core::ffi::c_int as uint8_t,
        0x20 as ::core::ffi::c_int as uint8_t,
        0x3a as ::core::ffi::c_int as uint8_t,
    ],
    [
        0x75 as ::core::ffi::c_int as uint8_t,
        0x6e as ::core::ffi::c_int as uint8_t,
        0xb0 as ::core::ffi::c_int as uint8_t,
        0xf as ::core::ffi::c_int as uint8_t,
        0xe6 as ::core::ffi::c_int as uint8_t,
        0xfa as ::core::ffi::c_int as uint8_t,
        0xe as ::core::ffi::c_int as uint8_t,
        0xa3 as ::core::ffi::c_int as uint8_t,
        0xb6 as ::core::ffi::c_int as uint8_t,
        0xf0 as ::core::ffi::c_int as uint8_t,
        0x8b as ::core::ffi::c_int as uint8_t,
        0x77 as ::core::ffi::c_int as uint8_t,
        0xfc as ::core::ffi::c_int as uint8_t,
        0x72 as ::core::ffi::c_int as uint8_t,
        0x46 as ::core::ffi::c_int as uint8_t,
        0x27 as ::core::ffi::c_int as uint8_t,
    ],
    [
        0x1b as ::core::ffi::c_int as uint8_t,
        0x5a as ::core::ffi::c_int as uint8_t,
        0x63 as ::core::ffi::c_int as uint8_t,
        0x54 as ::core::ffi::c_int as uint8_t,
        0xa4 as ::core::ffi::c_int as uint8_t,
        0xf2 as ::core::ffi::c_int as uint8_t,
        0x59 as ::core::ffi::c_int as uint8_t,
        0x31 as ::core::ffi::c_int as uint8_t,
        0x77 as ::core::ffi::c_int as uint8_t,
        0x8e as ::core::ffi::c_int as uint8_t,
        0xd0 as ::core::ffi::c_int as uint8_t,
        0x5 as ::core::ffi::c_int as uint8_t,
        0xbc as ::core::ffi::c_int as uint8_t,
        0xf as ::core::ffi::c_int as uint8_t,
        0x72 as ::core::ffi::c_int as uint8_t,
        0xe4 as ::core::ffi::c_int as uint8_t,
    ],
    [
        0x6a as ::core::ffi::c_int as uint8_t,
        0x63 as ::core::ffi::c_int as uint8_t,
        0x60 as ::core::ffi::c_int as uint8_t,
        0xe5 as ::core::ffi::c_int as uint8_t,
        0xe0 as ::core::ffi::c_int as uint8_t,
        0xc5 as ::core::ffi::c_int as uint8_t,
        0xed as ::core::ffi::c_int as uint8_t,
        0xa4 as ::core::ffi::c_int as uint8_t,
        0x76 as ::core::ffi::c_int as uint8_t,
        0xf as ::core::ffi::c_int as uint8_t,
        0x48 as ::core::ffi::c_int as uint8_t,
        0xd5 as ::core::ffi::c_int as uint8_t,
        0x5e as ::core::ffi::c_int as uint8_t,
        0x80 as ::core::ffi::c_int as uint8_t,
        0x92 as ::core::ffi::c_int as uint8_t,
        0x84 as ::core::ffi::c_int as uint8_t,
    ],
];
static mut round_keys_hex: [*const ::core::ffi::c_char; 4] = [
    b"523263286e2de137049c00832cd656070628a0846816a5207280964167be739daaa7fe01c2b15b21b031cd60d78fbefddd09aa0f1fb8f12eaf893c4e780682b3ba1ac7b3a5a2369d0a2b0ad3722d886072de17f3d77c216edd572bbdaf7aa3dd88d4d68a5fa8f7e482ffdc592d857f845f06895200ae7eb68251a2efafd4dd6b97c7f62b9769889d15382a72baecf71942af22dfd5c6aa42c0fe80307a1277296a7826bfc28ca7b268baa64b2d9d49bf\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"d5a9ce40a0f13f2229f9fc95e08eec568e837ccb618bcbd7015ec427a8d2509339d0a009585b6bde5905aff9f1d7ff6a33c6a2a86b9dc9763298668fc34f99e5bf287b86d4b5b2f0e62dd47f25624d9a05cbc3b9d17e71493753a5361231e8ace2505270332e2339047d860f164c6ea38bcf5837b8e17b0ebc9cfd01aad093a27b13629bc3f219957f6ee494d5be7736cee667980d147e0d727a9a99a7c4edafafd5919340a4e654640182428969293a\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"86989d3be7920dc2f5e37fd5f61124af7494da7735e813a22e6ac2d994cda344cb9ec155fe76d2f7d01c102e44d1b36af1f3c34e0f8511b9df9901979b48b2fdabc4975aa44186e37bd88774e0903589db5230bb7f13b65804cb312ce45b04a5c2a036d2bdb3808ab978b1a65d23b503a4754d9e19c6cd14a0be7cb2fd9dc9b17aa885ca636e48dec3d0346c3e4dfddd82fc4478e1920ca6224238ca1c0fc5177eedff55ed156b1c0842aafbfbe63371\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"48cb53065e61a30ea823779991ed11e35c6b5d40f0605667e9369b7a54370eb8c4c0316034a06707dd96fc7d89a1f2c5f24997c7c6e9f0c01b7f0cbd92defe78e7f22b88211bdb483a64d7f5a8ba298d0357764a224cad0218287af7b092537a6cbaacad4ef601af56de7b58e64c2822058e3f234b783e8c1da645d4fbea6df602b27d2c49ca43a0546c0674af866b825dcd6e5514072df5406b2b81efed40033d2d5e53386c7df2add2e1aff7294558\0"
        as *const u8 as *const ::core::ffi::c_char,
];
static mut mac_prefix: [uint8_t; 16] = [
    'a' as i32 as uint8_t,
    's' as i32 as uint8_t,
    'd' as i32 as uint8_t,
    'i' as i32 as uint8_t,
    'u' as i32 as uint8_t,
    'A' as i32 as uint8_t,
    'D' as i32 as uint8_t,
    '8' as i32 as uint8_t,
    'A' as i32 as uint8_t,
    'K' as i32 as uint8_t,
    'A' as i32 as uint8_t,
    '9' as i32 as uint8_t,
    'a' as i32 as uint8_t,
    '>' as i32 as uint8_t,
    '/' as i32 as uint8_t,
    '?' as i32 as uint8_t,
];
static mut mac_suffix: [uint8_t; 16] = [
    '!' as i32 as uint8_t,
    'D' as i32 as uint8_t,
    '4' as i32 as uint8_t,
    'H' as i32 as uint8_t,
    '&' as i32 as uint8_t,
    '2' as i32 as uint8_t,
    '*' as i32 as uint8_t,
    '2' as i32 as uint8_t,
    '0' as i32 as uint8_t,
    '3' as i32 as uint8_t,
    'k' as i32 as uint8_t,
    'j' as i32 as uint8_t,
    'g' as i32 as uint8_t,
    'h' as i32 as uint8_t,
    'a' as i32 as uint8_t,
    '9' as i32 as uint8_t,
];
static mut wrapping_prefix: [uint8_t; 16] = [
    '#' as i32 as uint8_t,
    'l' as i32 as uint8_t,
    '*' as i32 as uint8_t,
    'G' as i32 as uint8_t,
    'Y' as i32 as uint8_t,
    '&' as i32 as uint8_t,
    'c' as i32 as uint8_t,
    'q' as i32 as uint8_t,
    'n' as i32 as uint8_t,
    'w' as i32 as uint8_t,
    'o' as i32 as uint8_t,
    '*' as i32 as uint8_t,
    '&' as i32 as uint8_t,
    '5' as i32 as uint8_t,
    's' as i32 as uint8_t,
    'd' as i32 as uint8_t,
];
static mut wrapping_suffix: [uint8_t; 16] = [
    '5' as i32 as uint8_t,
    '7' as i32 as uint8_t,
    'b' as i32 as uint8_t,
    'v' as i32 as uint8_t,
    '&' as i32 as uint8_t,
    '%' as i32 as uint8_t,
    'n' as i32 as uint8_t,
    'i' as i32 as uint8_t,
    'u' as i32 as uint8_t,
    'l' as i32 as uint8_t,
    'q' as i32 as uint8_t,
    'p' as i32 as uint8_t,
    'd' as i32 as uint8_t,
    'g' as i32 as uint8_t,
    '3' as i32 as uint8_t,
    'z' as i32 as uint8_t,
];
unsafe extern "C" fn hex_nibble(mut value: ::core::ffi::c_char) -> uint8_t {
    if value as ::core::ffi::c_int >= '0' as i32 && value as ::core::ffi::c_int <= '9' as i32 {
        return (value as ::core::ffi::c_int - '0' as i32) as uint8_t;
    }
    if value as ::core::ffi::c_int >= 'a' as i32 && value as ::core::ffi::c_int <= 'f' as i32 {
        return (value as ::core::ffi::c_int - 'a' as i32 + 10 as ::core::ffi::c_int) as uint8_t;
    }
    return 0xff as uint8_t;
}
unsafe extern "C" fn decode_round_keys(
    mut mode: uint8_t,
    mut keys: *mut [uint8_t; 16],
) -> ::core::ffi::c_int {
    let mut encoded: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut i: size_t = 0;
    if mode as ::core::ffi::c_int >= 4 as ::core::ffi::c_int {
        return FAIRPLAY_V2_INVALID as ::core::ffi::c_int;
    }
    encoded = round_keys_hex[mode as usize];
    i = 0 as size_t;
    while i < (11 as ::core::ffi::c_int * 16 as ::core::ffi::c_int) as size_t {
        let mut high: uint8_t = hex_nibble(*encoded.offset((2 as size_t).wrapping_mul(i) as isize));
        let mut low: uint8_t = hex_nibble(
            *encoded.offset((2 as size_t).wrapping_mul(i).wrapping_add(1 as size_t) as isize),
        );
        if high as ::core::ffi::c_int == 0xff as ::core::ffi::c_int
            || low as ::core::ffi::c_int == 0xff as ::core::ffi::c_int
        {
            return FAIRPLAY_V2_CRYPTO as ::core::ffi::c_int;
        }
        *(keys as *mut uint8_t).offset(i as isize) =
            ((high as ::core::ffi::c_int) << 4 as ::core::ffi::c_int | low as ::core::ffi::c_int)
                as uint8_t;
        i = i.wrapping_add(1);
    }
    return FAIRPLAY_V2_OK as ::core::ffi::c_int;
}
unsafe extern "C" fn gf_multiply(mut a: uint8_t, mut b: uint8_t) -> uint8_t {
    let mut product: uint8_t = 0 as uint8_t;
    while b as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
        if b as ::core::ffi::c_int & 1 as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
            product = (product as ::core::ffi::c_int ^ a as ::core::ffi::c_int) as uint8_t;
        }
        a = ((a as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
            ^ (if a as ::core::ffi::c_int & 0x80 as ::core::ffi::c_int != 0 {
                0x1b as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            })) as uint8_t;
        b = (b as ::core::ffi::c_int >> 1 as ::core::ffi::c_int) as uint8_t;
    }
    return product;
}
unsafe extern "C" fn shift_rows(mut state: *mut uint8_t) {
    let mut previous: [uint8_t; 16] = [0; 16];
    let mut row: ::core::ffi::c_uint = 0;
    let mut column: ::core::ffi::c_uint = 0;
    memcpy(
        &raw mut previous as *mut uint8_t as *mut ::core::ffi::c_void,
        state as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[uint8_t; 16]>() as size_t,
    );
    row = 0 as ::core::ffi::c_uint;
    while row < 4 as ::core::ffi::c_uint {
        column = 0 as ::core::ffi::c_uint;
        while column < 4 as ::core::ffi::c_uint {
            *state.offset(
                (4 as ::core::ffi::c_uint)
                    .wrapping_mul(column)
                    .wrapping_add(row) as isize,
            ) = previous[(4 as ::core::ffi::c_uint)
                .wrapping_mul(column.wrapping_add(row) & 3 as ::core::ffi::c_uint)
                .wrapping_add(row) as usize];
            column = column.wrapping_add(1);
        }
        row = row.wrapping_add(1);
    }
}
unsafe extern "C" fn inverse_shift_rows(mut state: *mut uint8_t) {
    let mut previous: [uint8_t; 16] = [0; 16];
    let mut row: ::core::ffi::c_uint = 0;
    let mut column: ::core::ffi::c_uint = 0;
    memcpy(
        &raw mut previous as *mut uint8_t as *mut ::core::ffi::c_void,
        state as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[uint8_t; 16]>() as size_t,
    );
    row = 0 as ::core::ffi::c_uint;
    while row < 4 as ::core::ffi::c_uint {
        column = 0 as ::core::ffi::c_uint;
        while column < 4 as ::core::ffi::c_uint {
            *state.offset(
                (4 as ::core::ffi::c_uint)
                    .wrapping_mul(column)
                    .wrapping_add(row) as isize,
            ) = previous[(4 as ::core::ffi::c_uint)
                .wrapping_mul(
                    column
                        .wrapping_sub(row)
                        .wrapping_add(4 as ::core::ffi::c_uint)
                        & 3 as ::core::ffi::c_uint,
                )
                .wrapping_add(row) as usize];
            column = column.wrapping_add(1);
        }
        row = row.wrapping_add(1);
    }
}
unsafe extern "C" fn mix_columns(mut state: *mut uint8_t) {
    let mut column: ::core::ffi::c_uint = 0;
    column = 0 as ::core::ffi::c_uint;
    while column < 4 as ::core::ffi::c_uint {
        let mut offset: ::core::ffi::c_uint = column.wrapping_mul(4 as ::core::ffi::c_uint);
        let mut a: uint8_t = *state.offset(offset as isize);
        let mut b: uint8_t = *state.offset(offset.wrapping_add(1 as ::core::ffi::c_uint) as isize);
        let mut c: uint8_t = *state.offset(offset.wrapping_add(2 as ::core::ffi::c_uint) as isize);
        let mut d: uint8_t = *state.offset(offset.wrapping_add(3 as ::core::ffi::c_uint) as isize);
        *state.offset(offset as isize) = (gf_multiply(a, 2 as uint8_t) as ::core::ffi::c_int
            ^ gf_multiply(b, 3 as uint8_t) as ::core::ffi::c_int
            ^ c as ::core::ffi::c_int
            ^ d as ::core::ffi::c_int) as uint8_t;
        *state.offset(offset.wrapping_add(1 as ::core::ffi::c_uint) as isize) =
            (a as ::core::ffi::c_int
                ^ gf_multiply(b, 2 as uint8_t) as ::core::ffi::c_int
                ^ gf_multiply(c, 3 as uint8_t) as ::core::ffi::c_int
                ^ d as ::core::ffi::c_int) as uint8_t;
        *state.offset(offset.wrapping_add(2 as ::core::ffi::c_uint) as isize) =
            (a as ::core::ffi::c_int
                ^ b as ::core::ffi::c_int
                ^ gf_multiply(c, 2 as uint8_t) as ::core::ffi::c_int
                ^ gf_multiply(d, 3 as uint8_t) as ::core::ffi::c_int) as uint8_t;
        *state.offset(offset.wrapping_add(3 as ::core::ffi::c_uint) as isize) =
            (gf_multiply(a, 3 as uint8_t) as ::core::ffi::c_int
                ^ b as ::core::ffi::c_int
                ^ c as ::core::ffi::c_int
                ^ gf_multiply(d, 2 as uint8_t) as ::core::ffi::c_int) as uint8_t;
        column = column.wrapping_add(1);
    }
}
unsafe extern "C" fn inverse_mix_columns(mut state: *mut uint8_t) {
    let mut column: ::core::ffi::c_uint = 0;
    column = 0 as ::core::ffi::c_uint;
    while column < 4 as ::core::ffi::c_uint {
        let mut offset: ::core::ffi::c_uint = column.wrapping_mul(4 as ::core::ffi::c_uint);
        let mut a: uint8_t = *state.offset(offset as isize);
        let mut b: uint8_t = *state.offset(offset.wrapping_add(1 as ::core::ffi::c_uint) as isize);
        let mut c: uint8_t = *state.offset(offset.wrapping_add(2 as ::core::ffi::c_uint) as isize);
        let mut d: uint8_t = *state.offset(offset.wrapping_add(3 as ::core::ffi::c_uint) as isize);
        *state.offset(offset as isize) = (gf_multiply(a, 14 as uint8_t) as ::core::ffi::c_int
            ^ gf_multiply(b, 11 as uint8_t) as ::core::ffi::c_int
            ^ gf_multiply(c, 13 as uint8_t) as ::core::ffi::c_int
            ^ gf_multiply(d, 9 as uint8_t) as ::core::ffi::c_int)
            as uint8_t;
        *state.offset(offset.wrapping_add(1 as ::core::ffi::c_uint) as isize) =
            (gf_multiply(a, 9 as uint8_t) as ::core::ffi::c_int
                ^ gf_multiply(b, 14 as uint8_t) as ::core::ffi::c_int
                ^ gf_multiply(c, 11 as uint8_t) as ::core::ffi::c_int
                ^ gf_multiply(d, 13 as uint8_t) as ::core::ffi::c_int) as uint8_t;
        *state.offset(offset.wrapping_add(2 as ::core::ffi::c_uint) as isize) =
            (gf_multiply(a, 13 as uint8_t) as ::core::ffi::c_int
                ^ gf_multiply(b, 9 as uint8_t) as ::core::ffi::c_int
                ^ gf_multiply(c, 14 as uint8_t) as ::core::ffi::c_int
                ^ gf_multiply(d, 11 as uint8_t) as ::core::ffi::c_int) as uint8_t;
        *state.offset(offset.wrapping_add(3 as ::core::ffi::c_uint) as isize) =
            (gf_multiply(a, 11 as uint8_t) as ::core::ffi::c_int
                ^ gf_multiply(b, 13 as uint8_t) as ::core::ffi::c_int
                ^ gf_multiply(c, 9 as uint8_t) as ::core::ffi::c_int
                ^ gf_multiply(d, 14 as uint8_t) as ::core::ffi::c_int) as uint8_t;
        column = column.wrapping_add(1);
    }
}
unsafe extern "C" fn xor_key(mut state: *mut uint8_t, mut key: *const uint8_t) {
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < 16 as ::core::ffi::c_uint {
        let ref mut fresh0 = *state.offset(i as isize);
        *fresh0 = (*fresh0 as ::core::ffi::c_int ^ *key.offset(i as isize) as ::core::ffi::c_int)
            as uint8_t;
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn encrypt_block(mut state: *mut uint8_t, mut keys: *const [uint8_t; 16]) {
    let mut round: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    xor_key(
        state,
        &raw const *keys.offset(0 as ::core::ffi::c_int as isize) as *const uint8_t,
    );
    i = 0 as ::core::ffi::c_uint;
    while i < 16 as ::core::ffi::c_uint {
        *state.offset(i as isize) = aes_sbox[*state.offset(i as isize) as usize];
        i = i.wrapping_add(1);
    }
    shift_rows(state);
    round = 1 as ::core::ffi::c_uint;
    while round < 10 as ::core::ffi::c_uint {
        mix_columns(state);
        xor_key(
            state,
            &raw const *keys.offset(round as isize) as *const uint8_t,
        );
        i = 0 as ::core::ffi::c_uint;
        while i < 16 as ::core::ffi::c_uint {
            *state.offset(i as isize) = aes_sbox[*state.offset(i as isize) as usize];
            i = i.wrapping_add(1);
        }
        shift_rows(state);
        round = round.wrapping_add(1);
    }
    xor_key(
        state,
        &raw const *keys.offset(10 as ::core::ffi::c_int as isize) as *const uint8_t,
    );
}
unsafe extern "C" fn decrypt_block(
    mut state: *mut uint8_t,
    mut keys: *const [uint8_t; 16],
    mut inverse_sbox: *const uint8_t,
) {
    let mut round: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_uint = 0;
    xor_key(
        state,
        &raw const *keys.offset(10 as ::core::ffi::c_int as isize) as *const uint8_t,
    );
    round = 9 as ::core::ffi::c_int;
    while round > 0 as ::core::ffi::c_int {
        inverse_shift_rows(state);
        i = 0 as ::core::ffi::c_uint;
        while i < 16 as ::core::ffi::c_uint {
            *state.offset(i as isize) = *inverse_sbox.offset(*state.offset(i as isize) as isize);
            i = i.wrapping_add(1);
        }
        xor_key(
            state,
            &raw const *keys.offset(round as isize) as *const uint8_t,
        );
        inverse_mix_columns(state);
        round -= 1;
    }
    inverse_shift_rows(state);
    i = 0 as ::core::ffi::c_uint;
    while i < 16 as ::core::ffi::c_uint {
        *state.offset(i as isize) = *inverse_sbox.offset(*state.offset(i as isize) as isize);
        i = i.wrapping_add(1);
    }
    xor_key(
        state,
        &raw const *keys.offset(0 as ::core::ffi::c_int as isize) as *const uint8_t,
    );
}
unsafe extern "C" fn fairplay_v2_encrypt_sap(
    mut mode: uint8_t,
    mut plaintext: *const uint8_t,
    mut encrypted: *mut uint8_t,
) -> ::core::ffi::c_int {
    let mut keys: [[uint8_t; 16]; 11] = [[0; 16]; 11];
    let mut previous: [uint8_t; 16] = [
        0 as ::core::ffi::c_int as uint8_t,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    let mut block: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut result: ::core::ffi::c_int = 0;
    if plaintext.is_null()
        || encrypted.is_null()
        || mode as ::core::ffi::c_int >= 4 as ::core::ffi::c_int
    {
        return FAIRPLAY_V2_INVALID as ::core::ffi::c_int;
    }
    result = decode_round_keys(mode, &raw mut keys as *mut [uint8_t; 16]);
    if result != FAIRPLAY_V2_OK as ::core::ffi::c_int {
        return result;
    }
    block = 0 as ::core::ffi::c_uint;
    while block < 8 as ::core::ffi::c_uint {
        let mut state: [uint8_t; 16] = [0; 16];
        i = 0 as ::core::ffi::c_uint;
        while i < 16 as ::core::ffi::c_uint {
            state[i as usize] = (*plaintext.offset(
                block
                    .wrapping_mul(16 as ::core::ffi::c_uint)
                    .wrapping_add(i) as isize,
            ) as ::core::ffi::c_int
                ^ input_masks[mode as usize][i as usize] as ::core::ffi::c_int)
                as uint8_t;
            if block > 0 as ::core::ffi::c_uint {
                state[i as usize] = (state[i as usize] as ::core::ffi::c_int
                    ^ (previous[i as usize] as ::core::ffi::c_int
                        ^ chain_masks[mode as usize][i as usize] as ::core::ffi::c_int))
                    as uint8_t;
            }
            i = i.wrapping_add(1);
        }
        encrypt_block(
            &raw mut state as *mut uint8_t,
            &raw mut keys as *mut [uint8_t; 16] as *const [uint8_t; 16],
        );
        memcpy(
            &raw mut previous as *mut uint8_t as *mut ::core::ffi::c_void,
            &raw mut state as *mut uint8_t as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[uint8_t; 16]>() as size_t,
        );
        i = 0 as ::core::ffi::c_uint;
        while i < 16 as ::core::ffi::c_uint {
            *encrypted.offset(
                block
                    .wrapping_mul(16 as ::core::ffi::c_uint)
                    .wrapping_add(i) as isize,
            ) = (state[i as usize] as ::core::ffi::c_int
                ^ output_masks[mode as usize][i as usize] as ::core::ffi::c_int)
                as uint8_t;
            i = i.wrapping_add(1);
        }
        block = block.wrapping_add(1);
    }
    OPENSSL_cleanse(
        &raw mut keys as *mut [uint8_t; 16] as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<[[uint8_t; 16]; 11]>() as size_t,
    );
    return FAIRPLAY_V2_OK as ::core::ffi::c_int;
}
unsafe extern "C" fn fairplay_v2_decrypt_sap(
    mut mode: uint8_t,
    mut encrypted: *const uint8_t,
    mut plaintext: *mut uint8_t,
) -> ::core::ffi::c_int {
    let mut keys: [[uint8_t; 16]; 11] = [[0; 16]; 11];
    let mut inverse_sbox: [uint8_t; 256] = [0; 256];
    let mut previous: [uint8_t; 16] = [
        0 as ::core::ffi::c_int as uint8_t,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    let mut block: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut result: ::core::ffi::c_int = 0;
    if encrypted.is_null()
        || plaintext.is_null()
        || mode as ::core::ffi::c_int >= 4 as ::core::ffi::c_int
    {
        return FAIRPLAY_V2_INVALID as ::core::ffi::c_int;
    }
    result = decode_round_keys(mode, &raw mut keys as *mut [uint8_t; 16]);
    if result != FAIRPLAY_V2_OK as ::core::ffi::c_int {
        return result;
    }
    i = 0 as ::core::ffi::c_uint;
    while i < 256 as ::core::ffi::c_uint {
        inverse_sbox[aes_sbox[i as usize] as usize] = i as uint8_t;
        i = i.wrapping_add(1);
    }
    block = 0 as ::core::ffi::c_uint;
    while block < 8 as ::core::ffi::c_uint {
        let mut state: [uint8_t; 16] = [0; 16];
        let mut current: [uint8_t; 16] = [0; 16];
        i = 0 as ::core::ffi::c_uint;
        while i < 16 as ::core::ffi::c_uint {
            state[i as usize] = (*encrypted.offset(
                block
                    .wrapping_mul(16 as ::core::ffi::c_uint)
                    .wrapping_add(i) as isize,
            ) as ::core::ffi::c_int
                ^ output_masks[mode as usize][i as usize] as ::core::ffi::c_int)
                as uint8_t;
            i = i.wrapping_add(1);
        }
        memcpy(
            &raw mut current as *mut uint8_t as *mut ::core::ffi::c_void,
            &raw mut state as *mut uint8_t as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[uint8_t; 16]>() as size_t,
        );
        decrypt_block(
            &raw mut state as *mut uint8_t,
            &raw mut keys as *mut [uint8_t; 16] as *const [uint8_t; 16],
            &raw mut inverse_sbox as *mut uint8_t as *const uint8_t,
        );
        i = 0 as ::core::ffi::c_uint;
        while i < 16 as ::core::ffi::c_uint {
            *plaintext.offset(
                block
                    .wrapping_mul(16 as ::core::ffi::c_uint)
                    .wrapping_add(i) as isize,
            ) = (state[i as usize] as ::core::ffi::c_int
                ^ input_masks[mode as usize][i as usize] as ::core::ffi::c_int)
                as uint8_t;
            if block > 0 as ::core::ffi::c_uint {
                let ref mut fresh1 = *plaintext.offset(
                    block
                        .wrapping_mul(16 as ::core::ffi::c_uint)
                        .wrapping_add(i) as isize,
                );
                *fresh1 = (*fresh1 as ::core::ffi::c_int
                    ^ (previous[i as usize] as ::core::ffi::c_int
                        ^ chain_masks[mode as usize][i as usize] as ::core::ffi::c_int))
                    as uint8_t;
            }
            i = i.wrapping_add(1);
        }
        memcpy(
            &raw mut previous as *mut uint8_t as *mut ::core::ffi::c_void,
            &raw mut current as *mut uint8_t as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[uint8_t; 16]>() as size_t,
        );
        block = block.wrapping_add(1);
    }
    OPENSSL_cleanse(
        &raw mut keys as *mut [uint8_t; 16] as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<[[uint8_t; 16]; 11]>() as size_t,
    );
    OPENSSL_cleanse(
        &raw mut inverse_sbox as *mut uint8_t as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<[uint8_t; 256]>() as size_t,
    );
    return FAIRPLAY_V2_OK as ::core::ffi::c_int;
}
unsafe extern "C" fn load_be32(mut input: *const uint8_t) -> uint32_t {
    return (*input.offset(0 as ::core::ffi::c_int as isize) as uint32_t)
        << 24 as ::core::ffi::c_int
        | (*input.offset(1 as ::core::ffi::c_int as isize) as uint32_t)
            << 16 as ::core::ffi::c_int
        | (*input.offset(2 as ::core::ffi::c_int as isize) as uint32_t) << 8 as ::core::ffi::c_int
        | *input.offset(3 as ::core::ffi::c_int as isize) as uint32_t;
}
unsafe extern "C" fn store_be32(mut output: *mut uint8_t, mut value: uint32_t) {
    *output.offset(0 as ::core::ffi::c_int as isize) =
        (value >> 24 as ::core::ffi::c_int) as uint8_t;
    *output.offset(1 as ::core::ffi::c_int as isize) =
        (value >> 16 as ::core::ffi::c_int) as uint8_t;
    *output.offset(2 as ::core::ffi::c_int as isize) =
        (value >> 8 as ::core::ffi::c_int) as uint8_t;
    *output.offset(3 as ::core::ffi::c_int as isize) = value as uint8_t;
}
unsafe extern "C" fn valid_record(
    mut record: *const uint8_t,
    mut type_0: uint8_t,
    mut payload_length: uint32_t,
) -> ::core::ffi::c_int {
    return (memcmp(
        record as *const ::core::ffi::c_void,
        b"FPLY\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        4 as size_t,
    ) == 0 as ::core::ffi::c_int
        && *record.offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 2 as ::core::ffi::c_int
        && *record.offset(5 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 1 as ::core::ffi::c_int
        && *record.offset(6 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == type_0 as ::core::ffi::c_int
        && *record.offset(7 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 0 as ::core::ffi::c_int
        && load_be32(record.offset(8 as ::core::ffi::c_int as isize)) == payload_length)
        as ::core::ffi::c_int;
}
unsafe extern "C" fn record_header(
    mut record: *mut uint8_t,
    mut type_0: uint8_t,
    mut payload_length: uint32_t,
) {
    memcpy(
        record as *mut ::core::ffi::c_void,
        b"FPLY\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        4 as size_t,
    );
    *record.offset(4 as ::core::ffi::c_int as isize) = 2 as uint8_t;
    *record.offset(5 as ::core::ffi::c_int as isize) = 1 as uint8_t;
    *record.offset(6 as ::core::ffi::c_int as isize) = type_0;
    *record.offset(7 as ::core::ffi::c_int as isize) = 0 as uint8_t;
    store_be32(
        record.offset(8 as ::core::ffi::c_int as isize),
        payload_length,
    );
}
unsafe extern "C" fn derive_mac_key(
    mut sender_sap: *const uint8_t,
    mut receiver_sap: *const uint8_t,
    mut key: *mut uint8_t,
) -> ::core::ffi::c_int {
    let mut digest: *mut EVP_MD_CTX = EVP_MD_CTX_new();
    let mut length: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut ok: ::core::ffi::c_int = 0;
    if digest.is_null() {
        return FAIRPLAY_V2_NOMEM as ::core::ffi::c_int;
    }
    ok = (EVP_DigestInit_ex(digest, EVP_sha1(), ::core::ptr::null_mut::<ENGINE>())
        == 1 as ::core::ffi::c_int
        && EVP_DigestUpdate(
            digest,
            &raw const mac_prefix as *const uint8_t as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[uint8_t; 16]>() as size_t,
        ) == 1 as ::core::ffi::c_int
        && EVP_DigestUpdate(
            digest,
            sender_sap as *const ::core::ffi::c_void,
            128 as size_t,
        ) == 1 as ::core::ffi::c_int
        && EVP_DigestUpdate(
            digest,
            receiver_sap as *const ::core::ffi::c_void,
            128 as size_t,
        ) == 1 as ::core::ffi::c_int
        && EVP_DigestUpdate(
            digest,
            &raw const mac_suffix as *const uint8_t as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[uint8_t; 16]>() as size_t,
        ) == 1 as ::core::ffi::c_int
        && EVP_DigestFinal_ex(digest, key as *mut ::core::ffi::c_uchar, &raw mut length)
            == 1 as ::core::ffi::c_int
        && length == 20 as ::core::ffi::c_uint) as ::core::ffi::c_int;
    EVP_MD_CTX_free(digest);
    return if ok != 0 {
        FAIRPLAY_V2_OK as ::core::ffi::c_int
    } else {
        FAIRPLAY_V2_CRYPTO as ::core::ffi::c_int
    };
}
unsafe extern "C" fn derive_wrapping_key(
    mut sender_sap: *const uint8_t,
    mut receiver_sap: *const uint8_t,
    mut key: *mut uint8_t,
) -> ::core::ffi::c_int {
    let mut digest: *mut EVP_MD_CTX = EVP_MD_CTX_new();
    let mut length: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut ok: ::core::ffi::c_int = 0;
    if digest.is_null() {
        return FAIRPLAY_V2_NOMEM as ::core::ffi::c_int;
    }
    ok = (EVP_DigestInit_ex(digest, EVP_md5(), ::core::ptr::null_mut::<ENGINE>())
        == 1 as ::core::ffi::c_int
        && EVP_DigestUpdate(
            digest,
            &raw const wrapping_prefix as *const uint8_t as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[uint8_t; 16]>() as size_t,
        ) == 1 as ::core::ffi::c_int
        && EVP_DigestUpdate(
            digest,
            sender_sap as *const ::core::ffi::c_void,
            128 as size_t,
        ) == 1 as ::core::ffi::c_int
        && EVP_DigestUpdate(
            digest,
            receiver_sap as *const ::core::ffi::c_void,
            128 as size_t,
        ) == 1 as ::core::ffi::c_int
        && EVP_DigestUpdate(
            digest,
            &raw const wrapping_suffix as *const uint8_t as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[uint8_t; 16]>() as size_t,
        ) == 1 as ::core::ffi::c_int
        && EVP_DigestFinal_ex(digest, key as *mut ::core::ffi::c_uchar, &raw mut length)
            == 1 as ::core::ffi::c_int
        && length == 16 as ::core::ffi::c_uint) as ::core::ffi::c_int;
    EVP_MD_CTX_free(digest);
    return if ok != 0 {
        FAIRPLAY_V2_OK as ::core::ffi::c_int
    } else {
        FAIRPLAY_V2_CRYPTO as ::core::ffi::c_int
    };
}
unsafe extern "C" fn decrypt_wrapped_block(
    mut key: *const uint8_t,
    mut encrypted: *const uint8_t,
    mut plaintext: *mut uint8_t,
) -> ::core::ffi::c_int {
    let mut cipher: *mut EVP_CIPHER_CTX = EVP_CIPHER_CTX_new();
    let mut written: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut final_written: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ok: ::core::ffi::c_int = 0;
    if cipher.is_null() {
        return FAIRPLAY_V2_NOMEM as ::core::ffi::c_int;
    }
    ok = (EVP_DecryptInit_ex(
        cipher,
        EVP_aes_128_ecb(),
        ::core::ptr::null_mut::<ENGINE>(),
        key as *const ::core::ffi::c_uchar,
        ::core::ptr::null::<::core::ffi::c_uchar>(),
    ) == 1 as ::core::ffi::c_int
        && EVP_CIPHER_CTX_set_padding(cipher, 0 as ::core::ffi::c_int) == 1 as ::core::ffi::c_int
        && EVP_DecryptUpdate(
            cipher,
            plaintext as *mut ::core::ffi::c_uchar,
            &raw mut written,
            encrypted as *const ::core::ffi::c_uchar,
            16 as ::core::ffi::c_int,
        ) == 1 as ::core::ffi::c_int
        && written == 16 as ::core::ffi::c_int
        && EVP_DecryptFinal_ex(
            cipher,
            plaintext.offset(written as isize),
            &raw mut final_written,
        ) == 1 as ::core::ffi::c_int
        && final_written == 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    EVP_CIPHER_CTX_free(cipher);
    return if ok != 0 {
        FAIRPLAY_V2_OK as ::core::ffi::c_int
    } else {
        FAIRPLAY_V2_CRYPTO as ::core::ffi::c_int
    };
}
unsafe extern "C" fn confirmation(
    mut sender_sap: *const uint8_t,
    mut receiver_sap: *const uint8_t,
    mut output: *mut uint8_t,
) -> ::core::ffi::c_int {
    static mut input: [uint8_t; 2] = [
        2 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
    ];
    let mut key: [uint8_t; 20] = [0; 20];
    let mut length: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut result: ::core::ffi::c_int =
        derive_mac_key(sender_sap, receiver_sap, &raw mut key as *mut uint8_t);
    if result != FAIRPLAY_V2_OK as ::core::ffi::c_int {
        return result;
    }
    if HMAC(
        EVP_sha1(),
        &raw mut key as *mut uint8_t as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[uint8_t; 20]>() as ::core::ffi::c_int,
        &raw const input as *const ::core::ffi::c_uchar,
        ::core::mem::size_of::<[uint8_t; 2]>() as size_t,
        output as *mut ::core::ffi::c_uchar,
        &raw mut length,
    )
    .is_null()
        || length != 20 as ::core::ffi::c_uint
    {
        OPENSSL_cleanse(
            &raw mut key as *mut uint8_t as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<[uint8_t; 20]>() as size_t,
        );
        return FAIRPLAY_V2_CRYPTO as ::core::ffi::c_int;
    }
    OPENSSL_cleanse(
        &raw mut key as *mut uint8_t as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<[uint8_t; 20]>() as size_t,
    );
    return FAIRPLAY_V2_OK as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fairplay_v2_init() -> *mut fairplay_v2_t {
    let mut fairplay: *mut fairplay_v2_t = calloc(
        1 as size_t,
        ::core::mem::size_of::<fairplay_v2_t>() as size_t,
    ) as *mut fairplay_v2_t;
    if fairplay.is_null() {
        return ::core::ptr::null_mut::<fairplay_v2_t>();
    }
    (*fairplay).receiver_sap[1 as ::core::ffi::c_int as usize] = 1 as uint8_t;
    if RAND_bytes(
        (&raw mut (*fairplay).receiver_sap as *mut uint8_t)
            .offset(2 as ::core::ffi::c_int as isize),
        126 as ::core::ffi::c_int,
    ) != 1 as ::core::ffi::c_int
    {
        fairplay_v2_destroy(fairplay);
        return ::core::ptr::null_mut::<fairplay_v2_t>();
    }
    return fairplay;
}
#[no_mangle]
pub unsafe extern "C" fn fairplay_v2_destroy(mut fairplay: *mut fairplay_v2_t) {
    if !fairplay.is_null() {
        OPENSSL_cleanse(
            fairplay as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<fairplay_v2_t>() as size_t,
        );
        free(fairplay as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn fairplay_v2_setup(
    mut fairplay: *mut fairplay_v2_t,
    mut request: *const uint8_t,
    mut response: *mut uint8_t,
) -> ::core::ffi::c_int {
    let mut result: ::core::ffi::c_int = 0;
    if !fairplay.is_null() {
        (*fairplay).has_setup = 0 as ::core::ffi::c_int;
        (*fairplay).has_handshake = 0 as ::core::ffi::c_int;
        OPENSSL_cleanse(
            &raw mut (*fairplay).sender_sap as *mut uint8_t as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<[uint8_t; 128]>() as size_t,
        );
    }
    if fairplay.is_null()
        || request.is_null()
        || response.is_null()
        || valid_record(request as *const uint8_t, 1 as uint8_t, 4 as uint32_t) == 0
        || *request.offset(12 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != 2 as ::core::ffi::c_int
        || *request.offset(13 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != 0 as ::core::ffi::c_int
        || *request.offset(14 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            >= 4 as ::core::ffi::c_int
        || *request.offset(15 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != 0xbb as ::core::ffi::c_int
    {
        return FAIRPLAY_V2_INVALID as ::core::ffi::c_int;
    }
    memset(
        response as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        142 as size_t,
    );
    record_header(response as *mut uint8_t, 2 as uint8_t, 130 as uint32_t);
    *response.offset(12 as ::core::ffi::c_int as isize) = 2 as uint8_t;
    *response.offset(13 as ::core::ffi::c_int as isize) =
        *request.offset(14 as ::core::ffi::c_int as isize);
    result = fairplay_v2_encrypt_sap(
        *request.offset(14 as ::core::ffi::c_int as isize),
        &raw mut (*fairplay).receiver_sap as *mut uint8_t as *const uint8_t,
        response.offset(14 as ::core::ffi::c_int as isize),
    );
    if result != FAIRPLAY_V2_OK as ::core::ffi::c_int {
        return result;
    }
    (*fairplay).mode = *request.offset(14 as ::core::ffi::c_int as isize);
    (*fairplay).has_setup = 1 as ::core::ffi::c_int;
    (*fairplay).has_handshake = 0 as ::core::ffi::c_int;
    OPENSSL_cleanse(
        &raw mut (*fairplay).sender_sap as *mut uint8_t as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<[uint8_t; 128]>() as size_t,
    );
    return FAIRPLAY_V2_OK as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fairplay_v2_handshake(
    mut fairplay: *mut fairplay_v2_t,
    mut request: *const uint8_t,
    mut response: *mut uint8_t,
) -> ::core::ffi::c_int {
    let mut expected: [uint8_t; 20] = [0; 20];
    let mut result: ::core::ffi::c_int = 0;
    if !fairplay.is_null() {
        (*fairplay).has_handshake = 0 as ::core::ffi::c_int;
        OPENSSL_cleanse(
            &raw mut (*fairplay).sender_sap as *mut uint8_t as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<[uint8_t; 128]>() as size_t,
        );
    }
    if fairplay.is_null()
        || request.is_null()
        || response.is_null()
        || (*fairplay).has_setup == 0
        || valid_record(request as *const uint8_t, 3 as uint8_t, 152 as uint32_t) == 0
        || *request.offset(12 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != (*fairplay).mode as ::core::ffi::c_int
        || memcmp(
            request.offset(13 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
            b"\x8F\x1A\x9C\0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            3 as size_t,
        ) != 0 as ::core::ffi::c_int
    {
        return FAIRPLAY_V2_INVALID as ::core::ffi::c_int;
    }
    result = fairplay_v2_decrypt_sap(
        (*fairplay).mode,
        request.offset(16 as ::core::ffi::c_int as isize),
        &raw mut (*fairplay).sender_sap as *mut uint8_t,
    );
    if result != FAIRPLAY_V2_OK as ::core::ffi::c_int {
        return result;
    }
    result = confirmation(
        &raw mut (*fairplay).sender_sap as *mut uint8_t as *const uint8_t,
        &raw mut (*fairplay).receiver_sap as *mut uint8_t as *const uint8_t,
        &raw mut expected as *mut uint8_t,
    );
    if result != FAIRPLAY_V2_OK as ::core::ffi::c_int {
        return result;
    }
    if CRYPTO_memcmp(
        &raw mut expected as *mut uint8_t as *const ::core::ffi::c_void,
        request.offset(144 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[uint8_t; 20]>() as size_t,
    ) != 0 as ::core::ffi::c_int
    {
        OPENSSL_cleanse(
            &raw mut expected as *mut uint8_t as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<[uint8_t; 20]>() as size_t,
        );
        OPENSSL_cleanse(
            &raw mut (*fairplay).sender_sap as *mut uint8_t as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<[uint8_t; 128]>() as size_t,
        );
        return FAIRPLAY_V2_INVALID as ::core::ffi::c_int;
    }
    record_header(response as *mut uint8_t, 4 as uint8_t, 20 as uint32_t);
    memcpy(
        response.offset(12 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
        &raw mut expected as *mut uint8_t as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[uint8_t; 20]>() as size_t,
    );
    OPENSSL_cleanse(
        &raw mut expected as *mut uint8_t as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<[uint8_t; 20]>() as size_t,
    );
    (*fairplay).has_handshake = 1 as ::core::ffi::c_int;
    return FAIRPLAY_V2_OK as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fairplay_v2_decrypt_key(
    mut fairplay: *mut fairplay_v2_t,
    mut encrypted_key: *const uint8_t,
    mut raw_key: *mut uint8_t,
) -> ::core::ffi::c_int {
    let mut wrapping_key: [uint8_t; 16] = [
        0 as ::core::ffi::c_int as uint8_t,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    let mut mac_key: [uint8_t; 20] = [
        0 as ::core::ffi::c_int as uint8_t,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    let mut recovered: [uint8_t; 16] = [
        0 as ::core::ffi::c_int as uint8_t,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    let mut authenticated: [uint8_t; 52] = [
        0 as ::core::ffi::c_int as uint8_t,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    let mut expected: [uint8_t; 20] = [
        0 as ::core::ffi::c_int as uint8_t,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    let mut expected_length: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut i: ::core::ffi::c_uint = 0;
    let mut result: ::core::ffi::c_int = 0;
    if raw_key.is_null() {
        return FAIRPLAY_V2_INVALID as ::core::ffi::c_int;
    }
    memset(
        raw_key as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        16 as size_t,
    );
    if fairplay.is_null() || encrypted_key.is_null() || (*fairplay).has_handshake == 0 {
        return FAIRPLAY_V2_INVALID as ::core::ffi::c_int;
    }
    if memcmp(
        encrypted_key as *const ::core::ffi::c_void,
        b"FPLY\x01\x02\x01\0\0" as *const u8 as *const ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        8 as size_t,
    ) != 0 as ::core::ffi::c_int
        || load_be32(encrypted_key.offset(8 as ::core::ffi::c_int as isize)) != 60 as uint32_t
        || load_be32(encrypted_key.offset(12 as ::core::ffi::c_int as isize)) != 0 as uint32_t
        || load_be32(encrypted_key.offset(32 as ::core::ffi::c_int as isize)) != 16 as uint32_t
    {
        return FAIRPLAY_V2_INVALID as ::core::ffi::c_int;
    }
    result = derive_wrapping_key(
        &raw mut (*fairplay).sender_sap as *mut uint8_t as *const uint8_t,
        &raw mut (*fairplay).receiver_sap as *mut uint8_t as *const uint8_t,
        &raw mut wrapping_key as *mut uint8_t,
    );
    if !(result != FAIRPLAY_V2_OK as ::core::ffi::c_int) {
        result = decrypt_wrapped_block(
            &raw mut wrapping_key as *mut uint8_t as *const uint8_t,
            encrypted_key.offset(56 as ::core::ffi::c_int as isize),
            &raw mut recovered as *mut uint8_t,
        );
        if !(result != FAIRPLAY_V2_OK as ::core::ffi::c_int) {
            i = 0 as ::core::ffi::c_uint;
            while (i as usize) < ::core::mem::size_of::<[uint8_t; 16]>() as usize {
                recovered[i as usize] = (recovered[i as usize] as ::core::ffi::c_int
                    ^ *encrypted_key.offset((16 as ::core::ffi::c_uint).wrapping_add(i) as isize)
                        as ::core::ffi::c_int) as uint8_t;
                i = i.wrapping_add(1);
            }
            result = derive_mac_key(
                &raw mut (*fairplay).sender_sap as *mut uint8_t as *const uint8_t,
                &raw mut (*fairplay).receiver_sap as *mut uint8_t as *const uint8_t,
                &raw mut mac_key as *mut uint8_t,
            );
            if !(result != FAIRPLAY_V2_OK as ::core::ffi::c_int) {
                memcpy(
                    &raw mut authenticated as *mut uint8_t as *mut ::core::ffi::c_void,
                    encrypted_key as *const ::core::ffi::c_void,
                    36 as size_t,
                );
                memcpy(
                    (&raw mut authenticated as *mut uint8_t)
                        .offset(36 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_void,
                    &raw mut recovered as *mut uint8_t as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<[uint8_t; 16]>() as size_t,
                );
                if HMAC(
                    EVP_sha1(),
                    &raw mut mac_key as *mut uint8_t as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<[uint8_t; 20]>() as ::core::ffi::c_int,
                    &raw mut authenticated as *mut uint8_t,
                    ::core::mem::size_of::<[uint8_t; 52]>() as size_t,
                    &raw mut expected as *mut ::core::ffi::c_uchar,
                    &raw mut expected_length,
                )
                .is_null()
                    || expected_length as usize != ::core::mem::size_of::<[uint8_t; 20]>() as usize
                {
                    result = FAIRPLAY_V2_CRYPTO as ::core::ffi::c_int;
                } else if CRYPTO_memcmp(
                    &raw mut expected as *mut uint8_t as *const ::core::ffi::c_void,
                    encrypted_key.offset(36 as ::core::ffi::c_int as isize)
                        as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<[uint8_t; 20]>() as size_t,
                ) != 0 as ::core::ffi::c_int
                {
                    result = FAIRPLAY_V2_INVALID as ::core::ffi::c_int;
                } else {
                    memcpy(
                        raw_key as *mut ::core::ffi::c_void,
                        &raw mut recovered as *mut uint8_t as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<[uint8_t; 16]>() as size_t,
                    );
                    result = FAIRPLAY_V2_OK as ::core::ffi::c_int;
                }
            }
        }
    }
    OPENSSL_cleanse(
        &raw mut wrapping_key as *mut uint8_t as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<[uint8_t; 16]>() as size_t,
    );
    OPENSSL_cleanse(
        &raw mut mac_key as *mut uint8_t as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<[uint8_t; 20]>() as size_t,
    );
    OPENSSL_cleanse(
        &raw mut recovered as *mut uint8_t as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<[uint8_t; 16]>() as size_t,
    );
    OPENSSL_cleanse(
        &raw mut authenticated as *mut uint8_t as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<[uint8_t; 52]>() as size_t,
    );
    OPENSSL_cleanse(
        &raw mut expected as *mut uint8_t as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<[uint8_t; 20]>() as size_t,
    );
    return result;
}
