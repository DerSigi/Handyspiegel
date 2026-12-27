// Selbst-Update ueber GitHub-Releases: neue .exe laden, SHA-256 pruefen, austauschen, neu starten.
#include "app.h"
#include <bcrypt.h>
#include <winhttp.h>
#include <cstdio>
#include <cstring>
#include <thread>
#include <plist/plist.h>

namespace {
std::atomic<bool> g_busy{false};

bool httpGet(const std::string &url, std::string &out, size_t limit) {
    URL_COMPONENTS c = {};
    c.dwStructSize = sizeof c;
    wchar_t host[256], path[4096];
    c.lpszHostName = host; c.dwHostNameLength = 256;
    c.lpszUrlPath = path; c.dwUrlPathLength = 4096;
    std::wstring w = widen(url);
    if (!WinHttpCrackUrl(w.c_str(), 0, 0, &c) || c.nScheme != INTERNET_SCHEME_HTTPS) return false;
    HINTERNET s = WinHttpOpen(L"Handyspiegel/" APP_VERSION_W, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, nullptr, nullptr, 0);
    HINTERNET h = s ? WinHttpConnect(s, host, c.nPort, 0) : nullptr;
    HINTERNET r = h ? WinHttpOpenRequest(h, L"GET", path, nullptr, nullptr, nullptr, WINHTTP_FLAG_SECURE) : nullptr;
    bool ok = false;
    if (r) {
        WinHttpSetTimeouts(r, 10000, 10000, 20000, 60000);
        DWORD code = 0, n = sizeof code;
        if (WinHttpSendRequest(r, L"Accept: */*\r\n", (DWORD)-1, nullptr, 0, 0, 0) && WinHttpReceiveResponse(r, nullptr) &&
            WinHttpQueryHeaders(r, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, nullptr, &code, &n, nullptr) && code == 200) {
            ok = true;
            char buf[65536];
            DWORD got = 0;
            while ((ok = WinHttpReadData(r, buf, sizeof buf, &got)) && got) {
                out.append(buf, got);
                if (out.size() > limit) { ok = false; break; }
            }
        } else {
            logf("Update: Antwort %lu, Fehler %lu", code, GetLastError());
        }
        WinHttpCloseHandle(r);
    }
    if (h) WinHttpCloseHandle(h);
    if (s) WinHttpCloseHandle(s);
    return ok;
}

std::string sha256(const std::string &d) {
    BCRYPT_ALG_HANDLE a = nullptr;
    BCRYPT_HASH_HANDLE h = nullptr;
    unsigned char o[32] = {0};
    std::string s;
    if (!BCryptOpenAlgorithmProvider(&a, BCRYPT_SHA256_ALGORITHM, nullptr, 0) && !BCryptCreateHash(a, &h, nullptr, 0, nullptr, 0, 0) &&
        !BCryptHashData(h, (PUCHAR)d.data(), (ULONG)d.size(), 0) && !BCryptFinishHash(h, o, 32, 0)) {
        char b[3];
        for (unsigned char x : o) { snprintf(b, 3, "%02x", x); s += b; }
    }
    if (h) BCryptDestroyHash(h);
    if (a) BCryptCloseAlgorithmProvider(a, 0);
    return s;
}

std::string jstr(plist_t dict, const char *key) {
    plist_t n = plist_dict_get_item(dict, key);
    const char *p = n && PLIST_IS_STRING(n) ? plist_get_string_ptr(n, nullptr) : nullptr;
    return p ? p : "";
}
bool newer(const std::string &a, const char *b) {
    int x[3] = {0}, y[3] = {0};
    if (sscanf(a.c_str(), "%d.%d.%d", x, x + 1, x + 2) < 1) return false;
    sscanf(b, "%d.%d.%d", y, y + 1, y + 2);
    for (int i = 0; i < 3; i++) if (x[i] != y[i]) return x[i] > y[i];
    return false;
}

void run(bool manual) {
    if (g_busy.exchange(true)) return;
    struct Done { ~Done() { g_busy = false; } } done;
    std::string body;
    if (!httpGet("https://api.github.com/repos/" APP_REPO "/releases/latest", body, 4u << 20)) {
        if (manual) toast("Die Update-Prüfung ist gerade nicht möglich", 4000);
        return;
    }
    plist_t root = nullptr;
    plist_from_json(body.c_str(), (uint32_t)body.size(), &root);
    if (!root || !PLIST_IS_DICT(root)) { if (root) plist_free(root); return; }
    std::string tag = jstr(root, "tag_name"), url, digest;
    if (!tag.empty() && tag[0] == 'v') tag.erase(0, 1);
    plist_t assets = plist_dict_get_item(root, "assets");
    for (uint32_t i = 0; assets && PLIST_IS_ARRAY(assets) && i < plist_array_get_size(assets); i++) {
        plist_t a = plist_array_get_item(assets, i);
        if (jstr(a, "name") == "Handyspiegel.exe") { url = jstr(a, "browser_download_url"); digest = jstr(a, "digest"); }
    }
    plist_free(root);
    if (!newer(tag, APP_VERSION)) { if (manual) toast("Handyspiegel ist aktuell (Version " APP_VERSION ")", 4000); return; }
    if (!manual && g_set.updateTried == tag) return;      // schuetzt vor einer Update-Schleife
    logf("Update %s gefunden", tag.c_str());
    if (url.rfind("https://github.com/" APP_REPO "/releases/download/", 0) != 0 || digest.rfind("sha256:", 0) != 0) {
        logf("Update ohne gültige Prüfsumme oder Adresse verworfen");
        return;
    }
    std::string bin;
    if (!httpGet(url, bin, 200u << 20)) return;
    if ("sha256:" + sha256(bin) != digest || bin.size() < 1000 || bin.compare(0, 2, "MZ")) { logf("Update: Prüfsumme falsch, verworfen"); return; }

    std::wstring exe = exePath(), neu = exe + L".neu", alt = exe + L".alt";
    FILE *f = _wfopen(neu.c_str(), L"wb");
    bool wrote = f && fwrite(bin.data(), 1, bin.size(), f) == bin.size();
    if (f && fclose(f)) wrote = false;
    if (!wrote) { DeleteFileW(neu.c_str()); logf("Update: Programmordner ist nicht beschreibbar"); return; }
    DeleteFileW(alt.c_str());
    if (!MoveFileExW(exe.c_str(), alt.c_str(), MOVEFILE_REPLACE_EXISTING)) { DeleteFileW(neu.c_str()); return; }
    if (!MoveFileExW(neu.c_str(), exe.c_str(), MOVEFILE_REPLACE_EXISTING)) { MoveFileExW(alt.c_str(), exe.c_str(), 0); return; }
    g_set.updateTried = tag;
    g_set.save();
    logf("Update %s installiert", tag.c_str());
    Phase p = uiGet().phase;
    uiChange([&](UiState &u) { u.updateReady = tag; });
    if (p == Phase::Idle || p == Phase::Error) PostMessageW(g_hwnd, WM_APP_RESTART, 0, 0);
}
}  // namespace

namespace update {
void start() {
    std::thread([] {
        Sleep(3000);
        for (;;) {
            if (g_set.autoUpdate) run(false);
            Sleep(6 * 3600 * 1000);
        }
    }).detach();
}
void checkNow() { std::thread([] { run(true); }).detach(); }
void cleanup() { DeleteFileW((exePath() + L".alt").c_str()); }
}
