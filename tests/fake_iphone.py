#!/usr/bin/env python3
"""Simuliertes iPhone: kompletter AirPlay-1-Handshake (Pairing, FairPlay, SETUP) und
verschluesselter H.264-/HEVC- und AAC-ELD-Strom gegen einen laufenden Empfaenger.

fake_iphone.py HOST PORT video.h264[,zweites.h264] [--audio ton.eld] [--fps 60] [--pin CODE] [--abort]"""
import argparse, ctypes, hashlib, os, plistlib, socket, struct, threading, time
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey, Ed25519PublicKey
from cryptography.hazmat.primitives.asymmetric.x25519 import X25519PrivateKey, X25519PublicKey
from cryptography.hazmat.primitives.ciphers import Cipher, algorithms, modes

ap = argparse.ArgumentParser()
ap.add_argument("host"); ap.add_argument("port", type=int); ap.add_argument("video", nargs="?")
ap.add_argument("--audio"); ap.add_argument("--fps", type=float, default=60); ap.add_argument("--name", default="Kais iPhone")
ap.add_argument("--pin"); ap.add_argument("--abort", action="store_true"); ap.add_argument("--playfair", default="/tmp/playfair.so")
ap.add_argument("--key", default="/tmp/fake_iphone.key"); ap.add_argument("--hold", type=float, default=0)
A = ap.parse_args()

t0 = time.monotonic() - 5000
def ntp(): t = time.monotonic() - t0; return (int(t) << 32) | int((t % 1) * 2**32)
E1900 = 2208988800
def ctr(k, iv): return Cipher(algorithms.AES(k), modes.CTR(iv)).encryptor()
def h512(*p): return hashlib.sha512(b"".join(p)).digest()

s = socket.create_connection((A.host, A.port)); s.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
f = s.makefile("rb"); cseq = 0; lock = threading.Lock()
def req(method, url, body=b"", ctype=None, extra=None, want=200):
    global cseq
    with lock:
        h = f"{method} {url} RTSP/1.0\r\nCSeq: {cseq}\r\nUser-Agent: AirPlay/745.83\r\n"; cseq += 1
        for k, v in (extra or {}).items(): h += f"{k}: {v}\r\n"
        if ctype: h += f"Content-Type: {ctype}\r\n"
        if body: h += f"Content-Length: {len(body)}\r\n"
        s.sendall(h.encode() + b"\r\n" + body)
        st = f.readline().decode().split(None, 2); n = 0
        while (l := f.readline().strip()):
            if l.lower().startswith(b"content-length:"): n = int(l.split(b":")[1])
        d = f.read(n)
    assert int(st[1]) == want, (method, url, st)
    return d
BP = "application/x-apple-binary-plist"
def plist(d): return plistlib.dumps(d, fmt=plistlib.FMT_BINARY)

info = plistlib.loads(req("GET", "/info"))
d = info["displays"][0]; print("Empfaenger:", info["name"], d["widthPixels"], "x", d["heightPixels"], "maxFPS", d["maxFPS"], hex(info["features"]))
if os.path.exists(A.key): ed = Ed25519PrivateKey.from_private_bytes(open(A.key, "rb").read())
else: ed = Ed25519PrivateKey.generate(); open(A.key, "wb").write(ed.private_bytes_raw())
edpub = ed.public_key().public_bytes_raw()
DEVID = "AA:BB:CC:DD:EE:01"

if A.pin:
    req("POST", "/pair-pin-start")
    pin = input("Code: ").strip() if A.pin == "?" else A.pin
    if pin.startswith("@"):                       # Code aus Datei (Test liest ihn aus dem Protokoll)
        time.sleep(1.5); import re
        pin = re.findall(r'PIN = "(\d+)"', open(pin[1:], encoding="utf-8", errors="replace").read())[-1]
    r = plistlib.loads(req("POST", "/pair-setup-pin", plist({"method": "pin", "user": DEVID}), BP))
    N = int("AC6BDB41324A9A9BF166DE5E1389582FAF72B6651987EE07FC3192943DB56050A37329CBB4A099ED8193E0757767A13DD52312AB4B03310D"
            "CD7F48A9DA04FD50E8083969EDB767B0CF6095179A163AB3661A05FBD5FAAAE82918A9962F0B93B855F97993EC975EEAA80D740ADBF4FF74"
            "7359D041D5C33EA71D281E446B14773BCA97B43A23FB801676BD207A436C6481F1D2B9078717461A5B9D32E688F87748544523B524B0D57D"
            "5EA77A2775D2ECFA032CFBDBF52FB3786160279004E57AE6AF874E7303CE53299CCC041C7BC308D82A5698F3A8D0C38271AE35F8E9DBFBB6"
            "94B5C803D89F7AE435DE236D525F54759B65E372FCD68EF20FA7111F9E4AFF73", 16)
    H = lambda *p: hashlib.sha1(b"".join(p)).digest(); I = lambda b: int.from_bytes(b, "big"); B_ = lambda n, l=None: n.to_bytes(l or (n.bit_length() + 7) // 8, "big")
    a = I(os.urandom(32)); Apub = pow(2, a, N); salt, Bpub = r["salt"].rjust(16, b"\0"), I(r["pk"])   # SRP-6a, SHA-1, 2048 bit
    x_ = I(H(salt, H(DEVID.encode(), b":", pin.encode()))); u = I(H(B_(Apub, 256), B_(Bpub, 256))); kk = I(H(B_(N), B_(2, 256)))
    S = B_(pow(Bpub - kk * pow(2, x_, N), a + u * x_, N)); K = H(S, b"\0\0\0\0") + H(S, b"\0\0\0\1")
    M = H(bytes(p ^ q for p, q in zip(H(B_(N)), H(B_(2)))), H(DEVID.encode()), salt, B_(Apub), B_(Bpub), K)
    r = plistlib.loads(req("POST", "/pair-setup-pin", plist({"pk": B_(Apub), "proof": M}), BP))
    assert r["proof"] == H(B_(Apub), M, K)
    k = h512(b"Pair-Setup-AES-Key", K)[:16]; iv = bytearray(h512(b"Pair-Setup-AES-IV", K)[:16]); iv[-1] = (iv[-1] + 1) & 255
    e = Cipher(algorithms.AES(k), modes.GCM(bytes(iv))).encryptor(); epk = e.update(edpub) + e.finalize()
    req("POST", "/pair-setup-pin", plist({"epk": epk, "authTag": e.tag}), BP)
    print("PIN-Kopplung ok")
else:
    assert len(req("POST", "/pair-setup", edpub, "application/octet-stream")) == 32

x = X25519PrivateKey.generate(); xpub = x.public_key().public_bytes_raw()
r = req("POST", "/pair-verify", b"\1\0\0\0" + xpub + edpub, "application/octet-stream")
if len(r) != 96: raise SystemExit("pair-verify abgelehnt (Code noetig)")
sec = x.exchange(X25519PublicKey.from_public_bytes(r[:32]))
c = ctr(h512(b"Pair-Verify-AES-Key", sec)[:16], h512(b"Pair-Verify-AES-IV", sec)[:16])
Ed25519PublicKey.from_public_bytes(info["pk"]).verify(c.update(r[32:]), r[:32] + xpub)
req("POST", "/pair-verify", b"\0\0\0\0" + c.update(ed.sign(xpub + r[:32])), "application/octet-stream")
print("Pairing ok")

assert len(req("POST", "/fp-setup", b"FPLY\3\1\1\0\0\0\0\4\2\0\1\xbb", "application/octet-stream")) == 142
msg = bytearray(b"FPLY\3\1\3\0\0\0\0\x98" + b"\1" + os.urandom(151)); msg[12] = 1
assert len(req("POST", "/fp-setup", bytes(msg), "application/octet-stream")) == 32
ekey = b"FPLY\1\2\1\0\0\0\0\x3c\0\0\0\0" + os.urandom(56)
out = ctypes.create_string_buffer(16)
ctypes.CDLL(A.playfair).playfair_decrypt(ctypes.create_string_buffer(bytes(msg), 164), ctypes.create_string_buffer(ekey, 72), out)
aes = h512(out.raw, sec)[:16]; eiv = os.urandom(16)

tim = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); tim.bind(("", 0))
def timing():
    while True:
        try: p, a = tim.recvfrom(128)
        except OSError: return
        n = ntp() + (E1900 << 32)
        tim.sendto(b"\x80\xd3\0\7\0\0\0\0" + p[24:32] + struct.pack(">QQ", n, n), a)
threading.Thread(target=timing, daemon=True).start()
req("SETUP", "/1", plist({"ekey": ekey, "eiv": eiv, "et": 32, "deviceID": DEVID, "macAddress": DEVID, "model": "iPhone17,1", "name": A.name,
    "osName": "iPhone OS", "timingProtocol": "NTP", "timingPort": tim.getsockname()[1], "isScreenMirroringSession": True}), BP)
req("RECORD", "/1")
req("SET_PARAMETER", "/1", b"volume: -6.000000\r\n", "text/parameters")
stop = threading.Event()
def feedback():
    while not stop.wait(2):
        try: req("POST", "/feedback")
        except Exception: return
threading.Thread(target=feedback, daemon=True).start()

def audio():
    con = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); con.bind(("", 0))
    r = plistlib.loads(req("SETUP", "/1", plist({"streams": [{"type": 96, "ct": 8, "spf": 480, "sr": 44100, "audioFormat": 0x1000000, "usingScreen": bool(A.video),
        "controlPort": con.getsockname()[1], "latencyMin": 3750, "latencyMax": 3750}]}), BP))["streams"][0]
    raw = open(A.audio, "rb").read(); i = 0; fr = []
    while i < len(raw): n = raw[i] << 8 | raw[i+1]; fr.append(raw[i+2:i+2+n]); i += 2 + n
    d = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); t = time.monotonic(); pk = []
    for q, x in enumerate(fr):
        if stop.is_set(): return
        n = len(x) // 16 * 16
        e = Cipher(algorithms.AES(aes), modes.CBC(eiv)).encryptor()
        pk.append(struct.pack(">BBHII", 0x80, 0x60, q & 65535, q * 480, 0) + e.update(x[:n]) + x[n:])
        if q % 90 == 0:
            now = ntp() + (E1900 << 32) * 0
            con.sendto(struct.pack(">BBHIQI", 0x90 if not q else 0x80, 0xd4, 4, q * 480, now, q * 480 + 7497), (A.host, r["controlPort"]))
        for back in (2, 1, 0):                    # wie das iPhone: jedes Paket dreifach
            if q - back >= 0: d.sendto(pk[q - back], (A.host, r["dataPort"]))
        w = t + (q + 1) * 480 / 44100 - time.monotonic()
        if w > 0: time.sleep(w)

def nals(b):
    p = [i for i in range(len(b) - 3) if b[i:i+3] == b"\0\0\1"] if len(b) < 1 else []
    i = b.find(b"\0\0\1"); res = []
    while i >= 0:
        j = b.find(b"\0\0\1", i + 3); e = len(b) if j < 0 else j
        res.append(b[i+3:e].rstrip(b"\0") if j >= 0 else b[i+3:]); i = j
    return res
def video():
    sid = 1234567890123456789
    r = plistlib.loads(req("SETUP", "/1", plist({"streams": [{"type": 110, "streamConnectionID": sid, "timestampInfo": []}]}), BP))["streams"][0]
    v = socket.create_connection((A.host, r["dataPort"])); v.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
    enc = ctr(h512(b"AirPlayStreamKey%d" % sid, aes)[:16], h512(b"AirPlayStreamIV%d" % sid, aes)[:16])
    def frame(units, typ):
        nonlocal carry
        b = b"".join(struct.pack(">I", len(u)) + u for u in units)
        v.sendall(struct.pack("<IBBBBQ", len(b), 0, typ, 0, 0, ts) + bytes(112) + enc.update(b))
        # Der Empfaenger beginnt pro Paket mit neuem AES-Block, wenn der alte angebrochen war: CTR laeuft durch
    carry = 0; t = time.monotonic(); k = 0
    for path in A.video.split(","):
        hevc = path.endswith("265"); size = None; ps = {}; au = []
        import subprocess
        w, h = map(int, subprocess.check_output(["ffprobe", "-v", "error", "-show_entries", "stream=width,height", "-of", "csv=p=0", path]).decode().strip().strip(",").split(","))
        for u in nals(open(path, "rb").read()):
            typ = (u[0] >> 1) & 63 if hevc else u[0] & 31
            if typ in ((32, 33, 34) if hevc else (7, 8)): ps[typ] = u; continue
            if typ in ((35, 39, 40) if hevc else (6, 9)): continue
            ts = ntp(); idr = typ in ((19, 20, 21) if hevc else (5,))
            if idr:
                if hevc:
                    b = bytearray(0x75); b[4:8] = b"hvc1"; b = bytes(b)
                    for c0, n in ((0xa0, 32), (0xa1, 33), (0xa2, 34)): b += bytes([c0, 0, 1]) + struct.pack(">H", len(ps[n])) + ps[n]
                    b = b if False else b"".join([b[:0x75]] + [bytes([c0, 0, 1]) + struct.pack(">H", len(ps[n])) + ps[n] for c0, n in ((0xa0, 32), (0xa1, 33), (0xa2, 34))])
                else:
                    sp, pp = ps[7], ps[8]; b = b"\1" + sp[1:4] + b"\xff\xe1" + struct.pack(">H", len(sp)) + sp + b"\1" + struct.pack(">H", len(pp)) + pp
                hd = struct.pack("<IBBBBQ", len(b), 1, 0, 0x1e if hevc else 0x16, 1, ts) + struct.pack("<ff", w, h) + bytes(16) + struct.pack("<ffffff", w, h, 0, 0, w, h)
                v.sendall(hd.ljust(128, b"\0") + b)
            frame([u], 0x10 if idr else 0); k += 1
            z = t + k / A.fps - time.monotonic()
            if z > 0: time.sleep(z)
            else: t -= z
        print(path, "gesendet,", k, "Bilder")
    if A.hold: time.sleep(A.hold)
    return v
if A.audio:
    ta = threading.Thread(target=audio, daemon=True); ta.start()
    if not A.video: ta.join(6)
if A.video: v = video()
if A.abort: print("Abbruch ohne Abmeldung"); os._exit(0)
stop.set(); time.sleep(.3)
if A.video: req("TEARDOWN", "/1", plist({"streams": [{"type": 110}]}), BP)
try: req("TEARDOWN", "/1", plist({}), BP)
except Exception as e: print("Teardown 2:", type(e).__name__)
s.close(); print("fertig")
