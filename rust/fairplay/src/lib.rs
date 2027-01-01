//! Apples FairPlay-Handshake für die Bildschirmsynchronisierung.
//!
//! `playfair`, `omg_hax`, `hand_garble`, `modified_md5`, `sap_hash` und `fairplay_v2`
//! sind mit c2rust aus dem (bereits verschleierten) C-Code von UxPlay übersetzt und
//! deshalb unverändert maschinennah. Alles andere spricht nur mit [`FairPlay`].
#![allow(clippy::all, unused, non_snake_case, non_upper_case_globals)]

mod fairplay_v2;
mod hand_garble;
mod modified_md5;
mod omg_hax;
mod openssl;
mod playfair;
mod sap_hash;

static ANTWORTEN: &[u8; 568] = include_bytes!("antworten.bin");
const KOPF: [u8; 12] = [0x46, 0x50, 0x4c, 0x59, 0x03, 0x01, 0x04, 0x00, 0x00, 0x00, 0x00, 0x14];

enum Stand {
    Leer,
    V2(*mut fairplay_v2::fairplay_v2_t),
    V3(Option<Box<[u8; 164]>>),
}

/// Zustand einer Verbindung.
pub struct FairPlay(Stand);

// Der v2-Zustand gehört allein dieser Struktur.
unsafe impl Send for FairPlay {}

impl Default for FairPlay {
    fn default() -> Self {
        FairPlay(Stand::Leer)
    }
}

impl FairPlay {
    fn reset(&mut self) {
        if let Stand::V2(p) = self.0 {
            unsafe { fairplay_v2::fairplay_v2_destroy(p) }
        }
        self.0 = Stand::Leer;
    }

    /// Erste Nachricht (16 Byte) -> 142 Byte Antwort.
    pub fn setup(&mut self, req: &[u8]) -> Option<[u8; 142]> {
        if req.len() != 16 {
            return None;
        }
        self.reset();
        let mut res = [0u8; 142];
        if req[4] == 0x02 {
            let p = unsafe { fairplay_v2::fairplay_v2_init() };
            if p.is_null() {
                return None;
            }
            self.0 = Stand::V2(p);
            if unsafe { fairplay_v2::fairplay_v2_setup(p, req.as_ptr(), res.as_mut_ptr()) } != 0 {
                self.reset();
                return None;
            }
        } else {
            if req[4] != 0x03 || req[14] >= 4 {
                return None;
            }
            let i = req[14] as usize * 142;
            res.copy_from_slice(&ANTWORTEN[i..i + 142]);
            self.0 = Stand::V3(None);
        }
        Some(res)
    }

    /// Zweite Nachricht (164 Byte) -> 32 Byte Antwort.
    pub fn handshake(&mut self, req: &[u8]) -> Option<[u8; 32]> {
        if req.len() != 164 {
            return None;
        }
        let mut res = [0u8; 32];
        if req[4] == 0x02 {
            if let Stand::V2(p) = self.0 {
                let ok = unsafe { fairplay_v2::fairplay_v2_handshake(p, req.as_ptr(), res.as_mut_ptr()) };
                return (ok == 0).then_some(res);
            }
        }
        self.reset();
        if req[4] != 0x03 || req[12] >= 4 {
            return None;
        }
        self.0 = Stand::V3(Some(Box::new(req.try_into().ok()?)));
        res[..12].copy_from_slice(&KOPF);
        res[12..].copy_from_slice(&req[144..164]);
        Some(res)
    }

    /// Entschlüsselt den Sitzungsschlüssel aus SETUP (`ekey`, 72 Byte).
    pub fn decrypt(&mut self, ekey: &[u8]) -> Option<[u8; 16]> {
        if ekey.len() != 72 {
            return None;
        }
        let mut out = [0u8; 16];
        match &mut self.0 {
            Stand::V2(p) => {
                let ok = unsafe { fairplay_v2::fairplay_v2_decrypt_key(*p, ekey.as_ptr(), out.as_mut_ptr()) };
                (ok == 0).then_some(out)
            }
            Stand::V3(Some(msg)) => {
                let mut input = [0u8; 72];
                input.copy_from_slice(ekey);
                unsafe { playfair::playfair_decrypt(msg.as_mut_ptr(), input.as_mut_ptr(), out.as_mut_ptr()) }
                Some(out)
            }
            _ => None,
        }
    }
}

impl Drop for FairPlay {
    fn drop(&mut self) {
        self.reset();
    }
}
