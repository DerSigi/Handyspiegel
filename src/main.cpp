// Fenster, Menue, Infobereich
#include "app.h"
#include "resource.h"
#include <commctrl.h>
#include <dwmapi.h>
#include <shellapi.h>
#include <windowsx.h>
#include <algorithm>
#include <functional>

HWND g_hwnd;
std::mutex g_uiMutex;
UiState g_ui;

static HINSTANCE g_inst;
static UINT g_taskbarMsg;
static bool g_fullscreen, g_reallyQuit, g_trayAdded, g_cursorHidden;
static WINDOWPLACEMENT g_beforeFull = {sizeof(WINDOWPLACEMENT)};
static RECT g_idleRect;
static bool g_haveIdleRect;
static int g_vw, g_vh;
static Phase g_lastPhase = Phase::Starting;
static uint64_t g_lastMouse;
static std::wstring g_balloonFile;           // Ziel beim Klick auf die Meldung
static POINT g_lastPos;

UiState uiGet() { std::lock_guard<std::mutex> l(g_uiMutex); return g_ui; }
void uiNotify() {
    video::redraw();
    if (g_hwnd) PostMessageW(g_hwnd, WM_APP_STATE, 0, 0);
}
void toast(const std::string &t, int ms) {
    uiChange([&](UiState &u) { u.toast = t; u.toastUntil = nowMs() + ms; });
}

static int dpi(int v) { return MulDiv(v, GetDpiForWindow(g_hwnd), 96); }

static void setTopmost(bool on) { SetWindowPos(g_hwnd, on ? HWND_TOPMOST : HWND_NOTOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); }

static void fitToVideo(int w, int h);
static void setFullscreen(bool on) {
    if (on == g_fullscreen) return;
    g_fullscreen = on;
    LONG_PTR st = GetWindowLongPtrW(g_hwnd, GWL_STYLE);
    if (on) {
        GetWindowPlacement(g_hwnd, &g_beforeFull);
        MONITORINFO mi = {sizeof mi};
        GetMonitorInfoW(MonitorFromWindow(g_hwnd, MONITOR_DEFAULTTONEAREST), &mi);
        SetWindowLongPtrW(g_hwnd, GWL_STYLE, st & ~WS_OVERLAPPEDWINDOW);
        SetWindowPos(g_hwnd, HWND_TOP, mi.rcMonitor.left, mi.rcMonitor.top, mi.rcMonitor.right - mi.rcMonitor.left,
                     mi.rcMonitor.bottom - mi.rcMonitor.top, SWP_FRAMECHANGED | SWP_NOOWNERZORDER);
    } else {
        SetWindowLongPtrW(g_hwnd, GWL_STYLE, st | WS_OVERLAPPEDWINDOW);
        SetWindowPlacement(g_hwnd, &g_beforeFull);
        SetWindowPos(g_hwnd, nullptr, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED);
        setTopmost(g_set.topmost);
        if (g_vw) fitToVideo(g_vw, g_vh);     // falls inzwischen gedreht wurde
        if (g_cursorHidden) { ShowCursor(TRUE); g_cursorHidden = false; }
    }
}

// Fenster auf das Seitenverhaeltnis des iPhones bringen; beim Drehen bleibt die lange Seite gleich.
static void fitToVideo(int w, int h) {
    bool first = !g_vw;
    int oldLong = 0;
    RECT c;
    GetClientRect(g_hwnd, &c);
    if (!first) oldLong = std::max(c.right, c.bottom);
    g_vw = w; g_vh = h;
    if (g_fullscreen || IsZoomed(g_hwnd) || IsIconic(g_hwnd)) return;
    RECT r;
    GetWindowRect(g_hwnd, &r);
    if (first) { g_idleRect = r; g_haveIdleRect = true; }
    int fw = (r.right - r.left) - c.right, fh = (r.bottom - r.top) - c.bottom;
    MONITORINFO mi = {sizeof mi};
    GetMonitorInfoW(MonitorFromWindow(g_hwnd, MONITOR_DEFAULTTONEAREST), &mi);
    int mw = mi.rcWork.right - mi.rcWork.left, mh = mi.rcWork.bottom - mi.rcWork.top;
    double k = std::min((mw * 0.9 - fw) / w, (mh * 0.9 - fh) / h);
    if (oldLong) k = std::min(k, (double)oldLong / std::max(w, h));
    int nw = (int)(w * k + 0.5) + fw, nh = (int)(h * k + 0.5) + fh;
    int x = (r.left + r.right - nw) / 2, y = (r.top + r.bottom - nh) / 2;
    x = std::clamp(x, (int)mi.rcWork.left, std::max((int)mi.rcWork.left, (int)mi.rcWork.right - nw));
    y = std::clamp(y, (int)mi.rcWork.top, std::max((int)mi.rcWork.top, (int)mi.rcWork.bottom - nh));
    SetWindowPos(g_hwnd, nullptr, x, y, nw, nh, SWP_NOZORDER | SWP_NOACTIVATE);
}

static void showWindow() {
    ShowWindow(g_hwnd, IsIconic(g_hwnd) ? SW_RESTORE : SW_SHOW);
    SetForegroundWindow(g_hwnd);
    video::redraw();
}

static void trayUpdate(bool remove = false) {
    NOTIFYICONDATAW n = {};
    n.cbSize = sizeof n;
    n.hWnd = g_hwnd;
    n.uID = 1;
    if (remove) { Shell_NotifyIconW(NIM_DELETE, &n); g_trayAdded = false; return; }
    n.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    n.uCallbackMessage = WM_APP_TRAY;
    n.hIcon = (HICON)LoadImageW(g_inst, MAKEINTRESOURCEW(IDI_APP), IMAGE_ICON, GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON), LR_SHARED);
    UiState u = uiGet();
    std::wstring tip = u.phase == Phase::Mirroring ? L"Handyspiegel – " + widen(u.client) : u.phase == Phase::Error ? L"Handyspiegel – nicht bereit" : L"Handyspiegel – bereit";
    wcsncpy(n.szTip, tip.c_str(), 127);
    Shell_NotifyIconW(g_trayAdded ? NIM_MODIFY : NIM_ADD, &n);
    g_trayAdded = true;
}

static void balloon(const std::string &title, const std::string &text, const std::wstring &file) {
    NOTIFYICONDATAW n = {};
    n.cbSize = sizeof n;
    n.hWnd = g_hwnd;
    n.uID = 1;
    n.uFlags = NIF_INFO;
    n.dwInfoFlags = NIIF_USER | NIIF_LARGE_ICON;
    n.hBalloonIcon = LoadIconW(g_inst, MAKEINTRESOURCEW(IDI_APP));
    wcsncpy(n.szInfoTitle, widen(title).c_str(), 63);
    wcsncpy(n.szInfo, widen(text).c_str(), 255);
    g_balloonFile = file;
    Shell_NotifyIconW(NIM_MODIFY, &n);
}
static void openFolder(const std::wstring &select) {
    if (select.empty() || GetFileAttributesW(select.c_str()) == INVALID_FILE_ATTRIBUTES)
        ShellExecuteW(g_hwnd, L"open", austausch::folder().c_str(), nullptr, nullptr, SW_SHOWNORMAL);
    else ShellExecuteW(g_hwnd, L"open", L"explorer.exe", (L"/select,\"" + select + L"\"").c_str(), nullptr, SW_SHOWNORMAL);
}

static void onState() {
    UiState u = uiGet();
    if (u.panel != Panel::Android) android::panel(false);
    if (u.phase != g_lastPhase) {
        Phase old = g_lastPhase;
        g_lastPhase = u.phase;
        SetThreadExecutionState(u.phase == Phase::Mirroring ? ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED : ES_CONTINUOUS);
        if (u.phase == Phase::Mirroring) {
            if (!IsWindowVisible(g_hwnd) || IsIconic(g_hwnd)) showWindow();
            toast("Rechtsklick: Optionen · Doppelklick: Vollbild", 4000);
        } else if (old == Phase::Mirroring) {
            setFullscreen(false);
            g_vw = g_vh = 0;
            if (g_haveIdleRect && !IsZoomed(g_hwnd))
                SetWindowPos(g_hwnd, nullptr, g_idleRect.left, g_idleRect.top, g_idleRect.right - g_idleRect.left,
                             g_idleRect.bottom - g_idleRect.top, SWP_NOZORDER | SWP_NOACTIVATE);
            g_haveIdleRect = false;
        }
        std::wstring title = APP_NAME;
        if (u.phase == Phase::Mirroring && !u.client.empty()) title = widen(u.client) + L" – " + APP_NAME;
        SetWindowTextW(g_hwnd, title.c_str());
        trayUpdate();
    }
}

static INT_PTR CALLBACK nameDlg(HWND d, UINT m, WPARAM w, LPARAM) {
    if (m == WM_INITDIALOG) {
        SetDlgItemTextW(d, IDC_NAME, widen(g_set.name).c_str());
        SendDlgItemMessageW(d, IDC_NAME, EM_LIMITTEXT, 40, 0);
        return TRUE;
    }
    if (m == WM_COMMAND && LOWORD(w) == IDOK) {
        wchar_t b[64];
        GetDlgItemTextW(d, IDC_NAME, b, 64);
        std::string n = narrow(b);
        while (!n.empty() && n.front() == ' ') n.erase(0, 1);
        while (!n.empty() && n.back() == ' ') n.pop_back();
        for (char &c : n) if (c == '.') c = ' ';          // Punkte trennen mDNS-Namen
        if (n.empty()) return TRUE;
        while (n.size() > 48) { while ((n.back() & 0xC0) == 0x80) n.pop_back(); n.pop_back(); }
        if (n != g_set.name) { g_set.name = n; g_set.save(); airplay::restart(); }
        EndDialog(d, 1);
        return TRUE;
    }
    if (m == WM_COMMAND && LOWORD(w) == IDCANCEL) { EndDialog(d, 0); return TRUE; }
    return FALSE;
}

static void askFirewall(bool manual) {
    if (g_test) return;
    Fw f = firewallState();
    logf("Firewall-Freigabe: %s", f == Fw::Ok ? "vorhanden" : f == Fw::Missing ? "fehlt" : "unbekannt");
    if (!manual && (f != Fw::Missing || g_set.firewallAsked)) return;
    TASKDIALOG_BUTTON b[] = {{100, L"Freigeben"}};
    TASKDIALOGCONFIG c = {};
    c.cbSize = sizeof c;
    c.hwndParent = g_hwnd;
    c.dwFlags = TDF_ALLOW_DIALOG_CANCELLATION | TDF_POSITION_RELATIVE_TO_WINDOW;
    c.pszWindowTitle = APP_NAME;
    c.pszMainIcon = TD_SHIELD_ICON;
    c.pszMainInstruction = L"Zugriff durch die Firewall erlauben";
    c.pszContent = L"Dein iPhone findet den PC erst, wenn die Windows-Firewall Handyspiegel durchlässt. "
                   L"Die Freigabe gilt nur für Geräte in deinem lokalen Netz.";
    c.dwCommonButtons = TDCBF_CANCEL_BUTTON;
    c.pButtons = b;
    c.cButtons = 1;
    c.nDefaultButton = 100;
    int res = 0;
    if (FAILED(TaskDialogIndirect(&c, &res, nullptr, nullptr))) return;
    g_set.firewallAsked = true;
    g_set.save();
    if (res == 100) toast(firewallRequest(g_hwnd) ? "Firewall-Freigabe eingerichtet" : "Firewall-Freigabe nicht eingerichtet", 4000);
}

static void restartApp() {
    std::wstring exe = exePath(), cmd = L"\"" + exe + L"\" --neustart" + (IsWindowVisible(g_hwnd) ? L"" : L" --tray");
    STARTUPINFOW si = {};
    si.cb = sizeof si;
    PROCESS_INFORMATION pi;
    if (CreateProcessW(exe.c_str(), &cmd[0], nullptr, nullptr, FALSE, 0, nullptr, nullptr, &si, &pi)) {
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
        g_reallyQuit = true;
        DestroyWindow(g_hwnd);
    }
}

static void menu(POINT p, bool tray) {
    UiState u = uiGet();
    bool active = u.phase == Phase::Mirroring || u.phase == Phase::Audio || u.phase == Phase::Connecting;
    HMENU m = CreatePopupMenu(), q = CreatePopupMenu(), s = CreatePopupMenu();
    auto add = [](HMENU h, UINT id, const std::wstring &t, bool chk = false, bool off = false) {
        AppendMenuW(h, MF_STRING | (chk ? MF_CHECKED : 0) | (off ? MF_GRAYED : 0), id, t.c_str());
    };
    auto sep = [](HMENU h) { AppendMenuW(h, MF_SEPARATOR, 0, nullptr); };
    if (tray) { add(m, IDM_SHOW, L"Fenster öffnen"); sep(m); }
    if (active) { add(m, IDM_DISCONNECT, L"Verbindung trennen"); sep(m); }
    add(m, IDM_ANDROID, L"Android-Handy spiegeln …");
    if (!tray) add(m, IDM_FULL, L"Vollbild\tF11", g_fullscreen);
    add(m, IDM_TOP, L"Immer im Vordergrund\tStrg+T", g_set.topmost);
    add(m, IDM_MUTE, L"Ton aus\tM", g_set.muted);
    sep(m);
    add(q, IDM_Q0, L"1080p (H.264, jedes iPhone)", g_set.quality == 0);
    add(q, IDM_Q0 + 1, L"1440p (HEVC, neuere iPhones)", g_set.quality == 1);
    add(q, IDM_Q0 + 2, L"4K (HEVC, neuere iPhones)", g_set.quality == 2);
    sep(q);
    add(q, IDM_HW, L"Grafikkarte zum Dekodieren nutzen", g_set.hwDecode);
    AppendMenuW(m, MF_POPUP, (UINT_PTR)q, L"Bildqualität");
    HMENU x = CreatePopupMenu();
    add(x, IDM_PAIR, L"Handy koppeln …", false, !g_set.share);
    add(x, IDM_FOLDER, L"Empfangene Dateien öffnen");
    sep(x);
    add(x, IDM_SHARE, L"Eingeschaltet", g_set.share);
    add(x, IDM_NEWKEY, L"Alle Kopplungen aufheben", false, !g_set.share);
    AppendMenuW(m, MF_POPUP, (UINT_PTR)x, L"Dateien und Zwischenablage");
    add(s, IDM_NAME, L"Name ändern …");
    add(s, IDM_PIN, L"Neue Geräte nur mit Code", g_set.requirePin);
    add(s, IDM_FORGET, L"Gekoppelte Geräte vergessen", false, !g_set.requirePin);
    sep(s);
    add(s, IDM_AUTOSTART, L"Mit Windows starten", autostartEnabled());
    add(s, IDM_TRAY, L"Beim Schließen im Infobereich weiterlaufen", g_set.tray);
    sep(s);
    add(s, IDM_FIREWALL, L"Firewall-Freigabe einrichten …");
    add(s, IDM_LOG, L"Protokoll öffnen");
    AppendMenuW(m, MF_POPUP, (UINT_PTR)s, L"Einstellungen");
    sep(m);
    add(m, IDM_AUTOUPD, L"Automatisch aktualisieren", g_set.autoUpdate);
    add(m, IDM_UPDATE, L"Nach Updates suchen");
    add(m, 0, L"Version " APP_VERSION_W, false, true);
    sep(m);
    add(m, IDM_QUIT, L"Beenden");
    SetForegroundWindow(g_hwnd);
    TrackPopupMenu(m, TPM_RIGHTBUTTON, p.x, p.y, 0, g_hwnd, nullptr);
    PostMessageW(g_hwnd, WM_NULL, 0, 0);
    DestroyMenu(m);
}

static void showPanel(Panel p) {
    uiChange([&](UiState &u) { u.panel = p; });
    android::panel(p == Panel::Android);
}

static void command(int id) {
    if (id >= IDM_DEVICE && id < IDM_DEVICE + 16) {
        UiState u = uiGet();
        if (id - IDM_DEVICE < (int)u.android.size()) android::mirror(u.android[id - IDM_DEVICE]);
        return;
    }
    switch (id) {
    case IDM_ANDROID:
        if (uiGet().phase == Phase::Mirroring) { toast("Beende zuerst die laufende Spiegelung", 4000); showWindow(); break; }
        showPanel(uiGet().panel == Panel::Android ? Panel::None : Panel::Android);
        showWindow();
        break;
    case IDM_SHOW: showWindow(); break;
    case IDM_DISCONNECT: if (android::active()) android::disconnect(); else airplay::disconnect(); break;
    case IDM_FULL: setFullscreen(!g_fullscreen); break;
    case IDM_TOP:
        g_set.topmost = !g_set.topmost;
        g_set.save();
        setTopmost(g_set.topmost);
        toast(g_set.topmost ? "Bleibt im Vordergrund" : "Nicht mehr im Vordergrund");
        break;
    case IDM_MUTE:
        g_set.muted = !g_set.muted;
        g_set.save();
        toast(g_set.muted ? "Ton aus" : "Ton an");
        break;
    case IDM_Q0: case IDM_Q0 + 1: case IDM_Q0 + 2:
        if (g_set.quality != id - IDM_Q0) {
            g_set.quality = id - IDM_Q0;
            g_set.save();
            bool live = uiGet().phase == Phase::Mirroring;
            android::disconnect();
            airplay::restart();
            toast(live ? "Qualität geändert – bitte neu verbinden" : "Qualität geändert", 4000);
        }
        break;
    case IDM_HW: g_set.hwDecode = !g_set.hwDecode; g_set.save(); toast("Gilt ab der nächsten Verbindung"); break;
    case IDM_PAIR:
        if (id == IDM_PAIR && uiGet().phase == Phase::Mirroring) { toast("Beende zuerst die laufende Spiegelung", 4000); showWindow(); break; }
        showPanel(uiGet().panel == Panel::Share ? Panel::None : Panel::Share);
        showWindow();
        break;
    case IDM_FOLDER: openFolder(L""); break;
    case IDM_SHARE:
        g_set.share = !g_set.share;
        g_set.save();
        showPanel(Panel::None);
        toast(g_set.share ? "Dateien und Zwischenablage eingeschaltet" : "Dateien und Zwischenablage ausgeschaltet", 3000);
        break;
    case IDM_NEWKEY: austausch::newKey(); toast("Kopplungen aufgehoben. Koppel dein Handy neu.", 4000); break;
    case IDM_NAME: DialogBoxW(g_inst, MAKEINTRESOURCEW(IDD_NAME), g_hwnd, nameDlg); break;
    case IDM_PIN:
        g_set.requirePin = !g_set.requirePin;
        g_set.save();
        airplay::restart();
        toast(g_set.requirePin ? "Neue Geräte brauchen jetzt einen Code" : "Code-Abfrage aus", 4000);
        break;
    case IDM_FORGET: airplay::forgetDevices(); airplay::restart(); toast("Gekoppelte Geräte vergessen"); break;
    case IDM_AUTOSTART: setAutostart(!autostartEnabled()); break;
    case IDM_TRAY: g_set.tray = !g_set.tray; g_set.save(); break;
    case IDM_FIREWALL: askFirewall(true); break;
    case IDM_LOG: ShellExecuteW(g_hwnd, L"open", (dataDir() + L"\\protokoll.txt").c_str(), nullptr, nullptr, SW_SHOWNORMAL); break;
    case IDM_AUTOUPD: g_set.autoUpdate = !g_set.autoUpdate; g_set.save(); break;
    case IDM_UPDATE: toast("Suche nach Updates …"); update::checkNow(); break;
    case IDM_QUIT: g_reallyQuit = true; DestroyWindow(g_hwnd); break;
    }
}

static LRESULT CALLBACK proc(HWND h, UINT m, WPARAM w, LPARAM l) {
    if (m == g_taskbarMsg && m) { g_trayAdded = false; trayUpdate(); return 0; }
    switch (m) {
    case WM_APP_STATE: onState(); return 0;
    case WM_APP_VIDEOSIZE:
        if (uiGet().phase == Phase::Mirroring) { onState(); fitToVideo((int)w, (int)l); }
        return 0;
    case WM_APP_SHOW: showWindow(); return 0;
    case WM_APP_RUN: (*(std::function<void()> *)l)(); return 0;
    case WM_APP_RECEIVED: SetTimer(h, 2, 1500, nullptr); return 0;   // mehrere Dateien zu einer Meldung buendeln
    case WM_DROPFILES: {
        int n = g_set.share ? austausch::offer((HDROP)w) : 0;
        DragFinish((HDROP)w);
        if (n) toast((n == 1 ? std::string("1 Datei liegt") : std::to_string(n) + " Dateien liegen") + " bereit. Starte auf dem iPhone „Vom PC“.", 6000);
        else toast(g_set.share ? "Ordner lassen sich nicht übertragen, nur Dateien" : "Dateien und Zwischenablage sind ausgeschaltet", 4000);
        return 0;
    }
    case WM_APP_RESTART: restartApp(); return 0;
    case WM_APP_TRAY:
        if (l == WM_LBUTTONUP) showWindow();
        if (l == NIN_BALLOONUSERCLICK && !g_balloonFile.empty()) openFolder(g_balloonFile);
        if (l == WM_RBUTTONUP) { POINT p; GetCursorPos(&p); menu(p, true); }
        return 0;
    case WM_SIZE: {
        static bool wasMax;
        if (w == SIZE_MINIMIZED) return 0;
        video::resized();
        if (w == SIZE_RESTORED && wasMax && g_vw && !g_fullscreen) PostMessageW(h, WM_APP_VIDEOSIZE, g_vw, g_vh);
        wasMax = w == SIZE_MAXIMIZED;
        return 0;
    }
    case WM_DPICHANGED: {
        RECT *r = (RECT *)l;
        SetWindowPos(h, nullptr, r->left, r->top, r->right - r->left, r->bottom - r->top, SWP_NOZORDER | SWP_NOACTIVATE);
        video::resized();
        return 0;
    }
    case WM_PAINT: ValidateRect(h, nullptr); video::redraw(); return 0;
    case WM_ERASEBKGND: return 1;
    case WM_GETMINMAXINFO: {
        MINMAXINFO *mm = (MINMAXINFO *)l;
        mm->ptMinTrackSize = {g_vw ? 160 : dpi(420), g_vw ? 160 : dpi(380)};
        return 0;
    }
    case WM_SIZING: {                         // Seitenverhaeltnis halten
        if (!g_vw) break;
        RECT *r = (RECT *)l, wr, cr;
        GetWindowRect(h, &wr);
        GetClientRect(h, &cr);
        int fw = (wr.right - wr.left) - cr.right, fh = (wr.bottom - wr.top) - cr.bottom;
        int cw = r->right - r->left - fw, ch = r->bottom - r->top - fh;
        if (w == WMSZ_TOP || w == WMSZ_BOTTOM) cw = MulDiv(ch, g_vw, g_vh);
        else ch = MulDiv(cw, g_vh, g_vw);
        r->right = r->left + cw + fw;
        if (w == WMSZ_TOP || w == WMSZ_TOPLEFT || w == WMSZ_TOPRIGHT) r->top = r->bottom - ch - fh;
        else r->bottom = r->top + ch + fh;
        return TRUE;
    }
    case WM_SETCURSOR:
        if (LOWORD(l) == HTCLIENT) {
            POINT p;
            GetCursorPos(&p);
            ScreenToClient(h, &p);
            SetCursor(LoadCursorW(nullptr, video::hit(p) ? IDC_HAND : IDC_ARROW));
            return TRUE;
        }
        break;
    case WM_MOUSEMOVE: {
        POINT p = {GET_X_LPARAM(l), GET_Y_LPARAM(l)};
        if (p.x != g_lastPos.x || p.y != g_lastPos.y) {
            g_lastPos = p;
            g_lastMouse = nowMs();
            if (g_cursorHidden) { ShowCursor(TRUE); g_cursorHidden = false; }
        }
        return 0;
    }
    case WM_TIMER:
        if (w == 2) {
            KillTimer(h, 2);
            std::wstring f;
            std::string t = austausch::summary(f);
            if (uiGet().phase == Phase::Mirroring) toast(f.empty() ? "Text vom iPhone kopiert" : "Datei vom iPhone empfangen", 3000);
            if (!t.empty()) balloon("Vom iPhone", t, f);
            return 0;
        }
        if (g_fullscreen && !g_cursorHidden && nowMs() - g_lastMouse > 2500 && GetForegroundWindow() == h) { ShowCursor(FALSE); g_cursorHidden = true; }
        return 0;
    case WM_LBUTTONDOWN: {
        POINT p = {GET_X_LPARAM(l), GET_Y_LPARAM(l)};
        RECT a;
        int id = video::hit(p, &a);
        if (id == IDM_OPTIONS) { POINT q = {a.left, a.bottom + dpi(4)}; ClientToScreen(h, &q); menu(q, false); }
        else if (id == IDM_RESTART) restartApp();
        else if (id) command(id);
        else if (g_vw && !g_fullscreen) {     // Bild als Griff zum Verschieben; Doppelklick selbst erkennen
            static uint64_t last;
            uint64_t n = nowMs();
            if (n - last < GetDoubleClickTime()) { last = 0; setFullscreen(true); return 0; }
            last = n;
            ReleaseCapture();
            SendMessageW(h, WM_NCLBUTTONDOWN, HTCAPTION, 0);
        }
        return 0;
    }
    case WM_LBUTTONDBLCLK: if (g_fullscreen) setFullscreen(false); else return proc(h, WM_LBUTTONDOWN, w, l); return 0;
    case WM_CONTEXTMENU: {
        POINT p = {GET_X_LPARAM(l), GET_Y_LPARAM(l)};
        if (p.x == -1 && p.y == -1) { p = {dpi(24), dpi(24)}; ClientToScreen(h, &p); }
        else { RECT c; GetClientRect(h, &c); POINT q = p; ScreenToClient(h, &q); if (!PtInRect(&c, q)) break; }
        menu(p, false);
        return 0;
    }
    case WM_KEYDOWN:
        if (w == VK_F11) command(IDM_FULL);
        else if (w == VK_ESCAPE && g_fullscreen) setFullscreen(false);
        else if (w == 'M') command(IDM_MUTE);
        else if (w == 'T' && GetKeyState(VK_CONTROL) < 0) command(IDM_TOP);
        return 0;
    case WM_COMMAND: command(LOWORD(w)); return 0;
    case WM_POWERBROADCAST: if (w == PBT_APMRESUMEAUTOMATIC) airplay::restart(); return TRUE;
    case WM_CLOSE:
        if (g_set.tray && !g_reallyQuit && w != 1) {
            airplay::disconnect();
            android::disconnect();
            ShowWindow(h, SW_HIDE);
            showPanel(Panel::None);
            if (!g_set.trayHint) {
                g_set.trayHint = true;
                g_set.save();
                balloon("Handyspiegel läuft weiter", "Dein iPhone findet den PC jederzeit. Beenden: Rechtsklick auf das Symbol neben der Uhr.", L"");
            }
            return 0;
        }
        DestroyWindow(h);
        return 0;
    case WM_DESTROY: trayUpdate(true); PostQuitMessage(0); return 0;
    }
    return DefWindowProcW(h, m, w, l);
}

int WINAPI wWinMain(HINSTANCE inst, HINSTANCE, PWSTR cmd, int) {
    g_inst = inst;
    std::wstring args = cmd ? cmd : L"";
    auto has = [&](const wchar_t *a) { return args.find(a) != std::wstring::npos; };
    CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED);
    if (has(L"--firewall")) return firewallApplyElevated();
    g_test = has(L"--test");

    HANDLE mtx = CreateMutexW(nullptr, FALSE, L"Handyspiegel.Instanz");
    // Nach einem Update wartet die neue Version, bis die alte beendet ist.
    DWORD wr = WaitForSingleObject(mtx, has(L"--neustart") ? 15000 : 0);
    if (wr == WAIT_TIMEOUT) {
        if (HWND o = FindWindowW(L"HandyspiegelFenster", nullptr)) {
            DWORD pid = 0;
            GetWindowThreadProcessId(o, &pid);
            AllowSetForegroundWindow(pid);
            PostMessageW(o, WM_APP_SHOW, 0, 0);
        }
        return 0;
    }
    logOpen(has(L"--debug"));
    g_set.load();
    update::cleanup();
    logf("Handyspiegel " APP_VERSION);

    INITCOMMONCONTROLSEX ic = {sizeof ic, ICC_STANDARD_CLASSES};
    InitCommonControlsEx(&ic);
    WNDCLASSEXW wc = {};
    wc.cbSize = sizeof wc;
    wc.style = CS_DBLCLKS;
    wc.lpfnWndProc = proc;
    wc.hInstance = inst;
    wc.hIcon = LoadIconW(inst, MAKEINTRESOURCEW(IDI_APP));
    wc.hIconSm = (HICON)LoadImageW(inst, MAKEINTRESOURCEW(IDI_APP), IMAGE_ICON, GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON), LR_SHARED);
    wc.hCursor = LoadCursorW(nullptr, IDC_ARROW);
    wc.lpszClassName = L"HandyspiegelFenster";
    RegisterClassExW(&wc);
    g_taskbarMsg = RegisterWindowMessageW(L"TaskbarCreated");

    g_hwnd = CreateWindowExW(0, wc.lpszClassName, APP_NAME, WS_OVERLAPPEDWINDOW, CW_USEDEFAULT, CW_USEDEFAULT, 960, 580, nullptr, nullptr, inst, nullptr);
    RECT r;
    GetWindowRect(g_hwnd, &r);
    MONITORINFO mi = {sizeof mi};
    GetMonitorInfoW(MonitorFromWindow(g_hwnd, MONITOR_DEFAULTTOPRIMARY), &mi);
    int W = dpi(960), H = dpi(580);
    SetWindowPos(g_hwnd, nullptr, (mi.rcWork.left + mi.rcWork.right - W) / 2, (mi.rcWork.top + mi.rcWork.bottom - H) / 2, W, H, SWP_NOZORDER);
    BOOL dark = TRUE;
    DwmSetWindowAttribute(g_hwnd, 20, &dark, sizeof dark);
    COLORREF cap = RGB(16, 19, 26);
    DwmSetWindowAttribute(g_hwnd, 35, &cap, sizeof cap);
    if (g_set.topmost) setTopmost(true);
    trayUpdate();
    video::start(g_hwnd);
    DragAcceptFiles(g_hwnd, TRUE);
    if (!g_test) {
        if (!g_set.background) {              // Dauerbetrieb einmalig einschalten, danach gilt die Wahl im Menue
            g_set.background = g_set.tray = true;
            g_set.save();
            setAutostart(true);
        } else if (autostartEnabled()) setAutostart(true);   // Pfad nach Umzug der .exe nachziehen
        RegisterApplicationRestart(L"--tray", RESTART_NO_PATCH | RESTART_NO_REBOOT);   // nach Absturz neu starten
    }
    bool hidden = has(L"--tray");
    if (!hidden) { ShowWindow(g_hwnd, SW_SHOW); UpdateWindow(g_hwnd); askFirewall(false); }
    airplay::start();
    austausch::start();
    if (!g_test) update::start();
    if (size_t p = args.find(L"--android "); p != std::wstring::npos) {   // --android SERIENNUMMER: sofort spiegeln
        std::string s = narrow(args.substr(p + 10));
        android::mirrorSerial(s.substr(0, s.find(' ')));
    }
    SetTimer(g_hwnd, 1, 500, nullptr);

    MSG msg;
    while (GetMessageW(&msg, nullptr, 0, 0) > 0) {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    g_hwnd = nullptr;
    android::stop();
    austausch::stop();
    airplay::stop();
    audio::shutdown();
    video::stop();
    logf("Beendet");
    ReleaseMutex(mtx);
    ExitProcess(0);
}
