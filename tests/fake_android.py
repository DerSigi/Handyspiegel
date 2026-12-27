#!/usr/bin/env python3
"""Simulierter adb-Dienst samt Android-Handy (scrcpy-Server 5.2) und mDNS-Kopplung.
fake_android.py video.h264[,zweites.h264] ton.pcm [--ip 192.0.2.2] [--seconds 12] [--usb]"""
import argparse, socket, struct, threading, time, re, subprocess, math
ap = argparse.ArgumentParser(); ap.add_argument("video"); ap.add_argument("audio"); ap.add_argument("--ip", default="192.0.2.2")
ap.add_argument("--seconds", type=float, default=0); ap.add_argument("--usb", action="store_true"); ap.add_argument("--fail", default="")
ap.add_argument("--qr", help="Datei mit dem gescannten QR-Text"); A = ap.parse_args()
GUID = "adb-R5CT1234567-AbCdEf"; paired = threading.Event(); connected = threading.Event(); pushed = {}; sess = {}; gone = threading.Event()
WIFI = f"{A.ip}:41234"
def log(*a): print(*a, flush=True)
def rd(c, n):
    b = b""
    while len(b) < n:
        x = c.recv(n - len(b))
        if not x: raise EOFError
        b += x
    return b
def ok(c, t=None): c.sendall(b"OKAY" + (b"" if t is None else b"%04x" % len(t.encode()) + t.encode()))
def fail(c, t): c.sendall(b"FAIL%04x" % len(t) + t.encode())
def nals(b):
    i = b.find(b"\0\0\1"); res = []
    while i >= 0:
        j = b.find(b"\0\0\1", i + 3); u = b[i+3:] if j < 0 else b[i+3:j].rstrip(b"\0"); res.append(u); i = j
    return res
def video(c, scid):
    c.sendall(b"\0" + b"Pixel von Kai".ljust(64, b"\0") + b"h264"); t0 = time.monotonic(); k = 0
    try:
        for path in A.video.split(","):
            w, h = map(int, subprocess.check_output(["ffprobe", "-v", "error", "-show_entries", "stream=width,height", "-of", "csv=p=0", path]).decode().strip().strip(",").split(","))
            c.sendall(struct.pack(">III", 1 << 31, w, h)); cfg = []
            for u in nals(open(path, "rb").read()):
                t = u[0] & 31; sc = b"\0\0\0\1" + u
                if t in (7, 8): cfg.append(sc); continue
                if t in (6, 9): continue
                if cfg: b = b"".join(cfg); c.sendall(struct.pack(">QI", 1 << 62, len(b)) + b); cfg = []
                c.sendall(struct.pack(">QI", (int(k * 16667)) | ((1 << 61) if t == 5 else 0), len(sc)) + sc); k += 1
                d = t0 + k / 60 - time.monotonic()
                if d > 0: time.sleep(d)
        log("Video fertig", k); end = time.monotonic() + A.seconds
        while time.monotonic() < end:
            c.settimeout(.2)
            try:
                if not c.recv(1): raise EOFError
            except socket.timeout: pass
    except (OSError, EOFError) as e: log("Video beendet:", type(e).__name__, k)
    for x in sess.values():
        try: x.shutdown(2)
        except OSError: pass
def audio(c):
    if A.fail == "ton": c.sendall(b"\0\0\0\0"); time.sleep(99)
    c.sendall(b"\0raw"); pcm = open(A.audio, "rb").read(); t0 = time.monotonic(); n = 0
    try:
        for i in range(0, len(pcm), 3840):
            p = pcm[i:i+3840]; c.sendall(struct.pack(">QI", n * 20000, len(p)) + p); n += 1
            d = t0 + n * .02 - time.monotonic()
            if d > 0: time.sleep(d)
        time.sleep(60)
    except OSError: pass
def devs():
    o = ""
    if gone.is_set(): return o
    if A.usb: o += "R5CT0000001            device product:beyond1 model:SM_G973F device:beyond1 transport_id:1\nXYZ                    unauthorized transport_id:9\n"
    if connected.is_set(): o += f"{WIFI}      device product:shiba model:Pixel_8 device:shiba transport_id:2\n"
    return o
def client(c):
    try:
        while True:
            q = rd(c, int(rd(c, 4), 16)).decode()
            if not q.startswith("host:devices"): log("->", q[:230])
            if q == "host:devices-l": ok(c, devs()); return
            if q == "host:kill": ok(c); return
            if q.startswith("host:pair:"):
                _, _, pw, to = q.split(":", 3); good = pw == creds.get("P") and to == f"{A.ip}:37777"; paired.set() if good else None
                ok(c, f"Successfully paired to {to} [guid={GUID}]" if good else "Failed: Wrong password"); return
            if q.startswith("host:connect:"): good = paired.is_set() and q[13:] == WIFI; connected.set() if good else None; ok(c, ("connected to " if good else "failed to connect to ") + q[13:]); return
            if q.startswith("host:transport:"): ok(c); continue
            if q == "sync:":
                ok(c); name = data = None
                while True:
                    i, n = struct.unpack("<4sI", rd(c, 8))
                    if i == b"SEND": name = rd(c, n).decode(); data = b""
                    elif i == b"DATA": data += rd(c, n)
                    elif i == b"DONE": pushed[name.rsplit(",", 1)[0]] = data; log("push", name, len(data)); c.sendall(b"OKAY\0\0\0\0")
                    else: return
            if q.startswith("shell:"):
                ok(c); m = re.search(r"CLASSPATH=(\S+) app_process / com.genymobile.scrcpy.Server 5\.2 scid=([0-9a-f]{8})", q); assert m and m[1] in pushed
                if A.fail == "start": c.sendall(b"[server] ERROR: Kaputt\n"); return
                sess.clear(); sess["sh"] = c; time.sleep(.6); sess["scid"] = c; sess["ready"] = c; globals()["SCID"] = m[2]
                c.sendall("[server] INFO: Device: [Google] Pixel 8 (Android 16)\n".encode()); c.recv(1); return
            if q.startswith("localabstract:"):
                if "ready" not in sess or q != "localabstract:scrcpy_" + SCID: fail(c, "closed"); return
                ok(c)
                if "v" not in sess: sess["v"] = c; video(c, SCID)
                else: sess["a"] = c; audio(c)
                return
            fail(c, "unknown"); return
    except (EOFError, OSError, ValueError): pass
    finally: c.close()
creds = {}
if not A.qr: paired.set()                      # ohne --qr gilt das Handy als schon gekoppelt
def dn(n): return b"".join(bytes([len(x)]) + x.encode() for x in n.split(".")) + b"\0"
def rr(n, t, d, ttl=120): return dn(n) + struct.pack(">HHIH", t, 1, ttl, len(d)) + d
def mdns():
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1); s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEPORT, 1)
    s.setsockopt(socket.IPPROTO_IP, socket.IP_MULTICAST_IF, socket.inet_aton(A.ip)); s.setsockopt(socket.IPPROTO_IP, socket.IP_MULTICAST_LOOP, 1)
    s.bind(("", 5353)); s.setsockopt(socket.IPPROTO_IP, socket.IP_ADD_MEMBERSHIP, socket.inet_aton("224.0.0.251") + socket.inet_aton(A.ip))
    while True:
        d, a = s.recvfrom(9000)
        if d[2] & 0x80 or b"_adb-tls" not in d: continue
        an = []
        if A.qr and not creds:
            try: t = open(A.qr).read()
            except OSError: t = ""
            m = re.search(r"WIFI:T:ADB;S:([^;]+);P:([^;]+);;", t)
            if m: creds.update(S=m[1], P=m[2]); log("QR gescannt", m[1])
        def svc(inst, typ, port): n = f"{inst}.{typ}.local"; an.extend([rr(f"{typ}.local", 12, dn(n)), rr(n, 33, struct.pack(">HHH", 0, 0, port) + dn("Android-1.local")), rr("Android-1.local", 1, socket.inet_aton(A.ip))])
        svc("adb-FREMDESHANDY-zzzzzz", "_adb-tls-connect._tcp", 40000)
        if creds and not paired.is_set(): svc(creds["S"], "_adb-tls-pairing._tcp", 37777)
        if creds or A.qr is None: svc(GUID, "_adb-tls-connect._tcp", 41234)
        s.sendto(struct.pack(">HHHHHH", 0, 0x8400, 0, len(an), 0, 0) + b"".join(an), ("224.0.0.251", 5353))
threading.Thread(target=mdns, daemon=True).start()
l = socket.socket(); l.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1); l.bind(("127.0.0.1", 5037)); l.listen(20)
while True: threading.Thread(target=client, args=(l.accept()[0],), daemon=True).start()
