// Prueft und setzt die Windows-Firewall-Freigabe fuer genau diese .exe (nur lokales Subnetz).
#include "app.h"
#include <netfw.h>
#include <oleauto.h>
#include <shellapi.h>

namespace {
const wchar_t *RULE = L"Handyspiegel (AirPlay-Empfang)";

template <class F> bool eachRule(F fn) {
    INetFwPolicy2 *pol = nullptr;
    if (FAILED(CoCreateInstance(__uuidof(NetFwPolicy2), nullptr, CLSCTX_INPROC_SERVER, __uuidof(INetFwPolicy2), (void **)&pol)) || !pol) return false;
    INetFwRules *rules = nullptr;
    IUnknown *unk = nullptr;
    IEnumVARIANT *en = nullptr;
    bool ok = SUCCEEDED(pol->get_Rules(&rules)) && rules && SUCCEEDED(rules->get__NewEnum(&unk)) && unk &&
              SUCCEEDED(unk->QueryInterface(__uuidof(IEnumVARIANT), (void **)&en));
    if (ok) {
        VARIANT v;
        VariantInit(&v);
        while (en->Next(1, &v, nullptr) == S_OK) {
            INetFwRule *r = nullptr;
            if (v.vt == VT_DISPATCH && v.pdispVal && SUCCEEDED(v.pdispVal->QueryInterface(__uuidof(INetFwRule), (void **)&r))) {
                fn(rules, r);
                r->Release();
            }
            VariantClear(&v);
        }
    }
    if (en) en->Release();
    if (unk) unk->Release();
    if (rules) rules->Release();
    pol->Release();
    return ok;
}
bool forUs(INetFwRule *r) {
    BSTR app = nullptr;
    bool m = SUCCEEDED(r->get_ApplicationName(&app)) && app && !_wcsicmp(app, exePath().c_str());
    SysFreeString(app);
    return m;
}
}  // namespace

Fw firewallState() {
    bool allow = false, block = false;
    bool ok = eachRule([&](INetFwRules *, INetFwRule *r) {
        if (!forUs(r)) return;
        VARIANT_BOOL on = 0;
        NET_FW_RULE_DIRECTION dir = NET_FW_RULE_DIR_OUT;
        NET_FW_ACTION act = NET_FW_ACTION_BLOCK;
        r->get_Enabled(&on);
        r->get_Direction(&dir);
        r->get_Action(&act);
        if (!on || dir != NET_FW_RULE_DIR_IN) return;
        if (act == NET_FW_ACTION_ALLOW) allow = true; else block = true;
    });
    if (!ok) return Fw::Unknown;
    return allow && !block ? Fw::Ok : Fw::Missing;
}

bool firewallRequest(HWND owner) {
    std::wstring exe = exePath();
    SHELLEXECUTEINFOW s = {};
    s.cbSize = sizeof s;
    s.fMask = SEE_MASK_NOCLOSEPROCESS;
    s.hwnd = owner;
    s.lpVerb = L"runas";
    s.lpFile = exe.c_str();
    s.lpParameters = L"--firewall";
    s.nShow = SW_HIDE;
    if (!ShellExecuteExW(&s) || !s.hProcess) return false;
    WaitForSingleObject(s.hProcess, 30000);
    DWORD code = 1;
    GetExitCodeProcess(s.hProcess, &code);
    CloseHandle(s.hProcess);
    return code == 0;
}

static int runNetsh(const std::wstring &args) {
    wchar_t sys[MAX_PATH];
    GetSystemDirectoryW(sys, MAX_PATH);
    std::wstring exe = std::wstring(sys) + L"\\netsh.exe", cmd = L"\"" + exe + L"\" " + args;
    STARTUPINFOW si = {};
    si.cb = sizeof si;
    PROCESS_INFORMATION pi;
    if (!CreateProcessW(exe.c_str(), &cmd[0], nullptr, nullptr, FALSE, CREATE_NO_WINDOW, nullptr, nullptr, &si, &pi)) return -1;
    WaitForSingleObject(pi.hProcess, 15000);
    DWORD code = 1;
    GetExitCodeProcess(pi.hProcess, &code);
    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);
    return (int)code;
}
int firewallApplyElevated() {
    std::wstring prog = L" program=\"" + exePath() + L"\"";
    // Alte Regeln dieser .exe entfernen, auch "Blockieren"-Regeln aus einem abgebrochenen Windows-Dialog.
    runNetsh(L"advfirewall firewall delete rule name=all dir=in" + prog);
    return runNetsh(std::wstring(L"advfirewall firewall add rule name=\"") + RULE +
                    L"\" dir=in action=allow profile=any remoteip=localsubnet" + prog);
}
