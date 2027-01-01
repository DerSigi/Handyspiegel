fn main() {
    let mut x = 0x2545F4914F6CDD1Du64;
    let mut rnd = |b: &mut [u8]| b.iter_mut().for_each(|v| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; *v = (x >> 24) as u8 });
    for n in 0..2000 {
        let (mut s, mut h, mut k) = ([0u8; 16], [0u8; 164], [0u8; 72]);
        rnd(&mut s); rnd(&mut h); rnd(&mut k);
        s[4] = 3; s[14] = (n % 4) as u8; h[4] = 3; h[12] = (n % 4) as u8;
        let mut fp = fairplay::FairPlay::default();
        let a = fp.setup(&s).unwrap(); let b = fp.handshake(&h).unwrap(); let c = fp.decrypt(&k).unwrap();
        for v in a.iter().chain(b.iter()).chain(c.iter()) { print!("{v:02x}"); }
        println!();
    }
}
