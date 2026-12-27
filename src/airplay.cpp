// Verbindet den AirPlay-Kern (core/, aus UxPlay) mit Video, Audio und Oberflaeche.
#include "app.h"
#include <algorithm>
#include <condition_variable>
#include <cstdio>
#include <cstring>
#include <thread>
extern "C" {
#include "raop.h"
#include "dnssd.h"
#include "logger.h"
#include "mdnsd/mdnsd.h"
}

namespace {
raop_t *g_raop;
dnssd_t *g_dnssd;
std::thread g_thread;
std::mutex g_m;
std::condition_variable g_cv;
bool g_quit, g_restart, g_resetHttpd, g_drop;
std::atomic<int> g_conns{0};
std::atomic<uint64_t> g_lastFeedback{0};
std::atomic<uint64_t> g_pinUntil{0};
std::atomic<bool> g_videoOn{false};
uint32_t g_ip;
std::vector<std::string> g_keys;

std::wstring keysPath() { return dataDir() + L"\\geraete.txt"; }

void post(bool &flag) {
    { std::lock_guard<std::mutex> l(g_m); flag = true; }
    g_cv.notify_one();
}
Phase g_base = Phase::Starting;                // Zustand ohne Verbindung: Starting, Idle oder Error
void base(Phase p) {
    g_base = p;
    if (!android::active()) uiChange([&](UiState &u) { u.phase = p; });
}
void goIdle() {
    g_videoOn = false;
    if (android::active()) return;             // Bild und Ton gehoeren gerade dem Android-Geraet
    audio::stop();
    video::closeStream();
    uiChange([](UiState &u) {
        u.phase = g_base;
        u.client.clear();              // ein angezeigter Code bleibt stehen, bis er ablaeuft
        u.paused = false;
    });
}

extern "C" {
void cbConnInit(void *) { g_conns++; }
void cbConnDestroy(void *) {
    if (--g_conns <= 0) {
        g_conns = 0;
        g_lastFeedback = 0;
        goIdle();
    }
}
void cbFeedback(void *) { g_lastFeedback = nowMs(); }
void cbConnReset(void *, int reason) {
    logf("Verbindung verloren (Grund %d)", reason);
    toast("Verbindung zum iPhone verloren", 4000);
    post(g_resetHttpd);
}
void cbVideoReset(void *, reset_type_t type) {
    logf("Video-Reset, Typ %d", (int)type);
    g_videoOn = false;
    if (android::active()) return;
    video::closeStream();
    if (type == RESET_TYPE_NOHOLD) return;    // neues Geraet uebernimmt
    uiChange([](UiState &u) { u.phase = g_base; u.paused = false; });
    post(g_drop);
}
int cbVideoSize(void *, video_codec_t codec, unsigned short ws, unsigned short hs, unsigned short,
                unsigned short, unsigned short w, unsigned short h) {
    logf("Videostrom: %s, Quelle %ux%u, Bild %ux%u", codec == VIDEO_CODEC_H265 ? "HEVC" : "H.264", ws, hs, w, h);
    if (android::active()) return -1;
    if (!g_videoOn.exchange(true)) {
        if (!video::openDecoder(codec == VIDEO_CODEC_H265)) return -1;
        uiChange([](UiState &u) { u.phase = Phase::Mirroring; u.pin.clear(); u.paused = false; });
    }
    return 0;
}
void cbVideo(void *, raop_ntp_t *, video_decode_struct *d) {
    if (g_videoOn && d->data_len > 4 && d->data[0] == 0) video::push(d->data, d->data_len);
}
void cbVideoPause(void *) { uiChange([](UiState &u) { u.paused = true; }); }
void cbVideoResume(void *) { uiChange([](UiState &u) { u.paused = false; }); }
void cbVideoFlush(void *) {}
void cbAudio(void *, raop_ntp_t *, audio_decode_struct *d) { if (!android::active()) audio::push(d->data, d->data_len); }
void cbAudioFlush(void *) { if (!android::active()) audio::flush(); }
void cbAudioFormat(void *, unsigned char *ct, unsigned short *spf, bool *screen, bool *, uint64_t *) {
    logf("Tonstrom: Typ %d, %d Samples/Paket", *ct, *spf);
    if (android::active()) return;
    audio::open(*ct);
    if (!g_videoOn && !*screen)
        uiChange([](UiState &u) { if (u.phase != Phase::Mirroring) u.phase = Phase::Audio; u.pin.clear(); });
}
void cbVolume(void *, float v) { audio::setVolumeDb(v); }
double cbClientVolume(void *) { return audio::volumeDb(); }
void cbRequest(void *, char *, char *model, char *name, bool *admit) {
    logf("Verbindung von \"%s\" (%s)", name ? name : "?", model ? model : "?");
    *admit = true;
    std::string n = name ? name : "iPhone";
    if (android::active()) { android::disconnect(); android::waitIdle(3000); }   // das zuletzt gewaehlte Geraet gewinnt
    g_lastFeedback = nowMs();
    uiChange([&](UiState &u) {
        u.client = n;
        u.pin.clear();
        u.panel = Panel::None;
        if (u.phase != Phase::Mirroring) u.phase = Phase::Connecting;
    });
}
void cbPin(void *, char *pin) {
    std::string p = pin;
    g_pinUntil = nowMs() + 90000;
    uiChange([&](UiState &u) { u.pin = p; });
    PostMessageW(g_hwnd, WM_APP_SHOW, 0, 0);
}
const char *cbPasswd(void *, int *len) {
    *len = g_set.requirePin ? -2 : 0;
    return nullptr;
}
void cbRegister(void *, const char *, const char *pk, const char *name) {
    if (!pk) return;
    std::lock_guard<std::mutex> l(g_m);
    if (std::find(g_keys.begin(), g_keys.end(), pk) != g_keys.end()) return;
    g_keys.push_back(pk);
    if (FILE *f = _wfopen(keysPath().c_str(), L"ab")) {
        std::string n = name ? name : "";
        n.erase(std::remove_if(n.begin(), n.end(), [](unsigned char c) { return c < 32; }), n.end());
        fprintf(f, "%s %s\n", pk, n.c_str());
        fclose(f);
    }
}
bool cbCheckRegister(void *, const char *pk) {
    std::lock_guard<std::mutex> l(g_m);
    return pk && std::find(g_keys.begin(), g_keys.end(), pk) != g_keys.end();
}
void cbLog(void *, int level, const char *msg) {
    if (level <= LOGGER_INFO || g_debug) logf("[airplay] %s", msg);
}
}

void loadKeys() {
    std::lock_guard<std::mutex> l(g_m);
    g_keys.clear();
    if (FILE *f = _wfopen(keysPath().c_str(), L"rb")) {
        char b[512];
        while (fgets(b, sizeof b, f)) {
            std::string s = b;
            s = s.substr(0, s.find_first_of(" \r\n"));
            if (!s.empty()) g_keys.push_back(s);
        }
        fclose(f);
    }
}

void serverStop() {
    if (g_dnssd) {
        dnssd_unregister_raop(g_dnssd);
        dnssd_unregister_airplay(g_dnssd);
    }
    if (g_raop) { raop_destroy(g_raop); g_raop = nullptr; }
    if (g_dnssd) { dnssd_destroy(g_dnssd); g_dnssd = nullptr; }
    g_conns = 0;
}
void fail(const std::string &msg) {
    logf("Fehler: %s", msg.c_str());
    serverStop();
    uiChange([&](UiState &u) { u.error = msg; });
    base(Phase::Error);
}

void serverStart() {
    g_ip = mdnsd_get_default_ipv4();
    if (!g_ip && !g_test) return fail("Kein Netzwerk gefunden. Verbinde den PC mit demselben Netz wie dein iPhone.");
    char mac[6];
    unsigned v[6] = {0};
    sscanf(g_set.mac.c_str(), "%x:%x:%x:%x:%x:%x", v, v + 1, v + 2, v + 3, v + 4, v + 5);
    for (int i = 0; i < 6; i++) mac[i] = (char)v[i];

    int err = 0;
    g_dnssd = dnssd_init(g_set.name.c_str(), (int)g_set.name.size(), mac, 6, g_set.requirePin ? 1 : 0, &err);
    if (!g_dnssd || err) return fail("Der AirPlay-Name ist ungültig. Ändere ihn unter Optionen.");
    dnssd_set_airplay_features(g_dnssd, 42, g_set.quality > 0);   // HEVC anbieten

    raop_callbacks_t cb;
    memset(&cb, 0, sizeof cb);
    cb.conn_init = cbConnInit;
    cb.conn_destroy = cbConnDestroy;
    cb.conn_feedback = cbFeedback;
    cb.conn_reset = cbConnReset;
    cb.video_reset = cbVideoReset;
    cb.video_set_codec_and_size = cbVideoSize;
    cb.video_process = cbVideo;
    cb.video_pause = cbVideoPause;
    cb.video_resume = cbVideoResume;
    cb.video_flush = cbVideoFlush;
    cb.audio_process = cbAudio;
    cb.audio_flush = cbAudioFlush;
    cb.audio_get_format = cbAudioFormat;
    cb.audio_set_volume = cbVolume;
    cb.audio_set_client_volume = cbClientVolume;
    cb.report_client_request = cbRequest;
    cb.display_pin = cbPin;
    cb.passwd = cbPasswd;
    cb.register_client = cbRegister;
    cb.check_register = cbCheckRegister;

    g_raop = raop_init(&cb);
    if (!g_raop) return fail("Der AirPlay-Dienst konnte nicht starten.");
    raop_set_log_callback(g_raop, cbLog, nullptr);
    raop_set_log_level(g_raop, g_debug ? LOGGER_DEBUG : LOGGER_INFO);
    std::string key = narrow(dataDir() + L"\\schluessel.pem");
    if (raop_init2(g_raop, 1, g_set.mac.c_str(), key.c_str())) return fail("Der Geräteschlüssel konnte nicht erstellt werden.");

    static const int RES[3][2] = {{1920, 1080}, {2560, 1440}, {3840, 2160}};
    raop_set_plist(g_raop, "width", RES[g_set.quality][0]);
    raop_set_plist(g_raop, "height", RES[g_set.quality][1]);
    raop_set_plist(g_raop, "refreshRate", 60);
    raop_set_plist(g_raop, "maxFPS", 60);
    if (g_set.requirePin) raop_set_plist(g_raop, "pin", 0);

    unsigned short tcp[2] = {0, 0}, udp[3] = {0, 0, 0}, port = 0;
    raop_set_tcp_ports(g_raop, tcp);
    raop_set_udp_ports(g_raop, udp);
    if (raop_start_httpd(g_raop, &port) < 0) return fail("Der Netzwerkport konnte nicht geöffnet werden.");
    raop_set_port(g_raop, port);
    raop_set_dnssd(g_raop, g_dnssd);
    int e1 = dnssd_register_raop(g_dnssd, port), e2 = dnssd_register_airplay(g_dnssd, port);
    if ((e1 || e2) && !g_test)
        return fail("Der PC kann sich nicht im Netzwerk ankündigen (UDP-Port 5353 ist belegt).");

    char ip[32];
    snprintf(ip, sizeof ip, "%u.%u.%u.%u", g_ip & 255, (g_ip >> 8) & 255, (g_ip >> 16) & 255, g_ip >> 24);
    logf("Bereit als \"%s\" auf %s, Port %u, Qualität %d, PIN %d", g_set.name.c_str(), ip, port, g_set.quality, g_set.requirePin);
    std::string s = ip;
    uiChange([&](UiState &u) { u.ip = s; u.error.clear(); });
    base(Phase::Idle);
}

void loop() {
    serverStart();
    uint64_t lastIpCheck = nowMs();
    for (;;) {
        bool restart, reset, drop;
        {
            std::unique_lock<std::mutex> l(g_m);
            g_cv.wait_for(l, std::chrono::seconds(1), [] { return g_quit || g_restart || g_resetHttpd || g_drop; });
            if (g_quit) break;
            restart = g_restart; reset = g_resetHttpd; drop = g_drop;
            g_restart = g_resetHttpd = g_drop = false;
        }
        if (g_pinUntil && nowMs() > g_pinUntil) {
            g_pinUntil = 0;
            uiChange([](UiState &u) { u.pin.clear(); });
        }
        // Das iPhone meldet sich alle 2 s; bleibt das aus, ist die Verbindung tot.
        uint64_t fb = g_lastFeedback;
        if (g_conns > 0 && fb && nowMs() - fb > 15000) {
            logf("Kein Lebenszeichen seit 15 s, Verbindung wird getrennt");
            reset = true;
        }
        if (nowMs() - lastIpCheck > 3000) {
            lastIpCheck = nowMs();
            uint32_t ip = mdnsd_get_default_ipv4();
            if (ip && ip != g_ip) { logf("Netzwerkadresse geändert, Neustart des Dienstes"); restart = true; }
        }
        if (restart) {
            serverStop();
            goIdle();
            uiChange([](UiState &u) { u.pin.clear(); });
            serverStart();
        } else if (reset && g_raop) {
            unsigned short port = raop_get_port(g_raop);
            raop_stop_httpd(g_raop);
            g_conns = 0;
            g_lastFeedback = 0;
            goIdle();
            if (raop_start_httpd(g_raop, &port) < 0) { serverStop(); serverStart(); }
            else raop_set_port(g_raop, port);
        } else if (drop && g_raop) {
            raop_remove_known_connections(g_raop);
        }
    }
    serverStop();
}
}  // namespace

namespace airplay {
void start() {
    loadKeys();
    g_thread = std::thread(loop);
}
void stop() {
    if (!g_thread.joinable()) return;
    post(g_quit);
    g_thread.join();
}
void showState() { goIdle(); }
void restart() { post(g_restart); }
void disconnect() { post(g_resetHttpd); }
void forgetDevices() {
    { std::lock_guard<std::mutex> l(g_m); g_keys.clear(); }
    DeleteFileW(keysPath().c_str());
}
}
