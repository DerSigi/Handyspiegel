// Android-Geraete spiegeln: spricht mit dem adb-Dienst und dem scrcpy-Server (Genymobile, Apache-2.0)
// auf dem Handy. Kopplung im WLAN per QR-Code (Android 11+), sonst per USB-Kabel.
#include "app.h"
#include "resource.h"
#include <bcrypt.h>
#include <ws2tcpip.h>
#include <algorithm>
#include <cstdio>
#include <cstring>
#include <map>
#include <memory>
#include <thread>
extern "C" {
#include "mdnsd/mdnsd.h"
}

namespace {
const char *VERSION = "5.2";                  // muss zur eingebetteten Server-Datei passen
const char *REMOTE = "/data/local/tmp/handyspiegel-server.jar";
std::atomic<int> g_gen{0};                    // jede geoeffnete Android-Seite hat ihre eigene Suche
std::atomic<bool> g_quit{false}, g_panel{false}, g_active{false}, g_cancel{false};
std::atomic<bool> g_ownAdb{false};
std::thread g_scan, g_session;
std::mutex g_m, g_startMutex;
std::vector<SOCKET> g_socks;                  // offene Verbindungen der Sitzung, zum Abbrechen
std::string g_svc, g_pass;                    // Inhalt des QR-Codes
std::string g_autoStart;                      // nach dem Koppeln sofort spiegeln

std::string randomText(int n) {
    static const char A[] = "abcdefghijkmnpqrstuvwxyz23456789";
    std::vector<unsigned char> r(n);
    BCryptGenRandom(nullptr, r.data(), n, BCRYPT_USE_SYSTEM_PREFERRED_RNG);
    std::string s;
    for (unsigned char c : r) s += A[c & 31];
    return s;
}
void status(const std::string &t) { uiChange([&](UiState &u) { u.androidStatus = t; }); }

// ---------- adb-Dienst (Protokoll auf 127.0.0.1:5037) ----------
bool readN(SOCKET s, void *d, size_t n) {
    char *p = (char *)d;
    while (n) { int k = recv(s, p, (int)std::min<size_t>(n, 1 << 20), 0); if (k <= 0) return false; p += k; n -= k; }
    return true;
}
bool writeN(SOCKET s, const void *d, size_t n) {
    const char *p = (const char *)d;
    while (n) { int k = send(s, p, (int)std::min<size_t>(n, 1 << 20), 0); if (k <= 0) return false; p += k; n -= k; }
    return true;
}
void timeout(SOCKET s, DWORD ms) { setsockopt(s, SOL_SOCKET, SO_RCVTIMEO, (char *)&ms, sizeof ms); setsockopt(s, SOL_SOCKET, SO_SNDTIMEO, (char *)&ms, sizeof ms); }
SOCKET dial() {
    SOCKET s = socket(AF_INET, SOCK_STREAM, 0);
    sockaddr_in a = {};
    a.sin_family = AF_INET;
    a.sin_port = htons(5037);
    a.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    if (connect(s, (sockaddr *)&a, sizeof a)) { closesocket(s); return INVALID_SOCKET; }
    BOOL on = TRUE;
    setsockopt(s, IPPROTO_TCP, TCP_NODELAY, (char *)&on, sizeof on);
    timeout(s, 15000);
    return s;
}
bool lenText(SOCKET s, std::string &o) {
    char h[5] = {0};
    if (!readN(s, h, 4)) return false;
    o.resize(strtoul(h, nullptr, 16));
    return o.empty() || readN(s, &o[0], o.size());
}
bool request(SOCKET s, const std::string &q, std::string *err = nullptr) {
    char h[8];
    snprintf(h, sizeof h, "%04x", (unsigned)q.size());
    std::string m = h + q;
    if (!writeN(s, m.data(), m.size()) || !readN(s, h, 4)) return false;
    if (!memcmp(h, "OKAY", 4)) return true;
    std::string e;
    lenText(s, e);
    if (err) *err = e;
    return false;
}
bool query(const std::string &q, std::string &o) {
    SOCKET s = dial();
    if (s == INVALID_SOCKET) return false;
    bool ok = request(s, q, &o) && lenText(s, o);
    closesocket(s);
    return ok;
}
SOCKET open(const std::string &serial, const std::string &service) {
    SOCKET s = dial();
    if (s == INVALID_SOCKET) return s;
    if (request(s, "host:transport:" + serial) && request(s, service)) return s;
    closesocket(s);
    return INVALID_SOCKET;
}
bool pushFile(const std::string &serial, const std::string &data, const std::string &path) {
    SOCKET s = open(serial, "sync:");
    if (s == INVALID_SOCKET) return false;
    auto cmd = [&](const char *id, uint32_t v) { char b[8]; memcpy(b, id, 4); memcpy(b + 4, &v, 4); return writeN(s, b, 8); };
    std::string p = path + ",33188";          // 0100644
    bool ok = cmd("SEND", (uint32_t)p.size()) && writeN(s, p.data(), p.size());
    for (size_t i = 0; ok && i < data.size(); i += 65536) {
        size_t n = std::min<size_t>(65536, data.size() - i);
        ok = cmd("DATA", (uint32_t)n) && writeN(s, data.data() + i, n);
    }
    char r[8];
    ok = ok && cmd("DONE", (uint32_t)time(nullptr)) && readN(s, r, 8) && !memcmp(r, "OKAY", 4);
    if (ok) cmd("QUIT", 0);
    closesocket(s);
    return ok;
}

std::string resource(int id) {
    HRSRC r = FindResourceW(nullptr, MAKEINTRESOURCEW(id), RT_RCDATA);
    HGLOBAL g = r ? LoadResource(nullptr, r) : nullptr;
    return g ? std::string((const char *)LockResource(g), SizeofResource(nullptr, r)) : "";
}
bool unpack(int id, const std::wstring &path) {
    std::string d = resource(id), have;
    if (FILE *f = _wfopen(path.c_str(), L"rb")) {
        have.resize(d.size() + 1);
        have.resize(fread(&have[0], 1, have.size(), f));
        fclose(f);
    }
    if (d.empty()) return false;
    if (have == d) return true;
    FILE *f = _wfopen(path.c_str(), L"wb");
    if (!f) return false;
    bool ok = fwrite(d.data(), 1, d.size(), f) == d.size();
    return !fclose(f) && ok;
}
bool ensureAdb() {
    SOCKET s = dial();
    if (s != INVALID_SOCKET) { closesocket(s); return true; }      // z. B. von Android Studio gestartet
    wchar_t base[MAX_PATH];
    if (!GetEnvironmentVariableW(L"LOCALAPPDATA", base, MAX_PATH)) return false;
    std::wstring dir = std::wstring(base) + L"\\Handyspiegel";
    CreateDirectoryW(dir.c_str(), nullptr);
    dir += L"\\adb-" + widen(VERSION);
    CreateDirectoryW(dir.c_str(), nullptr);
    std::wstring exe = dir + L"\\adb.exe";
    if (!unpack(IDR_ADB, exe) || !unpack(IDR_ADB_API, dir + L"\\AdbWinApi.dll") || !unpack(IDR_ADB_USB, dir + L"\\AdbWinUsbApi.dll")) {
        logf("Android: adb konnte nicht entpackt werden");
        return false;
    }
    SetEnvironmentVariableW(L"ADB_MDNS", L"0");   // die Suche im Netz uebernimmt die App, so bleibt es bei einer Firewall-Freigabe
    std::wstring cmd = L"\"" + exe + L"\" start-server";
    STARTUPINFOW si = {};
    si.cb = sizeof si;
    PROCESS_INFORMATION pi;
    if (!CreateProcessW(exe.c_str(), &cmd[0], nullptr, nullptr, FALSE, CREATE_NO_WINDOW, nullptr, dir.c_str(), &si, &pi)) { logf("Android: adb startet nicht (%lu)", GetLastError()); return false; }
    WaitForSingleObject(pi.hProcess, 20000);
    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);
    for (int i = 0; i < 50; i++) {
        if ((s = dial()) != INVALID_SOCKET) { closesocket(s); g_ownAdb = true; logf("Android: adb gestartet"); return true; }
        Sleep(100);
    }
    logf("Android: adb antwortet nicht");
    return false;
}
void stopAdb() {
    if (!g_ownAdb.exchange(false)) return;
    SOCKET s = dial();
    if (s != INVALID_SOCKET) { request(s, "host:kill"); closesocket(s); }
}

std::vector<AndroidDevice> devices() {
    std::vector<AndroidDevice> v;
    std::string t;
    if (!query("host:devices-l", t)) return v;
    for (size_t p = 0; p < t.size();) {
        size_t e = std::min(t.find('\n', p), t.size());
        std::string l = t.substr(p, e - p);
        p = e + 1;
        size_t a = l.find_first_of(" \t");
        if (a == std::string::npos) continue;
        AndroidDevice d;
        d.serial = l.substr(0, a);
        size_t b = l.find_first_not_of(" \t", a);
        if (b == std::string::npos) continue;
        d.state = l.substr(b, l.find(' ', b) - b);
        size_t m = l.find(" model:");
        d.name = m == std::string::npos ? "Android-Gerät" : l.substr(m + 7, l.find(' ', m + 7) - m - 7);
        std::replace(d.name.begin(), d.name.end(), '_', ' ');
        d.wifi = d.serial.find(':') != std::string::npos || d.serial.find("._adb-tls") != std::string::npos;
        v.push_back(d);
    }
    return v;
}

// ---------- mDNS: gekoppelte und koppelbereite Geraete finden ----------
struct Mdns {
    SOCKET s = INVALID_SOCKET;
    uint32_t ip = 0;
    struct Svc { std::string host; int port = 0; uint32_t from = 0; uint64_t seen = 0; };
    std::map<std::string, Svc> svc;           // voller Name -> Ziel
    std::map<std::string, uint32_t> hosts;
    ~Mdns() { if (s != INVALID_SOCKET) closesocket(s); }

    bool begin() {
        uint32_t now = mdnsd_get_default_ipv4();
        if (s != INVALID_SOCKET && now == ip) return true;
        if (s != INVALID_SOCKET) closesocket(s);
        ip = now;
        s = socket(AF_INET, SOCK_DGRAM, 0);
        BOOL on = TRUE;
        setsockopt(s, SOL_SOCKET, SO_REUSEADDR, (char *)&on, sizeof on);
        sockaddr_in a = {};
        a.sin_family = AF_INET;
        a.sin_port = htons(5353);
        ip_mreq m = {};
        inet_pton(AF_INET, "224.0.0.251", &m.imr_multiaddr);
        m.imr_interface.s_addr = ip;
        DWORD ttl = 255;
        if (bind(s, (sockaddr *)&a, sizeof a) || setsockopt(s, IPPROTO_IP, IP_ADD_MEMBERSHIP, (char *)&m, sizeof m)) {
            logf("Android: Suche im Netz nicht möglich (%d)", WSAGetLastError());
            closesocket(s);
            s = INVALID_SOCKET;
            return false;
        }
        setsockopt(s, IPPROTO_IP, IP_MULTICAST_IF, (char *)&ip, sizeof ip);
        setsockopt(s, IPPROTO_IP, IP_MULTICAST_TTL, (char *)&ttl, sizeof ttl);
        return true;
    }
    static void name(std::string &q, const std::string &n) {
        for (size_t p = 0; p < n.size();) {
            size_t e = std::min(n.find('.', p), n.size());
            q += (char)std::min<size_t>(63, e - p);
            q += n.substr(p, std::min<size_t>(63, e - p));
            p = e + 1;
        }
        q += '\0';
    }
    void ask() {
        std::vector<std::pair<std::string, int>> qs = {{"_adb-tls-pairing._tcp.local", 12}, {"_adb-tls-connect._tcp.local", 12}};
        for (auto &x : svc) {
            if (!x.second.port) qs.push_back({x.first, 33});
            else if (!hosts.count(x.second.host)) qs.push_back({x.second.host, 1});
            if (qs.size() > 12) break;
        }
        std::string q(12, 0);
        q[5] = (char)qs.size();
        for (auto &x : qs) { name(q, x.first); q += '\0'; q += (char)x.second; q += '\0'; q += '\1'; }
        sockaddr_in a = {};
        a.sin_family = AF_INET;
        a.sin_port = htons(5353);
        inet_pton(AF_INET, "224.0.0.251", &a.sin_addr);
        sendto(s, q.data(), (int)q.size(), 0, (sockaddr *)&a, sizeof a);
    }
    static bool readName(const unsigned char *b, int n, int &p, std::string &o) {
        int q = p, jumps = 0;
        bool jumped = false;
        o.clear();
        for (;;) {
            if (q >= n) return false;
            int l = b[q];
            if (!l) { if (!jumped) p = q + 1; if (!o.empty()) o.pop_back(); return true; }
            if ((l & 0xC0) == 0xC0) {
                if (q + 1 >= n || ++jumps > 20) return false;
                if (!jumped) p = q + 2;
                jumped = true;
                q = (l & 63) << 8 | b[q + 1];
                continue;
            }
            if (l > 63 || q + 1 + l > n || o.size() > 400) return false;
            o.append((const char *)b + q + 1, l);
            o += '.';
            q += l + 1;
        }
    }
    void packet(const unsigned char *b, int n, uint32_t from) {
        if (n < 12 || !(b[2] & 0x80)) return;
        auto u16 = [&](int p) { return b[p] << 8 | b[p + 1]; };
        int p = 12, rr = u16(6) + u16(8) + u16(10);
        std::string nm, t;
        for (int i = 0; i < u16(4); i++) { if (!readName(b, n, p, nm) || (p += 4) > n) return; }
        for (int i = 0; i < rr; i++) {
            if (!readName(b, n, p, nm) || p + 10 > n) return;
            int type = u16(p), len = u16(p + 8);
            bool bye = !(b[p + 4] | b[p + 5] | b[p + 6] | b[p + 7]);
            p += 10;
            if (p + len > n) return;
            int q = p;
            auto adb = [](const std::string &x) { return x.find("._adb-tls-") != std::string::npos; };
            if (type == 12 && nm.compare(0, 9, "_adb-tls-") == 0 && readName(b, n, q, t) && adb(t)) {
                if (bye) svc.erase(t);
                else if (svc.size() < 64) { svc[t].seen = nowMs(); if (!svc[t].from) svc[t].from = from; }
            } else if (type == 33 && len > 6 && adb(nm) && svc.size() < 64) {
                q = p + 6;
                if (readName(b, n, q, t)) { Svc &v = svc[nm]; v.port = u16(p + 4); v.host = t; v.from = from; v.seen = nowMs(); if (bye) svc.erase(nm); }
            } else if (type == 1 && len == 4 && hosts.size() < 256) memcpy(&hosts[nm], b + p, 4);
            p += len;
        }
    }
    void collect(int ms) {
        unsigned char b[9000];
        for (uint64_t end = nowMs() + ms; nowMs() < end && !g_quit;) {
            fd_set f;
            FD_ZERO(&f);
            FD_SET(s, &f);
            timeval tv = {0, 100000};
            if (select(0, &f, nullptr, nullptr, &tv) <= 0) continue;
            sockaddr_in a;
            int al = sizeof a, n = recvfrom(s, (char *)b, sizeof b, 0, (sockaddr *)&a, &al);
            if (n > 0) packet(b, n, a.sin_addr.s_addr);
        }
        for (auto i = svc.begin(); i != svc.end();) if (nowMs() - i->second.seen > 15000) i = svc.erase(i); else ++i;
    }
    std::string target(const Svc &v) {
        if (!v.port) return "";
        auto h = hosts.find(v.host);
        uint32_t a = h != hosts.end() ? h->second : v.from;
        char o[40];
        snprintf(o, sizeof o, "%u.%u.%u.%u:%d", a & 255, (a >> 8) & 255, (a >> 16) & 255, a >> 24, v.port);
        return o;
    }
};

bool known(const std::string &guid) { return !guid.empty() && (";" + g_set.androidKnown + ";").find(";" + guid + ";") != std::string::npos; }

void scanLoop(int gen) {
    Mdns net;
    std::map<std::string, uint64_t> tried;
    status("Suche läuft …");
    if (!ensureAdb()) { status("Die Android-Verbindung konnte nicht starten. Details stehen im Protokoll."); while (!g_quit && g_gen == gen) Sleep(200); return; }
    while (!g_quit && g_gen == gen) {
        std::string svcName, pass, o;
        { std::lock_guard<std::mutex> l(g_m); svcName = g_svc; pass = g_pass; }
        if (net.begin()) { net.ask(); net.collect(900); } else Sleep(900);
        if (g_quit || g_gen != gen) break;
        for (auto &x : std::map<std::string, Mdns::Svc>(net.svc)) {
            std::string inst = x.first.substr(0, x.first.find("._adb-tls-")), to = net.target(x.second);
            if (to.empty()) continue;
            if (x.first.find("._adb-tls-pairing") != std::string::npos) {
                if (inst != svcName) continue;
                status("Handy wird gekoppelt …");
                bool ok = query("host:pair:" + pass + ":" + to, o) && o.find("Successfully paired") != std::string::npos;
                size_t g = o.find("guid=");
                std::string guid = g == std::string::npos ? "" : o.substr(g + 5, o.find(']', g) - g - 5);
                logf("Android: Kopplung %s", ok ? "erfolgreich" : ("fehlgeschlagen: " + o).c_str());
                if (ok) {
                    if (guid.find_first_of("\r\n=;") == std::string::npos && !guid.empty() && !known(guid)) {
                        g_set.androidKnown += (g_set.androidKnown.empty() ? "" : ";") + guid;
                        g_set.save();
                    }
                    std::lock_guard<std::mutex> l(g_m);
                    g_autoStart = guid;
                    status("Gekoppelt. Verbindung wird aufgebaut …");
                } else status("Koppeln hat nicht geklappt. Scanne den neuen Code.");
                net.svc.erase(x.first);
                android::newCode();            // jeder Code gilt nur einmal
            } else if (known(inst) && nowMs() - tried[to] > 5000) {
                bool have = false;
                for (auto &d : devices()) have |= d.serial == to && d.state == "device";
                if (!have) { tried[to] = nowMs(); query("host:connect:" + to, o); logf("Android: %s", o.c_str()); }
                std::string start;
                { std::lock_guard<std::mutex> l(g_m); if (g_autoStart == inst) { start = to; } }
                if (!start.empty()) for (auto &d : devices()) if (d.serial == start && d.state == "device") {
                    { std::lock_guard<std::mutex> l(g_m); g_autoStart.clear(); }
                    android::mirror(d);
                }
            }
        }
        std::vector<AndroidDevice> v = devices();
        // Dasselbe Handy per Kabel und WLAN nur einmal zeigen ist nicht noetig: der Nutzer waehlt den Weg.
        uiChange([&](UiState &u) { u.android = v; if (!v.empty() && u.androidStatus == "Suche läuft …") u.androidStatus.clear(); });
    }
}

// ---------- Spiegelung ----------
uint32_t be32(const unsigned char *b) { return (uint32_t)b[0] << 24 | b[1] << 16 | b[2] << 8 | b[3]; }

SOCKET track(SOCKET s) {
    if (s == INVALID_SOCKET) return s;
    std::lock_guard<std::mutex> l(g_m);
    if (g_cancel) { closesocket(s); return INVALID_SOCKET; }
    g_socks.push_back(s);
    return s;
}
void audioLoop(SOCKET s) {
    unsigned char h[12];
    if (!readN(s, h, 4)) return;
    uint32_t id = be32(h);
    if (id != 0x00726177) { logf("Android: kein Ton (%u), erst ab Android 11 möglich", id); return; }
    audio::openPcm(48000);
    std::vector<unsigned char> b;
    while (readN(s, h, 12)) {
        uint32_t n = be32(h + 8);
        if (n > 1 << 20) break;
        b.resize(n);
        if (!readN(s, b.data(), n)) break;
        if (!(h[0] & 0x40)) audio::pushPcm((const int16_t *)b.data(), (int)n / 4);
    }
}
// Liefert eine Fehlermeldung oder "" bei normalem Ende
std::string run(const AndroidDevice &dev) {
    std::string jar = resource(IDR_ANDROID);
    if (jar.empty() || !pushFile(dev.serial, jar, REMOTE)) return "Auf dem Handy ließ sich nichts starten. Ist es entsperrt?";
    unsigned id = 0;
    BCryptGenRandom(nullptr, (PUCHAR)&id, 4, BCRYPT_USE_SYSTEM_PREFERRED_RNG);
    char scid[9];
    snprintf(scid, sizeof scid, "%08x", id & 0x7fffffff);
    static const char *Q[3] = {"max_size=1920 video_bit_rate=12000000", "max_size=2560 video_bit_rate=20000000", "video_bit_rate=32000000"};
    bool hevc = false;
    std::string cmd = std::string("shell:CLASSPATH=") + REMOTE + " app_process / com.genymobile.scrcpy.Server " + VERSION + " scid=" + scid +
        " log_level=info tunnel_forward=true control=false max_fps=60 audio_codec=raw " + Q[g_set.quality];
    SOCKET sh = track(open(dev.serial, cmd));
    if (sh == INVALID_SOCKET) return "Das Handy antwortet nicht.";
    timeout(sh, 0);
    std::string lastError;
    std::mutex em;
    std::atomic<bool> ended{false};
    std::thread log([&] {                     // Meldungen des Servers ins Protokoll
        std::string l;
        char b[1024];
        for (int n; (n = recv(sh, b, sizeof b, 0)) > 0;)
            for (int i = 0; i < n; i++) {
                if (b[i] != '\n') { if (b[i] != '\r' && l.size() < 400) l += b[i]; continue; }
                if (!l.empty()) logf("[android] %s", l.c_str());
                if (l.find("ERROR") != std::string::npos) { std::lock_guard<std::mutex> g(em); lastError = l; }
                l.clear();
            }
        ended = true;
    });
    SOCKET v = INVALID_SOCKET, a = INVALID_SOCKET;
    std::string sock = std::string("localabstract:scrcpy_") + scid;
    char dummy;
    for (int i = 0; i < 150 && !g_cancel && !ended; i++) {
        v = open(dev.serial, sock);
        if (v != INVALID_SOCKET && readN(v, &dummy, 1)) break;
        if (v != INVALID_SOCKET) { closesocket(v); v = INVALID_SOCKET; }
        Sleep(100);
    }
    v = track(v);
    std::string err;
    std::thread snd;
    unsigned char h[64];
    bool shown = false;
    if (v == INVALID_SOCKET || (a = track(open(dev.serial, sock))) == INVALID_SOCKET || !readN(v, h, 64)) err = "Die Bildübertragung kam nicht zustande.";
    else {
        h[63] = 0;
        std::string name = (char *)h;
        timeout(v, 0);
        timeout(a, 0);
        snd = std::thread(audioLoop, a);
        uint32_t codec = 0;
        if (readN(v, h, 4)) codec = be32(h);
        hevc = codec == 0x68323635;
        if (codec != 0x68323634 && !hevc) err = "Das Handy liefert kein passendes Videoformat.";
        else if (!video::openDecoder(hevc)) err = "Der Videodecoder startet nicht.";
        else {
            logf("Android: Bild von %s", name.c_str());
            std::vector<unsigned char> cfg, b;
            while (readN(v, h, 12)) {
                if (h[0] & 0x80) { logf("Android: Bildgröße %ux%u", be32(h + 4), be32(h + 8)); continue; }
                uint32_t n = be32(h + 8);
                if (!n || n > 64u << 20) break;
                bool config = h[0] & 0x40;
                size_t off = config ? 0 : cfg.size();
                b.assign(cfg.begin(), cfg.begin() + off);
                b.resize(off + n);
                if (!readN(v, b.data() + off, n)) break;
                if (config) { cfg = b; continue; }        // Parameter gehoeren vor das naechste Bild
                cfg.clear();
                if (!shown) {              // vor dem ersten Bild, sonst verpasst das Fenster dessen Groesse
                    shown = true;
                    uiChange([&](UiState &u) { u.phase = Phase::Mirroring; u.client = name.empty() ? dev.name : name; u.paused = false; u.panel = Panel::None; });
                }
                video::push(b.data(), (int)b.size());
            }
        }
    }
    {
        std::lock_guard<std::mutex> l(g_m);
        for (SOCKET s : g_socks) shutdown(s, SD_BOTH);
    }
    log.join();
    if (snd.joinable()) snd.join();
    {
        std::lock_guard<std::mutex> l(g_m);
        for (SOCKET s : g_socks) closesocket(s);
        g_socks.clear();
    }
    if (!err.empty()) {
        std::lock_guard<std::mutex> g(em);
        logf("Android: %s %s", err.c_str(), lastError.c_str());
    }
    return err;
}
void watch(const std::string &serial, std::atomic<bool> &done) {   // WLAN weg oder Kabel gezogen
    int gone = 0;
    for (int i = 0; !done; i++) {
        Sleep(100);
        if (i % 30 != 29) continue;
        bool ok = false;
        for (auto &d : devices()) ok |= d.serial == serial && d.state == "device";
        gone = ok ? 0 : gone + 1;
        if (gone >= 2) { logf("Android: Gerät nicht mehr erreichbar"); android::disconnect(); return; }
    }
}
}  // namespace

namespace android {
bool active() { return g_active; }

void newCode() {
    std::lock_guard<std::mutex> l(g_m);
    g_svc = "handyspiegel-" + randomText(8);
    g_pass = randomText(12);
}
std::string qr() {
    std::lock_guard<std::mutex> l(g_m);
    return "WIFI:T:ADB;S:" + g_svc + ";P:" + g_pass + ";;";
}
void panel(bool on) {
    std::lock_guard<std::mutex> l(g_startMutex);
    if (on == g_panel) return;
    g_panel = on;
    int gen = ++g_gen;
    if (!on) return;                          // die Suche endet von selbst
    newCode();
    auto old = std::make_shared<std::thread>(std::move(g_scan));
    g_scan = std::thread([gen, old] {
        if (old->joinable()) old->join();
        scanLoop(gen);
        if (g_gen == gen || !g_panel) uiChange([](UiState &u) { u.android.clear(); u.androidStatus.clear(); });
        if (!g_active && !g_panel) stopAdb();
    });
}
void disconnect() {
    g_cancel = true;
    std::lock_guard<std::mutex> l(g_m);
    for (SOCKET s : g_socks) shutdown(s, SD_BOTH);
}
bool waitIdle(int ms) {
    for (; g_active && ms > 0; ms -= 20) Sleep(20);
    return !g_active;
}
void mirror(const AndroidDevice &dev) {
    std::lock_guard<std::mutex> l(g_startMutex);
    if (g_active) return;
    if (g_session.joinable()) g_session.join();
    airplay::disconnect();                    // immer nur ein Geraet
    g_cancel = false;
    g_active = true;
    uiChange([&](UiState &u) { u.phase = Phase::Connecting; u.client = dev.name; u.panel = Panel::None; });
    g_session = std::thread([dev] {
        if (!ensureAdb()) { g_active = false; airplay::showState(); toast("Die Android-Verbindung konnte nicht starten", 5000); return; }
        std::atomic<bool> done{false};
        std::thread w(watch, dev.serial, std::ref(done));
        std::string err = run(dev);
        done = true;
        w.join();
        audio::stop();
        video::closeStream();
        bool canceled = g_cancel;
        g_active = false;
        airplay::showState();
        if (!err.empty() && !canceled) toast(err, 6000);
        else toast("Verbindung zum Android-Handy beendet", 3000);
        if (!g_panel) stopAdb();
    });
}
void mirrorSerial(const std::string &serial) {
    std::thread([serial] {
        if (!ensureAdb()) return;
        for (int i = 0; i < 60; i++) {
            for (auto &d : devices()) if (d.serial == serial && d.state == "device") { mirror(d); return; }
            Sleep(500);
        }
        logf("Android: %s nicht gefunden", serial.c_str());
    }).detach();
}
void stop() {
    g_quit = true;
    g_panel = false;
    ++g_gen;
    disconnect();
    if (g_session.joinable()) g_session.join();
    if (g_scan.joinable()) g_scan.join();
    stopAdb();
}
}
