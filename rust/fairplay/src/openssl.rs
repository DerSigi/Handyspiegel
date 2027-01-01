//! Die wenigen OpenSSL-Funktionen, die der übersetzte v2-Code aufruft, in Rust.
use aes::cipher::{generic_array::GenericArray, BlockDecrypt, KeyInit};
use hmac::{Hmac, Mac};
use sha1::{Digest, Sha1};
use std::ffi::c_void;

enum Md {
    Leer,
    Md5(md5::Md5),
    Sha1(Sha1),
}
struct Cipher(Option<aes::Aes128>);

static MD5: u8 = 5;
static SHA1: u8 = 1;
static ECB: u8 = 128;

#[no_mangle]
extern "C" fn OPENSSL_cleanse(p: *mut c_void, len: usize) {
    for i in 0..len {
        unsafe { std::ptr::write_volatile((p as *mut u8).add(i), 0) }
    }
}
#[no_mangle]
unsafe extern "C" fn CRYPTO_memcmp(a: *const c_void, b: *const c_void, len: usize) -> i32 {
    let (a, b) = (std::slice::from_raw_parts(a as *const u8, len), std::slice::from_raw_parts(b as *const u8, len));
    a.iter().zip(b).fold(0, |d, (x, y)| d | (x ^ y)) as i32
}
#[no_mangle]
unsafe extern "C" fn RAND_bytes(buf: *mut u8, num: i32) -> i32 {
    getrandom::getrandom(std::slice::from_raw_parts_mut(buf, num as usize)).is_ok() as i32
}
#[no_mangle]
extern "C" fn EVP_md5() -> *const u8 {
    &MD5
}
#[no_mangle]
extern "C" fn EVP_sha1() -> *const u8 {
    &SHA1
}
#[no_mangle]
extern "C" fn EVP_aes_128_ecb() -> *const u8 {
    &ECB
}
#[no_mangle]
extern "C" fn EVP_MD_CTX_new() -> *mut Md {
    Box::into_raw(Box::new(Md::Leer))
}
#[no_mangle]
unsafe extern "C" fn EVP_MD_CTX_free(c: *mut Md) {
    if !c.is_null() {
        drop(Box::from_raw(c));
    }
}
#[no_mangle]
unsafe extern "C" fn EVP_DigestInit_ex(c: *mut Md, kind: *const u8, _e: *mut c_void) -> i32 {
    *c = if *kind == 5 { Md::Md5(Default::default()) } else { Md::Sha1(Default::default()) };
    1
}
#[no_mangle]
unsafe extern "C" fn EVP_DigestUpdate(c: *mut Md, d: *const c_void, len: usize) -> i32 {
    let d = std::slice::from_raw_parts(d as *const u8, len);
    match &mut *c {
        Md::Md5(h) => h.update(d),
        Md::Sha1(h) => h.update(d),
        Md::Leer => return 0,
    }
    1
}
#[no_mangle]
unsafe extern "C" fn EVP_DigestFinal_ex(c: *mut Md, out: *mut u8, len: *mut u32) -> i32 {
    let sum: Vec<u8> = match std::mem::replace(&mut *c, Md::Leer) {
        Md::Md5(h) => h.finalize().to_vec(),
        Md::Sha1(h) => h.finalize().to_vec(),
        Md::Leer => return 0,
    };
    std::ptr::copy_nonoverlapping(sum.as_ptr(), out, sum.len());
    if !len.is_null() {
        *len = sum.len() as u32;
    }
    1
}
#[no_mangle]
extern "C" fn EVP_CIPHER_CTX_new() -> *mut Cipher {
    Box::into_raw(Box::new(Cipher(None)))
}
#[no_mangle]
unsafe extern "C" fn EVP_CIPHER_CTX_free(c: *mut Cipher) {
    if !c.is_null() {
        drop(Box::from_raw(c));
    }
}
#[no_mangle]
extern "C" fn EVP_CIPHER_CTX_set_padding(_c: *mut Cipher, _pad: i32) -> i32 {
    1
}
#[no_mangle]
unsafe extern "C" fn EVP_DecryptInit_ex(c: *mut Cipher, _t: *const u8, _e: *mut c_void, key: *const u8, _iv: *const u8) -> i32 {
    (*c).0 = Some(aes::Aes128::new(GenericArray::from_slice(std::slice::from_raw_parts(key, 16))));
    1
}
#[no_mangle]
unsafe extern "C" fn EVP_DecryptUpdate(c: *mut Cipher, out: *mut u8, outl: *mut i32, input: *const u8, inl: i32) -> i32 {
    let Some(aes) = &(*c).0 else { return 0 };
    if inl % 16 != 0 {
        return 0;
    }
    for i in (0..inl as usize).step_by(16) {
        let mut b = GenericArray::clone_from_slice(std::slice::from_raw_parts(input.add(i), 16));
        aes.decrypt_block(&mut b);
        std::ptr::copy_nonoverlapping(b.as_ptr(), out.add(i), 16);
    }
    *outl = inl;
    1
}
#[no_mangle]
unsafe extern "C" fn EVP_DecryptFinal_ex(_c: *mut Cipher, _out: *mut u8, outl: *mut i32) -> i32 {
    *outl = 0;
    1
}
#[no_mangle]
unsafe extern "C" fn HMAC(_md: *const u8, key: *const c_void, key_len: i32, d: *const u8, n: usize, out: *mut u8, out_len: *mut u32) -> *mut u8 {
    let key = std::slice::from_raw_parts(key as *const u8, key_len as usize);
    let Ok(mut mac) = <Hmac<Sha1> as Mac>::new_from_slice(key) else { return std::ptr::null_mut() };
    mac.update(std::slice::from_raw_parts(d, n));
    let sum = mac.finalize().into_bytes();
    std::ptr::copy_nonoverlapping(sum.as_ptr(), out, sum.len());
    if !out_len.is_null() {
        *out_len = sum.len() as u32;
    }
    out
}
