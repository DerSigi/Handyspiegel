// Handyspiegel – gemeinsame Deklarationen
#pragma once
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <winsock2.h>
#include <windows.h>
#include <shellapi.h>
#include <atomic>
#include <cstdint>
#include <mutex>
#include <string>
#include <vector>

#define APP_NAME  L"Handyspiegel"
#define APP_REPO  "DerSigi/Handyspiegel"

// ---- Hilfen (util.cpp) ----
std::wstring widen(const std::string &s);
std::string narrow(const std::wstring &s);
std::wstring dataDir();                       // %APPDATA%\Handyspiegel
std::wstring exePath();
void logOpen(bool debug);
void logf(const char *fmt, ...) __attribute__((format(gnu_printf, 1, 2)));
extern bool g_debug;                          // --debug: ausfuehrliches Protokoll
extern bool g_test;                           // --test: keine Firewall-/Update-Dialoge
uint64_t nowMs();

// ---- Einstellungen (util.cpp) ----
struct Settings {
    std::string name;                         // Name im iPhone
    std::string mac;                          // stabile, zufaellige Geraetekennung
    std::string updateTried;                  // zuletzt installierte Update-Version
    int quality = 0;                          // 0 = 1080p, 1 = 1440p, 2 = 4K
    bool topmost = false;
    bool muted = false;
    bool tray = true;                         // Schliessen = in den Infobereich
    bool background = false;                  // Dauerbetrieb wurde schon eingerichtet
    bool trayHint = false;                    // Hinweis "laeuft weiter" schon gezeigt
    bool share = true;                        // Dateien und Zwischenablage
    std::string shareKey;                     // geheimer Teil der Adresse
    int sharePort = 0;
    std::string androidKnown;                 // gekoppelte Android-Geraete, mit ; getrennt
    bool requirePin = false;
    bool autoUpdate = true;
    bool hwDecode = true;
    bool firewallAsked = false;
    void load();
    void save() const;
};
extern Settings g_set;
bool autostartEnabled();
void setAutostart(bool on);

// ---- Zustand fuer die Oberflaeche (main.cpp) ----
enum class Phase { Starting, Idle, Connecting, Mirroring, Audio, Error };
enum class Panel { None, Share, Android };
struct AndroidDevice {
    std::string serial, name, state;          // state: device, unauthorized, offline
    bool wifi = false;
};
struct UiState {
    Phase phase = Phase::Starting;
    std::string client;                       // z. B. "Kais iPhone"
    std::string pin;                          // gesetzt = Code anzeigen
    std::string ip;
    std::string error;
    std::string updateReady;                  // Version, die nach Neustart aktiv ist
    bool paused = false;
    Panel panel = Panel::None;                // Seite mit QR-Code statt der Startansicht
    std::vector<AndroidDevice> android;
    std::string androidStatus;
    std::string toast;
    uint64_t toastUntil = 0;
};
UiState uiGet();
template <class F> void uiChange(F f);        // aendert unter Sperre und zeichnet neu
extern std::mutex g_uiMutex;
extern UiState g_ui;
void uiNotify();
template <class F> void uiChange(F f) {
    { std::lock_guard<std::mutex> l(g_uiMutex); f(g_ui); }
    uiNotify();
}
void toast(const std::string &text, int ms = 2500);

enum {
    WM_APP_STATE = WM_APP + 1,
    WM_APP_VIDEOSIZE,                         // wParam = Breite, lParam = Hoehe
    WM_APP_TRAY,
    WM_APP_SHOW,
    WM_APP_RESTART,
    WM_APP_RUN,                               // lParam = std::function<void()>*, synchron
    WM_APP_RECEIVED,
};
extern HWND g_hwnd;

// ---- Video (video.cpp) ----
namespace video {
void start(HWND hwnd);
void stop();
void resized();
void redraw();
bool openDecoder(bool hevc);
void push(const uint8_t *data, int len);
void closeStream();
int hit(POINT p, RECT *r = nullptr);         // Befehl der Schaltflaeche unter dem Punkt (Pixel) oder 0
}

// ---- Audio (audio.cpp) ----
namespace audio {
void open(int ct);
void push(const uint8_t *data, int len);
void openPcm(int rate);                       // unkomprimierter Ton (Android)
void pushPcm(const int16_t *stereo, int frames);
void flush();
void stop();
void shutdown();
void setVolumeDb(float db);
double volumeDb();
}

// ---- AirPlay (airplay.cpp) ----
namespace airplay {
void start();
void stop();
void restart();                               // nach geaenderten Einstellungen
void disconnect();
void forgetDevices();
void showState();                             // eigenen Zustand anzeigen, wenn Android fertig ist
}

// ---- Android (android.cpp) ----
namespace android {
void panel(bool open);                        // Suche und Kopplung, solange die Seite offen ist
void mirror(const AndroidDevice &dev);
void mirrorSerial(const std::string &serial);
void disconnect();
bool waitIdle(int ms);
bool active();
void newCode();
std::string qr();
void stop();
}

// ---- Dateien und Zwischenablage (austausch.cpp) ----
namespace austausch {
void start();
void stop();
std::string address();
std::wstring folder();
void newKey();
int offer(HDROP drop);                        // Dateien fuers iPhone bereitlegen
std::string summary(std::wstring &select);    // Text fuer die Empfangsmeldung
}

// ---- Firewall / Update ----
enum class Fw { Ok, Missing, Unknown };
Fw firewallState();
bool firewallRequest(HWND owner);             // fragt per UAC nach
int firewallApplyElevated();
namespace update {
void start();
void checkNow();
void cleanup();
}
