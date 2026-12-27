// Dateien und Zwischenablage zwischen iPhone und PC: kleiner HTTP-Server im lokalen Netz.
// Jede Adresse enthaelt einen geheimen 128-Bit-Schluessel; ohne ihn antwortet der Server nur mit 404.
#include "app.h"
#include "resource.h"
#include <bcrypt.h>
#include <shlobj.h>
#include <wincodec.h>
#include <ws2tcpip.h>
#include <algorithm>
#include <cstdio>
#include <cstring>
#include <functional>
#include <map>
#include <richedit.h>
#include <plist/plist.h>
#include <thread>
extern "C" void dnssd_host_name(char *dst, size_t len);

namespace {
std::thread g_thread;
SOCKET g_listen = INVALID_SOCKET;
std::atomic<bool> g_quit{false};
std::atomic<int> g_active{0};
std::string g_host;
int g_port;

std::mutex g_m;
std::map<std::string, std::wstring> g_offer;  // zum Abholen freigegebene Dateien (nur aus der Zwischenablage)
std::vector<std::wstring> g_batch;            // zuletzt empfangene Dateien
uint64_t g_batchTime;
int g_batchTexts;

std::string randomHex(int bytes) {
    std::vector<unsigned char> r(bytes);
    BCryptGenRandom(nullptr, r.data(), bytes, BCRYPT_USE_SYSTEM_PREFERRED_RNG);
    std::string s;
    char b[3];
    for (unsigned char c : r) { snprintf(b, 3, "%02x", c); s += b; }
    return s;
}
bool sameSecret(const std::string &a, const std::string &b) {
    if (a.size() != b.size() || a.empty()) return false;
    unsigned char d = 0;
    for (size_t i = 0; i < a.size(); i++) d |= a[i] ^ b[i];
    return !d;
}
std::string lower(std::string s) { for (char &c : s) if (c >= 'A' && c <= 'Z') c += 32; return s; }
std::string urlDecode(const std::string &s) {
    std::string o;
    for (size_t i = 0; i < s.size(); i++) {
        if (s[i] == '%' && i + 2 < s.size() && isxdigit((unsigned char)s[i + 1]) && isxdigit((unsigned char)s[i + 2])) {
            o += (char)strtol(s.substr(i + 1, 2).c_str(), nullptr, 16);
            i += 2;
        } else o += s[i];
    }
    return o;
}
std::string urlEncode(const std::string &s) {
    std::string o;
    char b[4];
    for (unsigned char c : s) {
        if (isalnum(c) || strchr("-_.~", c)) o += (char)c;
        else { snprintf(b, 4, "%%%02X", c); o += b; }
    }
    return o;
}
std::string jsonStr(const std::string &s) {
    std::string o = "\"";
    char b[8];
    for (unsigned char c : s) {
        if (c == '"' || c == '\\') { o += '\\'; o += (char)c; }
        else if (c < 32) { snprintf(b, 8, "\\u%04x", c); o += b; }
        else o += (char)c;
    }
    return o + "\"";
}
// Liest ein Textfeld aus einem flachen JSON-Objekt; Emojis als \\uD83D\\uDE00 inklusive
std::string jsonField(const std::string &j, const char *key) {
    size_t i = 0;
    auto ws = [&] { while (i < j.size() && strchr(" \t\r\n", j[i])) i++; };
    auto str = [&](std::string &o) {
        std::wstring u;
        auto flush = [&] { o += narrow(u); u.clear(); };
        o.clear();
        if (i >= j.size() || j[i] != '"') return false;
        for (i++; i < j.size(); i++) {
            char c = j[i];
            if (c == '"') { flush(); i++; return true; }
            if (c != '\\') { flush(); o += c; continue; }
            if (++i >= j.size()) return false;
            c = j[i];
            if (c == 'u') {
                if (i + 4 >= j.size()) return false;
                u += (wchar_t)strtoul(j.substr(i + 1, 4).c_str(), nullptr, 16);
                i += 4;
                continue;
            }
            flush();
            o += c == 'n' ? '\n' : c == 't' ? '\t' : c == 'r' ? '\r' : c == 'b' ? '\b' : c == 'f' ? '\f' : c;
        }
        return false;
    };
    std::string k, v;
    ws();
    if (i >= j.size() || j[i++] != '{') return "";
    for (;;) {
        ws();
        if (!str(k)) return "";
        ws();
        if (i >= j.size() || j[i++] != ':') return "";
        ws();
        if (!str(v)) return "";
        if (k == key) return v;
        ws();
        if (i >= j.size() || j[i++] != ',') return "";
    }
}
bool validUtf8(const std::string &s) {
    return s.empty() || MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, s.data(), (int)s.size(), nullptr, 0) > 0;
}

// ---------- Windows-Zwischenablage (laeuft im Fenster-Thread) ----------
void onUi(std::function<void()> f) { SendMessageW(g_hwnd, WM_APP_RUN, 0, (LPARAM)&f); }
bool openClip() {
    for (int i = 0; i < 20; i++) { if (OpenClipboard(g_hwnd)) return true; Sleep(15); }
    return false;
}
HGLOBAL mem(const void *d, size_t n) {
    HGLOBAL h = GlobalAlloc(GMEM_MOVEABLE, n);
    if (h) { memcpy(GlobalLock(h), d, n); GlobalUnlock(h); }
    return h;
}
void put(UINT f, HGLOBAL h) { if (h && !SetClipboardData(f, h)) GlobalFree(h); }
void putFiles(const std::vector<std::wstring> &files) {
    std::wstring list;
    for (auto &f : files) { list += f; list += L'\0'; }
    list += L'\0';
    std::string b(sizeof(DROPFILES), 0);
    DROPFILES d = {};
    d.pFiles = sizeof d;
    d.fWide = TRUE;
    memcpy(&b[0], &d, sizeof d);
    b.append((const char *)list.data(), list.size() * 2);
    put(CF_HDROP, mem(b.data(), b.size()));
    DWORD copy = DROPEFFECT_COPY;
    put(RegisterClipboardFormatW(L"Preferred DropEffect"), mem(&copy, 4));
}

template <class T> struct Com { T *p = nullptr; ~Com() { if (p) p->Release(); } T **operator&() { return &p; } T *operator->() { return p; } operator T *() { return p; } };
IWICImagingFactory *wic() {
    IWICImagingFactory *f = nullptr;
    CoCreateInstance(CLSID_WICImagingFactory, nullptr, CLSCTX_INPROC_SERVER, IID_IWICImagingFactory, (void **)&f);
    return f;
}
// Aufnahmerichtung (EXIF-Feld 274) aus einer JPEG-Datei; 1 = normal
int jpegOrientation(const std::wstring &file) {
    std::vector<unsigned char> b(128 << 10);
    FILE *f = _wfopen(file.c_str(), L"rb");
    if (!f) return 1;
    b.resize(fread(b.data(), 1, b.size(), f));
    fclose(f);
    if (b.size() < 4 || b[0] != 0xff || b[1] != 0xd8) return 1;
    for (size_t p = 2; p + 4 <= b.size() && b[p] == 0xff && b[p + 1] != 0xda;) {
        size_t len = b[p + 2] << 8 | b[p + 3], t = p + 10, end = std::min(b.size(), p + 2 + len);
        if (b[p + 1] == 0xe1 && t + 8 <= end && !memcmp(&b[p + 4], "Exif", 4)) {
            bool le = b[t] == 'I';
            auto num = [&](size_t o, int n) { uint32_t v = 0; for (int i = 0; i < n; i++) v |= (uint32_t)b[o + i] << 8 * (le ? i : n - 1 - i); return v; };
            size_t ifd = t + num(t + 4, 4);
            if (ifd + 2 > end) return 1;
            for (uint32_t i = 0, n = num(ifd, 2); i < n && ifd + 2 + i * 12 + 12 <= end; i++)
                if (num(ifd + 2 + i * 12, 2) == 274) return (int)num(ifd + 2 + i * 12 + 8, 2);
            return 1;
        }
        if (len < 2) return 1;
        p += 2 + len;
    }
    return 1;
}
// Bilddatei -> CF_DIB, damit man das Bild auch in Word, Discord usw. einfuegen kann
HGLOBAL imageAsDib(const std::wstring &file) {
    Com<IWICImagingFactory> f;
    f.p = wic();
    Com<IWICBitmapDecoder> d;
    Com<IWICBitmapFrameDecode> fr;
    Com<IWICFormatConverter> c;
    UINT w = 0, h = 0;
    if (!f.p || FAILED(f->CreateDecoderFromFilename(file.c_str(), nullptr, GENERIC_READ, WICDecodeMetadataCacheOnDemand, &d)) || FAILED(d->GetFrame(0, &fr)) ||
        FAILED(f->CreateFormatConverter(&c)) ||
        FAILED(c->Initialize(fr, GUID_WICPixelFormat24bppBGR, WICBitmapDitherTypeNone, nullptr, 0, WICBitmapPaletteTypeCustom)) || FAILED(c->GetSize(&w, &h)))
        return nullptr;
    if (!w || !h || (uint64_t)w * h > 120000000) return nullptr;
    int rot = jpegOrientation(file);
    UINT stride = (w * 3 + 3) & ~3u;
    size_t n = (size_t)stride * h;
    std::vector<BYTE> px(n);
    if (FAILED(c->CopyPixels(nullptr, stride, (UINT)n, px.data()))) return nullptr;
    if (rot == 3 || rot == 6 || rot == 8) {   // 180, 90 rechts, 90 links
        UINT W = rot == 3 ? w : h, H = rot == 3 ? h : w, S = (W * 3 + 3) & ~3u;
        std::vector<BYTE> t((size_t)S * H);
        for (UINT y = 0; y < h; y++) for (UINT x = 0; x < w; x++) {
            UINT X = rot == 3 ? w - 1 - x : rot == 6 ? h - 1 - y : y, Y = rot == 3 ? h - 1 - y : rot == 6 ? x : w - 1 - x;
            memcpy(&t[(size_t)S * Y + X * 3], &px[(size_t)stride * y + x * 3], 3);
        }
        px.swap(t);
        w = W; h = H; stride = S; n = px.size();
    }
    HGLOBAL g = GlobalAlloc(GMEM_MOVEABLE, sizeof(BITMAPINFOHEADER) + n);
    if (!g) return nullptr;
    BYTE *b = (BYTE *)GlobalLock(g);
    BITMAPINFOHEADER bi = {};
    bi.biSize = sizeof bi; bi.biWidth = w; bi.biHeight = h; bi.biPlanes = 1; bi.biBitCount = 24; bi.biSizeImage = (DWORD)n;
    memcpy(b, &bi, sizeof bi);
    for (UINT y = 0; y < h; y++) memcpy(b + sizeof bi + (size_t)stride * (h - 1 - y), px.data() + (size_t)stride * y, stride);
    GlobalUnlock(g);
    return g;
}
bool saveClipBitmap(HBITMAP bmp, const std::wstring &file) {
    Com<IWICImagingFactory> f;
    f.p = wic();
    Com<IWICBitmap> b;
    Com<IWICStream> s;
    Com<IWICBitmapEncoder> e;
    Com<IWICBitmapFrameEncode> fr;
    return f.p && SUCCEEDED(f->CreateBitmapFromHBITMAP(bmp, nullptr, WICBitmapIgnoreAlpha, &b)) && SUCCEEDED(f->CreateStream(&s)) &&
           SUCCEEDED(s->InitializeFromFilename(file.c_str(), GENERIC_WRITE)) && SUCCEEDED(f->CreateEncoder(GUID_ContainerFormatPng, nullptr, &e)) &&
           SUCCEEDED(e->Initialize(s, WICBitmapEncoderNoCache)) && SUCCEEDED(e->CreateNewFrame(&fr, nullptr)) && SUCCEEDED(fr->Initialize(nullptr)) &&
           SUCCEEDED(fr->WriteSource(b, nullptr)) && SUCCEEDED(fr->Commit()) && SUCCEEDED(e->Commit());
}

std::wstring tempDir() {
    wchar_t t[MAX_PATH + 1];
    GetTempPathW(MAX_PATH, t);
    std::wstring d = std::wstring(t) + L"Handyspiegel";
    CreateDirectoryW(d.c_str(), nullptr);
    return d;
}

struct Clip { enum { Empty, Secret, Text, Files } kind = Empty; std::string text; std::vector<std::wstring> files; bool image = false, folders = false; };
Clip readClip() {
    Clip c;
    onUi([&] {
        if (!openClip()) return;
        // Passwortmanager kennzeichnen geheime Inhalte; die bleiben auf dem PC.
        UINT ex = RegisterClipboardFormatW(L"ExcludeClipboardContentFromMonitorProcessing"), hi = RegisterClipboardFormatW(L"CanIncludeInClipboardHistory");
        bool secret = IsClipboardFormatAvailable(ex);
        if (HANDLE h = GetClipboardData(hi)) {
            DWORD *p = GlobalSize(h) >= 4 ? (DWORD *)GlobalLock(h) : nullptr;
            if (p) { secret |= *p == 0; GlobalUnlock(h); }
        }
        UINT png = RegisterClipboardFormatW(L"PNG");
        if (secret) c.kind = Clip::Secret;
        else if (HANDLE h = GetClipboardData(CF_HDROP)) {
            UINT n = DragQueryFileW((HDROP)h, 0xffffffff, nullptr, 0);
            for (UINT i = 0; i < n && c.files.size() < 200; i++) {
                std::wstring f(DragQueryFileW((HDROP)h, i, nullptr, 0), 0);
                DragQueryFileW((HDROP)h, i, &f[0], (UINT)f.size() + 1);
                DWORD a = GetFileAttributesW(f.c_str());
                if (a == INVALID_FILE_ATTRIBUTES) continue;
                if (a & FILE_ATTRIBUTE_DIRECTORY) c.folders = true; else c.files.push_back(f);
            }
            c.kind = c.files.empty() && !c.folders ? Clip::Empty : Clip::Files;
        } else if (HANDLE h = GetClipboardData(CF_UNICODETEXT)) {
            if (const wchar_t *p = (const wchar_t *)GlobalLock(h)) {
                std::string t = narrow(std::wstring(p, wcsnlen(p, GlobalSize(h) / 2)));
                GlobalUnlock(h);
                for (char ch : t) if (ch != '\r') c.text += ch;
                c.kind = c.text.empty() ? Clip::Empty : Clip::Text;
            }
        } else if (IsClipboardFormatAvailable(png) || IsClipboardFormatAvailable(CF_BITMAP)) {
            SYSTEMTIME t;
            GetLocalTime(&t);
            wchar_t nm[64];
            swprintf(nm, 64, L"\\Bild %04d-%02d-%02d %02d.%02d.%02d.png", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond);
            std::wstring f = tempDir() + nm;
            bool ok = false;
            if (HANDLE h = GetClipboardData(png)) {
                if (void *p = GlobalLock(h)) {
                    if (FILE *o = _wfopen(f.c_str(), L"wb")) { ok = fwrite(p, 1, GlobalSize(h), o) == GlobalSize(h); fclose(o); }
                    GlobalUnlock(h);
                }
            }
            if (!ok) if (HANDLE h = GetClipboardData(CF_BITMAP)) ok = saveClipBitmap((HBITMAP)h, f);
            if (ok) { c.kind = Clip::Files; c.image = true; c.files.push_back(f); }
        }
        CloseClipboard();
    });
    return c;
}
void writeText(const std::string &t) {
    std::string crlf;
    for (size_t i = 0; i < t.size(); i++) { if (t[i] == '\n' && (!i || t[i - 1] != '\r')) crlf += '\r'; crlf += t[i]; }
    std::wstring w = widen(crlf);
    onUi([&] {
        if (!openClip()) return;
        EmptyClipboard();
        put(CF_UNICODETEXT, mem(w.c_str(), (w.size() + 1) * 2));
        CloseClipboard();
    });
}
void writeFiles(const std::vector<std::wstring> &files) {
    onUi([&] {
        HGLOBAL dib = files.size() == 1 ? imageAsDib(files[0]) : nullptr;
        if (!openClip()) { if (dib) GlobalFree(dib); return; }
        EmptyClipboard();
        putFiles(files);
        put(CF_DIB, dib);
        CloseClipboard();
    });
}

// ---------- Dateinamen ----------
std::string cleanName(std::string n) {
    if (!validUtf8(n)) n = "Datei";
    std::string o;
    for (unsigned char c : n) o += c < 32 || c == 127 || strchr("<>:\"/\\|?*", c) ? '_' : (char)c;
    while (!o.empty() && (o.back() == '.' || o.back() == ' ')) o.pop_back();
    while (!o.empty() && (o.front() == ' ' || o.front() == '.')) o.erase(0, 1);
    size_t dot = o.rfind('.');
    std::string ext = dot != std::string::npos && o.size() - dot <= 12 ? o.substr(dot) : "", stem = o.substr(0, o.size() - ext.size());
    while (stem.size() > 120) { while (!stem.empty() && (stem.back() & 0xC0) == 0x80) stem.pop_back(); if (!stem.empty()) stem.pop_back(); }
    std::string dev = lower(stem.substr(0, stem.find('.')));
    static const char *RES[] = {"con", "prn", "aux", "nul", "com0", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8", "com9", "lpt0",
                                "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9"};
    for (const char *r : RES) if (dev == r) stem = "_" + stem;
    if (stem.empty()) stem = "Datei";
    return stem + ext;
}
const struct { const char *mime, *ext; } TYPES[] = {
    {"image/heic", "heic"}, {"image/heif", "heif"}, {"image/jpeg", "jpg"}, {"image/png", "png"}, {"image/gif", "gif"}, {"image/webp", "webp"},
    {"video/quicktime", "mov"}, {"video/mp4", "mp4"}, {"audio/x-m4a", "m4a"}, {"audio/mp4", "m4a"}, {"audio/mpeg", "mp3"}, {"audio/wav", "wav"},
    {"application/pdf", "pdf"}, {"application/zip", "zip"}, {"text/plain", "txt"}, {"text/html", "html"}, {"text/vcard", "vcf"}, {"text/csv", "csv"}};
std::string extFor(const std::string &mime) {
    std::string m = lower(mime.substr(0, mime.find(';')));
    for (auto &t : TYPES) if (m == t.mime) return t.ext;
    return "";
}
std::string mimeFor(const std::wstring &f) {
    std::string n = lower(narrow(f));
    size_t d = n.rfind('.');
    if (d != std::string::npos) for (auto &t : TYPES) if (n.substr(d + 1) == t.ext) return t.mime;
    return "application/octet-stream";
}
std::string sniff(const std::string &h) {
    auto is = [&](size_t o, const char *s) { return h.compare(o, strlen(s), s) == 0; };
    if (h.size() < 12) return "";
    if (is(0, "\x89PNG")) return "png";
    if (is(0, "\xff\xd8\xff")) return "jpg";
    if (is(0, "GIF8")) return "gif";
    if (is(0, "%PDF")) return "pdf";
    if (is(4, "ftyphei") || is(4, "ftypmif1")) return "heic";
    if (is(4, "ftypqt")) return "mov";
    if (is(4, "ftypM4A")) return "m4a";
    if (is(4, "ftyp")) return "mp4";
    if (is(0, "PK\x03\x04")) return "zip";
    return "";
}
std::wstring uniquePath(const std::string &name) {
    std::wstring dir = austausch::folder(), n = widen(name);
    size_t dot = n.rfind(L'.');
    std::wstring stem = n.substr(0, dot), ext = dot == std::wstring::npos ? L"" : n.substr(dot);
    for (int i = 1;; i++) {
        std::wstring p = dir + L"\\" + stem + (i > 1 ? L" (" + std::to_wstring(i) + L")" : L"") + ext;
        HANDLE h = CreateFileW(p.c_str(), GENERIC_WRITE, 0, nullptr, CREATE_NEW, FILE_ATTRIBUTE_NORMAL, nullptr);
        if (h != INVALID_HANDLE_VALUE) { CloseHandle(h); return p; }
        if (GetLastError() != ERROR_FILE_EXISTS || i > 9999) return L"";
    }
}
// Programme und Office-Dateien als "aus dem Netz" kennzeichnen, damit Windows vor dem Oeffnen warnt
void markOfWeb(const std::wstring &p) {
    static const char *SAFE[] = {"heic", "heif", "jpg", "jpeg", "png", "gif", "webp", "mov", "mp4", "m4a", "mp3", "wav", "txt", "csv", "vcf"};
    std::string n = lower(narrow(p)), e = n.substr(n.rfind('.') == std::string::npos ? n.size() : n.rfind('.') + 1);
    for (const char *s : SAFE) if (e == s) return;
    if (FILE *f = _wfopen((p + L":Zone.Identifier").c_str(), L"wb")) { fputs("[ZoneTransfer]\r\nZoneId=3\r\n", f); fclose(f); }
}

// ---------- HTTP ----------
struct Req {
    SOCKET s;
    std::string method, path, buf;            // buf = schon gelesener Teil des Inhalts
    std::map<std::string, std::string> h;
    bool chunked = false;
    int64_t left = 0;                         // noch nicht gelesene Bytes (bzw. im aktuellen Block)
    bool done = false;

    int more() {
        char b[65536];
        int n = recv(s, b, sizeof b, 0);
        if (n > 0) buf.append(b, n);
        return n;
    }
    bool line(std::string &l) {
        size_t p;
        while ((p = buf.find("\r\n")) == std::string::npos) if (buf.size() > 4096 || more() <= 0) return false;
        l = buf.substr(0, p);
        buf.erase(0, p + 2);
        return true;
    }
    // Liefert das naechste Stueck Inhalt; leer = Ende, false = Verbindung gestoert
    bool body(std::string &o) {
        o.clear();
        if (done) return true;
        if (chunked && !left) {
            std::string l;
            if (!line(l)) return false;
            char *e;
            unsigned long long n = strtoull(l.c_str(), &e, 16);
            if (e == l.c_str() || n > (1ull << 40)) return false;
            left = (int64_t)n;
            if (!left) { while (line(l) && !l.empty()) {} done = true; return true; }
        }
        if (!left) { done = true; return true; }
        if (buf.empty() && more() <= 0) return false;
        size_t n = (size_t)std::min<int64_t>(left, (int64_t)buf.size());
        o.assign(buf, 0, n);
        buf.erase(0, n);
        left -= n;
        if (chunked && !left) { std::string l; if (!line(l)) return false; }
        return true;
    }
    bool all(std::string &o, size_t limit) {
        std::string p;
        o.clear();
        for (;;) {
            if (!body(p)) return false;
            if (p.empty()) return true;
            o += p;
            if (o.size() > limit) return false;
        }
    }
};
bool sendAll(SOCKET s, const char *d, size_t n) {
    while (n) { int k = send(s, d, (int)std::min<size_t>(n, 1 << 20), 0); if (k <= 0) return false; d += k; n -= k; }
    return true;
}
void reply(SOCKET s, int code, const char *type, const std::string &body, const std::string &extra = "") {
    const char *t = code == 200 ? "OK" : code == 204 ? "No Content" : code == 400 ? "Bad Request" : code == 404 ? "Not Found" : code == 413 ? "Payload Too Large" : code == 507 ? "Insufficient Storage" : "Error";
    char h[512];
    snprintf(h, sizeof h, "HTTP/1.1 %d %s\r\nContent-Type: %s\r\nContent-Length: %zu\r\nConnection: close\r\nCache-Control: no-store\r\n"
             "X-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\nReferrer-Policy: no-referrer\r\n", code, t, type, body.size());
    std::string o = std::string(h) + extra + "\r\n" + body;
    sendAll(s, o.data(), o.size());
}
std::string resource(int id) {
    HRSRC r = FindResourceW(nullptr, MAKEINTRESOURCEW(id), RT_RCDATA);
    HGLOBAL g = r ? LoadResource(nullptr, r) : nullptr;
    return g ? std::string((const char *)LockResource(g), SizeofResource(nullptr, r)) : "";
}
void replaceAll(std::string &s, const std::string &a, const std::string &b) {
    for (size_t p = 0; (p = s.find(a, p)) != std::string::npos; p += b.size()) s.replace(p, a.size(), b);
}
std::string html(const std::string &s) {
    std::string o;
    for (char c : s) { if (c == '&') o += "&amp;"; else if (c == '<') o += "&lt;"; else if (c == '>') o += "&gt;"; else if (c == '"') o += "&quot;"; else o += c; }
    return o;
}

void received(const std::wstring &file) {
    std::vector<std::wstring> all;
    {
        std::lock_guard<std::mutex> l(g_m);
        if (nowMs() - g_batchTime > 20000) { g_batch.clear(); g_batchTexts = 0; }
        g_batchTime = nowMs();
        if (file.empty()) g_batchTexts++;
        else g_batch.push_back(file);
        all = g_batch;
    }
    if (!file.empty()) writeFiles(all);
    PostMessageW(g_hwnd, WM_APP_RECEIVED, 0, 0);
}

std::string stamp(const char *what) {
    SYSTEMTIME t;
    GetLocalTime(&t);
    char b[80];
    snprintf(b, sizeof b, "%s %04d-%02d-%02d %02d-%02d-%02d", what, t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond);
    return b;
}
// Formatierter Text -> reiner Text, ueber das unsichtbare RichEdit-Feld von Windows
std::string rtfText(const std::string &in0) {
    // \'fc haengt sonst von der Zeichentabelle des Prozesses ab (hier UTF-8): als Unicode einsetzen
    std::string rtf, o;
    for (size_t i = 0; i < in0.size(); i++) {
        if (in0[i] == '\\' && i + 3 < in0.size() && in0[i + 1] == '\\') { rtf += "\\\\"; i++; continue; }
        if (in0[i] == '\\' && i + 3 < in0.size() && in0[i + 1] == '\'') {
            char c = (char)strtol(in0.substr(i + 2, 2).c_str(), nullptr, 16);
            size_t q = rtf.size();
            while (q && isdigit((unsigned char)rtf[q - 1])) q--;
            bool fallback = q < rtf.size() && q >= 2 && rtf[q - 1] == 'u' && rtf[q - 2] == '\\';   // Ersatzzeichen nach \uN
            wchar_t w = 0;
            if ((c & 0x80) && !fallback && MultiByteToWideChar(1252, 0, &c, 1, &w, 1) == 1) { rtf += "{\\uc0\\u" + std::to_string((int)w) + "}"; i += 3; continue; }
        }
        rtf += in0[i];
    }
    onUi([&] {
        LoadLibraryExW(L"msftedit.dll", nullptr, LOAD_LIBRARY_SEARCH_SYSTEM32);
        HWND e = CreateWindowExW(0, L"RICHEDIT50W", L"", WS_CHILD | ES_MULTILINE, 0, 0, 100, 100, g_hwnd, nullptr, nullptr, nullptr);
        if (!e) return;
        SendMessageW(e, EM_EXLIMITTEXT, 0, 16 << 20);
        struct In { std::string *s; size_t p; } in = {&rtf, 0};
        EDITSTREAM es = {};
        es.dwCookie = (DWORD_PTR)&in;
        es.pfnCallback = [](DWORD_PTR c, LPBYTE b, LONG n, LONG *got) -> DWORD {
            In *i = (In *)c;
            *got = (LONG)std::min<size_t>(n, i->s->size() - i->p);
            memcpy(b, i->s->data() + i->p, *got);
            i->p += *got;
            return 0;
        };
        SendMessageW(e, EM_STREAMIN, SF_RTF, (LPARAM)&es);
        int n = GetWindowTextLengthW(e);
        std::wstring w(n + 1, 0);
        w.resize(GetWindowTextW(e, &w[0], n + 1));
        DestroyWindow(e);
        o = narrow(w);
    });
    return o;
}
// Was der Kurzbefehl ohne Dateinamen schickt, kann kopierter Text oder ein Link sein.
std::string asText(const std::string &d, const std::string &type) {
    if (d.compare(0, 5, "{\\rtf") == 0) return rtfText(d);
    if (d.compare(0, 8, "bplist00") == 0 || (d.compare(0, 5, "<?xml") == 0 && d.find("<plist") != std::string::npos)) {   // .webloc
        plist_t p = nullptr;
        plist_from_memory(d.data(), (uint32_t)d.size(), &p, nullptr);
        plist_t u = p && PLIST_IS_DICT(p) ? plist_dict_get_item(p, "URL") : nullptr;
        std::string s = u && PLIST_IS_STRING(u) ? plist_get_string_ptr(u, nullptr) : "";
        if (p) plist_free(p);
        return s;
    }
    std::string m = lower(type.substr(0, type.find(';')));
    if (m == "text/plain" && validUtf8(d) && d.find('\0') == std::string::npos) return d;
    if ((m.empty() || m == "application/octet-stream" || m == "text/uri-list") && d.size() < 4096 && (d.compare(0, 7, "http://") == 0 || d.compare(0, 8, "https://") == 0) && validUtf8(d)) return d;
    return "";
}
void postFile(Req &r, bool guess) {
    std::string name = r.h.count("x-name") ? cleanName(urlDecode(r.h["x-name"])) : stamp("iPhone"), given = lower(urlDecode(r.h["x-endung"]));
    while (!given.empty() && given[0] == '.') given.erase(0, 1);
    for (char c : given) if (!isalnum((unsigned char)c)) { given.clear(); break; }
    if (given.size() > 10) given.clear();
    int64_t size = r.chunked ? 0 : r.left;
    ULARGE_INTEGER freeB;
    if (GetDiskFreeSpaceExW(austausch::folder().c_str(), &freeB, nullptr, nullptr) && (uint64_t)size + (100u << 20) > freeB.QuadPart)
        return reply(r.s, 507, "text/plain; charset=utf-8", "Auf dem PC ist zu wenig Platz.");
    std::wstring part = austausch::folder() + L"\\" + widen(randomHex(8)) + L".teil";
    FILE *f = _wfopen(part.c_str(), L"wb");
    if (!f) return reply(r.s, 500, "text/plain; charset=utf-8", "Der Empfangsordner ist nicht beschreibbar.");
    std::string p, head;
    int64_t got = 0;
    bool ok = true;
    for (;;) {
        if (!r.body(p)) { ok = false; break; }
        if (p.empty()) break;
        if (head.size() < 64) head += p.substr(0, 64);
        got += p.size();
        if (fwrite(p.data(), 1, p.size(), f) != p.size()) { ok = false; break; }
    }
    if (fclose(f)) ok = false;
    if (!ok || !got) {
        DeleteFileW(part.c_str());
        logf("Empfang abgebrochen nach %lld Bytes", (long long)got);
        return reply(r.s, ok ? 400 : 500, "text/plain; charset=utf-8", ok ? "Die Datei war leer." : "Übertragung abgebrochen.");
    }
    if (guess && !r.h.count("x-name") && got <= 4 << 20) {
        std::string d, t;
        if (FILE *i = _wfopen(part.c_str(), L"rb")) { d.resize((size_t)got); d.resize(fread(&d[0], 1, d.size(), i)); fclose(i); }
        t = asText(d, r.h["content-type"]);
        if (!t.empty()) {
            DeleteFileW(part.c_str());
            writeText(t);
            logf("Text empfangen, %zu Zeichen", widen(t).size());
            received(L"");
            return reply(r.s, 200, "text/plain; charset=utf-8", "In der PC-Zwischenablage");
        }
    }
    std::string low = lower(name), ext = given.empty() ? sniff(head) : given;
    if (ext.empty()) ext = extFor(r.h["content-type"]);
    size_t dot = low.rfind('.');
    std::string have = dot == std::string::npos ? "" : low.substr(dot + 1);
    // Der Kurzbefehl liefert Name und Endung getrennt, die Webseite den vollen Namen.
    if (!ext.empty() && have != ext && (!given.empty() || have.empty())) name += "." + ext;
    std::wstring dst = uniquePath(name);
    if (dst.empty() || !MoveFileExW(part.c_str(), dst.c_str(), MOVEFILE_REPLACE_EXISTING)) {
        DeleteFileW(part.c_str());
        return reply(r.s, 500, "text/plain; charset=utf-8", "Speichern fehlgeschlagen.");
    }
    markOfWeb(dst);
    logf("Datei empfangen, %lld Bytes, Typ %s", (long long)got, ext.empty() ? have.c_str() : ext.c_str());
    received(dst);
    reply(r.s, 200, "text/plain; charset=utf-8", "Auf dem PC: " + narrow(dst.substr(dst.rfind(L'\\') + 1)));
}
void postText(Req &r) {
    std::string b, t;
    if (!r.all(b, 8u << 20)) return reply(r.s, 413, "text/plain; charset=utf-8", "Der Text ist zu lang.");
    t = jsonField(b, "text");
    if (t.empty() || !validUtf8(t)) return reply(r.s, 400, "text/plain; charset=utf-8", "Es war kein Text dabei.");
    writeText(t);
    logf("Text empfangen, %zu Zeichen", widen(t).size());
    received(L"");
    reply(r.s, 200, "text/plain; charset=utf-8", "In der PC-Zwischenablage");
}
void getClip(Req &r, const std::string &base) {
    Clip c = readClip();
    std::string o;
    if (c.kind == Clip::Text) o = "{\"text\":" + jsonStr(c.text) + ",\"hinweis\":\"Text vom PC kopiert\"}";
    else if (c.kind == Clip::Files && !c.files.empty()) {
        o = "{\"dateien\":[";
        std::lock_guard<std::mutex> l(g_m);
        g_offer.clear();
        for (size_t i = 0; i < c.files.size(); i++) {
            std::string id = randomHex(8), n = narrow(c.files[i].substr(c.files[i].find_last_of(L"\\/") + 1));
            g_offer[id] = c.files[i];
            o += (i ? "," : "") + jsonStr(base + "/d/" + id + "/" + urlEncode(n));
        }
        std::string k = c.files.size() == 1 ? "1 Datei" : std::to_string(c.files.size()) + " Dateien";
        o += c.image ? "],\"hinweis\":\"Bild vom PC kopiert\"}" : "],\"teilen\":\"ja\",\"hinweis\":\"" + k + " vom PC geholt" + (c.folders ? " (Ordner ausgelassen)" : "") + "\"}";
    } else {
        o = std::string("{\"hinweis\":\"") + (c.kind == Clip::Secret ? "Der kopierte Inhalt ist als geheim markiert und bleibt auf dem PC" :
            c.kind == Clip::Files ? "Ordner lassen sich nicht übertragen, nur Dateien" : "Auf dem PC ist nichts kopiert") + "\"}";
    }
    reply(r.s, 200, "application/json; charset=utf-8", o);
}
void sendFile(Req &r, const std::wstring &f) {
    HANDLE h = f.empty() ? INVALID_HANDLE_VALUE : CreateFileW(f.c_str(), GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, nullptr, OPEN_EXISTING, FILE_FLAG_SEQUENTIAL_SCAN, nullptr);
    LARGE_INTEGER n;
    if (h == INVALID_HANDLE_VALUE || !GetFileSizeEx(h, &n)) {
        if (h != INVALID_HANDLE_VALUE) CloseHandle(h);
        return reply(r.s, 404, "text/plain; charset=utf-8", "Diese Datei steht nicht mehr bereit.");
    }
    std::string o = "HTTP/1.1 200 OK\r\nContent-Type: " + mimeFor(f) + "\r\nContent-Length: " + std::to_string(n.QuadPart) +
        "\r\nContent-Disposition: attachment; filename*=UTF-8''" + urlEncode(narrow(f.substr(f.find_last_of(L"\\/") + 1))) +
        "\r\nConnection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\n\r\n";
    bool ok = sendAll(r.s, o.data(), o.size());
    std::vector<char> b(1 << 18);
    DWORD k = 0;
    int64_t left = n.QuadPart;
    while (ok && r.method != "HEAD" && left > 0 && ReadFile(h, b.data(), (DWORD)std::min<int64_t>(left, (int64_t)b.size()), &k, nullptr) && k) { ok = sendAll(r.s, b.data(), k); left -= k; }
    CloseHandle(h);
    logf("Datei an iPhone %s", ok && !left ? "gesendet" : "abgebrochen");
}

void getFile(Req &r, const std::string &rest) {
    std::wstring f;
    {
        std::lock_guard<std::mutex> l(g_m);
        auto it = g_offer.find(rest.substr(0, rest.find('/')));
        if (it != g_offer.end()) f = it->second;
    }
    sendFile(r, f);
}

// Mehrere Dateien als unkomprimiertes ZIP; liefert den Pfad oder "" (zu gross, kein Platz)
std::wstring makeZip(const std::vector<std::wstring> &files) {
    static const std::vector<uint32_t> crcT = [] {
        std::vector<uint32_t> t(256);
        for (uint32_t i = 0; i < 256; i++) { uint32_t c = i; for (int k = 0; k < 8; k++) c = c & 1 ? 0xEDB88320 ^ c >> 1 : c >> 1; t[i] = c; }
        return t;
    }();
    std::wstring path = tempDir() + L"\\" + widen(stamp("Vom PC")) + L".zip";
    FILE *o = _wfopen(path.c_str(), L"wb");
    if (!o) return L"";
    auto le = [](std::string &s, uint32_t v, int n) { while (n--) { s += (char)v; v >>= 8; } };
    std::string dir;
    std::map<std::string, int> used;
    std::vector<char> b(1 << 18);
    uint64_t pos = 0;
    int count = 0;
    bool ok = true;
    for (auto &p : files) {
        FILE *i = _wfopen(p.c_str(), L"rb");
        if (!i) { ok = false; break; }
        std::string n = narrow(p.substr(p.find_last_of(L"\\/") + 1)), key = lower(n);
        if (int k = used[key]++) { size_t d = n.rfind('.'); n.insert(d == std::string::npos ? n.size() : d, " (" + std::to_string(k + 1) + ")"); }
        std::string h = "PK\x03\x04";
        le(h, 20, 2); le(h, 0x0800, 2); le(h, 0, 2); le(h, 0, 2); le(h, 0x5C21, 2);   // UTF-8-Namen, ohne Kompression
        std::string zero(12, 0);
        std::string lens;
        le(lens, (uint32_t)n.size(), 2); le(lens, 0, 2);
        std::string rec = h + zero + lens + n;
        ok = fwrite(rec.data(), 1, rec.size(), o) == rec.size();
        uint32_t c = ~0u;
        uint64_t size = 0;
        size_t k;
        while (ok && (k = fread(b.data(), 1, b.size(), i)) > 0) {
            for (size_t x = 0; x < k; x++) c = crcT[(c ^ (unsigned char)b[x]) & 255] ^ c >> 8;
            size += k;
            ok = fwrite(b.data(), 1, k, o) == k && pos + size < 4000000000ull;
        }
        fclose(i);
        c = ~c;
        std::string f;
        le(f, c, 4); le(f, (uint32_t)size, 4); le(f, (uint32_t)size, 4);
        if (!ok || _fseeki64(o, pos + 14, SEEK_SET) || fwrite(f.data(), 1, 12, o) != 12 || _fseeki64(o, 0, SEEK_END)) { ok = false; break; }
        dir += "PK\x01\x02";
        le(dir, 20, 2);
        dir += h.substr(4) + f + lens;
        le(dir, 0, 2); le(dir, 0, 2); le(dir, 0, 2); le(dir, 0, 4); le(dir, (uint32_t)pos, 4);
        dir += n;
        pos += rec.size() + size;
        count++;
    }
    std::string e = dir + "PK\x05\x06";
    le(e, 0, 4); le(e, count, 2); le(e, count, 2); le(e, (uint32_t)dir.size(), 4); le(e, (uint32_t)pos, 4); le(e, 0, 2);
    ok = ok && fwrite(e.data(), 1, e.size(), o) == e.size();
    if (fclose(o)) ok = false;
    if (!ok) { DeleteFileW(path.c_str()); return L""; }
    return path;
}
// Direkter Inhalt der PC-Zwischenablage fuer einen Kurzbefehl mit zwei Aktionen
void getRaw(Req &r) {
    Clip c = readClip();
    if (c.kind == Clip::Text) return reply(r.s, 200, "text/plain; charset=utf-8", c.text);
    if (c.kind != Clip::Files || c.files.empty()) return reply(r.s, 204, "text/plain; charset=utf-8", "");
    if (c.files.size() == 1) return sendFile(r, c.files[0]);
    std::wstring z = makeZip(c.files);
    if (z.empty()) return reply(r.s, 507, "text/plain; charset=utf-8", "Die Dateien sind zusammen zu groß.");
    sendFile(r, z);
    DeleteFileW(z.c_str());
}

void handle(SOCKET s) {
    Req r;
    r.s = s;
    size_t e;
    while ((e = r.buf.find("\r\n\r\n")) == std::string::npos) if (r.buf.size() > 32768 || r.more() <= 0) return;
    std::string head = r.buf.substr(0, e + 2);
    r.buf.erase(0, e + 4);
    size_t p = head.find("\r\n"), a = head.find(' '), b = head.find(' ', a + 1);
    if (a == std::string::npos || b == std::string::npos || b > p) return;
    r.method = head.substr(0, a);
    r.path = head.substr(a + 1, b - a - 1);
    while (p + 2 < head.size()) {
        size_t q = head.find("\r\n", p + 2), c = head.find(':', p + 2);
        if (q == std::string::npos) break;
        if (c < q) {
            size_t v = head.find_first_not_of(" \t", c + 1);
            r.h[lower(head.substr(p + 2, c - p - 2))] = v < q ? head.substr(v, q - v) : "";
        }
        p = q;
    }
    r.chunked = lower(r.h["transfer-encoding"]).find("chunked") != std::string::npos;
    if (!r.chunked && r.h.count("content-length")) r.left = std::max(0ll, atoll(r.h["content-length"].c_str()));

    size_t t = r.path.find('/', 1);
    std::string seg = r.path.substr(0, t), rest = t == std::string::npos ? "" : r.path.substr(t);
    rest = rest.substr(0, rest.find('?'));
    if (!sameSecret(seg, "/" + g_set.shareKey)) return reply(s, 404, "text/plain; charset=utf-8", "Nicht gefunden.");
    if (lower(r.h["expect"]) == "100-continue") sendAll(s, "HTTP/1.1 100 Continue\r\n\r\n", 25);
    std::string host = r.h["host"];
    for (char c : host) if (!isalnum((unsigned char)c) && !strchr(".-:[]", c)) { host.clear(); break; }
    if (host.empty()) host = g_host + ":" + std::to_string(g_port);
    std::string base = "http://" + host + "/" + g_set.shareKey;

    if (r.method == "POST" && rest == "/text") postText(r);
    else if (r.method == "POST" && rest == "/datei") postFile(r, false);
    else if (r.method == "POST" && rest == "/senden") postFile(r, true);
    else if (r.method != "GET" && r.method != "HEAD") reply(s, 400, "text/plain; charset=utf-8", "Nicht unterstützt.");
    else if (rest.empty() || rest == "/") {
        std::string page = resource(IDR_PAGE);
        replaceAll(page, "{{NAME}}", html(g_set.name));
        replaceAll(page, "{{ADRESSE}}", html(austausch::address()));
        replaceAll(page, "{{BASIS}}", "/" + g_set.shareKey);
        reply(s, 200, "text/html; charset=utf-8", page);
    }
    else if (rest == "/holen") getClip(r, base);
    else if (rest.compare(0, 3, "/d/") == 0) getFile(r, rest.substr(3));
    else if (rest == "/kopie") getRaw(r);
    else reply(s, 404, "text/plain; charset=utf-8", "Nicht gefunden.");
}

bool localPeer(const sockaddr_in &a) {
    uint32_t i = ntohl(a.sin_addr.s_addr);
    return (i >> 24) == 10 || (i >> 20) == 0xAC1 || (i >> 16) == 0xC0A8 || (i >> 16) == 0xA9FE || (i >> 24) == 127 || (i >> 22) == (0x64400000u >> 22);
}

void loop() {
    CoInitializeEx(nullptr, COINIT_MULTITHREADED);
    while (!g_quit) {
        sockaddr_in a;
        int n = sizeof a;
        SOCKET s = accept(g_listen, (sockaddr *)&a, &n);
        if (s == INVALID_SOCKET) { if (g_quit) break; Sleep(50); continue; }
        if ((!localPeer(a) && !g_test) || !g_set.share || g_active >= 24) { closesocket(s); continue; }
        DWORD ms = 30000;
        setsockopt(s, SOL_SOCKET, SO_RCVTIMEO, (char *)&ms, sizeof ms);
        setsockopt(s, SOL_SOCKET, SO_SNDTIMEO, (char *)&ms, sizeof ms);
        g_active++;
        std::thread([s] {
            CoInitializeEx(nullptr, COINIT_MULTITHREADED);
            handle(s);
            shutdown(s, SD_SEND);
            char b[4096];                     // Rest abholen, sonst verwirft Windows die Antwort
            DWORD t = 1000;
            setsockopt(s, SOL_SOCKET, SO_RCVTIMEO, (char *)&t, sizeof t);
            for (int i = 0; i < 64 && recv(s, b, sizeof b, 0) > 0; i++) {}
            closesocket(s);
            CoUninitialize();
            g_active--;
        }).detach();
    }
    CoUninitialize();
}
}  // namespace

namespace austausch {
std::wstring folder() {
    PWSTR p = nullptr;
    std::wstring d = dataDir();
    if (SUCCEEDED(SHGetKnownFolderPath(FOLDERID_Downloads, 0, nullptr, &p)) && p) d = p;
    CoTaskMemFree(p);
    d += L"\\Handyspiegel";
    CreateDirectoryW(d.c_str(), nullptr);
    return d;
}
std::string address() { return g_port ? "http://" + g_host + ":" + std::to_string(g_port) + "/" + g_set.shareKey : ""; }
static void removeAll(const std::wstring &dir, const wchar_t *pattern) {
    WIN32_FIND_DATAW d;
    HANDLE h = FindFirstFileW((dir + L"\\" + pattern).c_str(), &d);
    if (h == INVALID_HANDLE_VALUE) return;
    do if (!(d.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY)) DeleteFileW((dir + L"\\" + d.cFileName).c_str()); while (FindNextFileW(h, &d));
    FindClose(h);
}
void start() {
    removeAll(tempDir(), L"*");               // Zwischendateien vom letzten Mal
    removeAll(folder(), L"????????????????.teil");
    WSADATA w;
    WSAStartup(MAKEWORD(2, 2), &w);
    char h[256] = "";
    dnssd_host_name(h, sizeof h);
    g_host = lower(h);
    if (g_set.shareKey.size() != 32) { g_set.shareKey = randomHex(16); g_set.save(); }
    g_listen = socket(AF_INET, SOCK_STREAM, 0);
    BOOL on = TRUE;
    setsockopt(g_listen, SOL_SOCKET, SO_EXCLUSIVEADDRUSE, (char *)&on, sizeof on);
    sockaddr_in a = {};
    a.sin_family = AF_INET;
    int first = g_set.sharePort > 1024 && g_set.sharePort < 65500 ? g_set.sharePort : 47800;
    for (int i = 0; i < 20; i++) {
        a.sin_port = htons((u_short)(first + i));
        if (!bind(g_listen, (sockaddr *)&a, sizeof a) && !listen(g_listen, 16)) { g_port = first + i; break; }
    }
    if (!g_port) { logf("Austausch: kein freier Port (Fehler %d)", WSAGetLastError()); closesocket(g_listen); g_listen = INVALID_SOCKET; return; }
    if (g_port != g_set.sharePort) { g_set.sharePort = g_port; g_set.save(); }
    logf("Austausch bereit auf %s, Port %d", g_host.c_str(), g_port);
    g_thread = std::thread(loop);
}
void stop() {
    g_quit = true;
    if (g_listen != INVALID_SOCKET) closesocket(g_listen);
    if (g_thread.joinable()) g_thread.join();
}
void newKey() {
    g_set.shareKey = randomHex(16);
    g_set.save();
    std::lock_guard<std::mutex> l(g_m);
    g_offer.clear();
}
int offer(HDROP d) {
    std::vector<std::wstring> v;
    UINT n = DragQueryFileW(d, 0xffffffff, nullptr, 0);
    for (UINT i = 0; i < n; i++) {
        std::wstring f(DragQueryFileW(d, i, nullptr, 0), 0);
        DragQueryFileW(d, i, &f[0], (UINT)f.size() + 1);
        if (!(GetFileAttributesW(f.c_str()) & FILE_ATTRIBUTE_DIRECTORY)) v.push_back(f);
    }
    if (!v.empty()) writeFiles(v);
    return (int)v.size();
}
std::string summary(std::wstring &select) {
    std::lock_guard<std::mutex> l(g_m);
    select = g_batch.empty() ? L"" : g_batch.back();
    if (g_batch.empty()) return g_batchTexts ? "Text vom iPhone kopiert. Mit Strg+V einfügen." : "";
    if (g_batch.size() == 1) return narrow(select.substr(select.rfind(L'\\') + 1)) + " empfangen. Klicken zum Anzeigen oder mit Strg+V einfügen.";
    return std::to_string(g_batch.size()) + " Dateien empfangen. Klicken zum Anzeigen oder mit Strg+V einfügen.";
}
}
