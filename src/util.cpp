#include "app.h"
#include <bcrypt.h>
#include <shlobj.h>
#include <cstdarg>
#include <cstdio>
#include <map>

bool g_debug = false, g_test = false;
Settings g_set;
static FILE *g_log;
static std::mutex g_logMutex;

std::wstring widen(const std::string &s) {
    if (s.empty()) return {};
    int n = MultiByteToWideChar(CP_UTF8, 0, s.data(), (int)s.size(), nullptr, 0);
    std::wstring w(n, 0);
    MultiByteToWideChar(CP_UTF8, 0, s.data(), (int)s.size(), &w[0], n);
    return w;
}
std::string narrow(const std::wstring &w) {
    if (w.empty()) return {};
    int n = WideCharToMultiByte(CP_UTF8, 0, w.data(), (int)w.size(), nullptr, 0, nullptr, nullptr);
    std::string s(n, 0);
    WideCharToMultiByte(CP_UTF8, 0, w.data(), (int)w.size(), &s[0], n, nullptr, nullptr);
    return s;
}
std::wstring dataDir() {
    static std::wstring dir = [] {
        PWSTR p = nullptr;
        std::wstring d = L".";
        if (SUCCEEDED(SHGetKnownFolderPath(FOLDERID_RoamingAppData, 0, nullptr, &p))) d = p;
        CoTaskMemFree(p);
        d += L"\\Handyspiegel";
        CreateDirectoryW(d.c_str(), nullptr);
        return d;
    }();
    return dir;
}
std::wstring exePath() {
    wchar_t b[32768];
    DWORD n = GetModuleFileNameW(nullptr, b, 32768);
    return std::wstring(b, n);
}
uint64_t nowMs() { return GetTickCount64(); }

void logOpen(bool debug) {
    g_debug = debug;
    g_log = _wfopen((dataDir() + L"\\protokoll.txt").c_str(), L"w");
}
void logf(const char *fmt, ...) {
    std::lock_guard<std::mutex> l(g_logMutex);
    if (!g_log) return;
    SYSTEMTIME t;
    GetLocalTime(&t);
    fprintf(g_log, "%02d:%02d:%02d.%03d  ", t.wHour, t.wMinute, t.wSecond, t.wMilliseconds);
    va_list a;
    va_start(a, fmt);
    __mingw_vfprintf(g_log, fmt, a);
    va_end(a);
    fputc('\n', g_log);
    fflush(g_log);
}

static std::wstring iniPath() { return dataDir() + L"\\einstellungen.ini"; }

void Settings::load() {
    std::map<std::string, std::string> kv;
    if (FILE *f = _wfopen(iniPath().c_str(), L"rb")) {
        char line[1024];
        while (fgets(line, sizeof line, f)) {
            std::string s = line;
            while (!s.empty() && (s.back() == '\n' || s.back() == '\r')) s.pop_back();
            size_t e = s.find('=');
            if (e != std::string::npos) kv[s.substr(0, e)] = s.substr(e + 1);
        }
        fclose(f);
    }
    auto str = [&](const char *k, std::string &v) { if (kv.count(k)) v = kv[k]; };
    auto flag = [&](const char *k, bool &v) { if (kv.count(k)) v = kv[k] == "1"; };
    str("name", name);
    str("kennung", mac);
    str("update_versucht", updateTried);
    if (kv.count("qualitaet")) quality = atoi(kv["qualitaet"].c_str());
    if (quality < 0 || quality > 2) quality = 0;
    flag("vordergrund", topmost);
    flag("stumm", muted);
    flag("infobereich", tray);
    flag("pin", requirePin);
    flag("auto_update", autoUpdate);
    flag("hardware_dekodierung", hwDecode);
    flag("hintergrund", background);
    flag("infobereich_hinweis", trayHint);
    flag("austausch", share);
    str("austausch_schluessel", shareKey);
    str("android_gekoppelt", androidKnown);
    if (kv.count("austausch_port")) sharePort = atoi(kv["austausch_port"].c_str());
    flag("firewall_gefragt", firewallAsked);

    bool dirty = false;
    if (name.empty()) {
        wchar_t b[256];
        DWORD n = 256;
        name = GetComputerNameExW(ComputerNamePhysicalDnsHostname, b, &n) && n ? narrow(b) : "Windows-PC";
        dirty = true;
    }
    if (mac.size() != 17) {
        unsigned char r[6] = {0};
        BCryptGenRandom(nullptr, r, 6, BCRYPT_USE_SYSTEM_PREFERRED_RNG);
        r[0] = (r[0] & 0xfc) | 0x02;          // lokal vergebene Unicast-Adresse
        char b[18];
        snprintf(b, sizeof b, "%02X:%02X:%02X:%02X:%02X:%02X", r[0], r[1], r[2], r[3], r[4], r[5]);
        mac = b;
        dirty = true;
    }
    if (dirty) save();
}
void Settings::save() const {
    std::wstring tmp = iniPath() + L".neu";
    FILE *f = _wfopen(tmp.c_str(), L"wb");
    if (!f) return;
    fprintf(f, "name=%s\nkennung=%s\nupdate_versucht=%s\nqualitaet=%d\nvordergrund=%d\nstumm=%d\n"
               "infobereich=%d\npin=%d\nauto_update=%d\nhardware_dekodierung=%d\nfirewall_gefragt=%d\n"
               "hintergrund=%d\ninfobereich_hinweis=%d\naustausch=%d\naustausch_schluessel=%s\naustausch_port=%d\nandroid_gekoppelt=%s\n",
            name.c_str(), mac.c_str(), updateTried.c_str(), quality, topmost, muted, tray,
            requirePin, autoUpdate, hwDecode, firewallAsked,
            background, trayHint, share, shareKey.c_str(), sharePort, androidKnown.c_str());
    fclose(f);
    MoveFileExW(tmp.c_str(), iniPath().c_str(), MOVEFILE_REPLACE_EXISTING);
}

static const wchar_t *RUN = L"Software\\Microsoft\\Windows\\CurrentVersion\\Run";
bool autostartEnabled() {
    return RegGetValueW(HKEY_CURRENT_USER, RUN, APP_NAME, RRF_RT_REG_SZ, nullptr, nullptr, nullptr) == ERROR_SUCCESS;
}
void setAutostart(bool on) {
    if (on) {
        std::wstring v = L"\"" + exePath() + L"\" --tray";
        RegSetKeyValueW(HKEY_CURRENT_USER, RUN, APP_NAME, REG_SZ, v.c_str(), (DWORD)((v.size() + 1) * 2));
    } else {
        RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, APP_NAME);
    }
}
