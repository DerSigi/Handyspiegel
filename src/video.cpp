// Videodekodierung (FFmpeg, D3D11VA auf der Grafikkarte) und Darstellung (Direct3D 11 + Direct2D).
#include "app.h"
#include "qrcodegen.hpp"
#include "resource.h"
#include <d2d1.h>
#include <d3d11_1.h>
#include <d3d10.h>
#include <d3dcompiler.h>
#include <dwrite.h>
#include <dxgi1_4.h>
#include <algorithm>
#include <cmath>
#include <condition_variable>
#include <thread>
extern "C" {
#include <libavcodec/avcodec.h>
#include <libavutil/hwcontext.h>
#include <libavutil/hwcontext_d3d11va.h>
#include <libavutil/pixdesc.h>
}

namespace {
template <class T> void rel(T *&p) { if (p) { p->Release(); p = nullptr; } }

HWND g_wnd;
std::thread g_thread;
HANDLE g_wake;
std::atomic<bool> g_quit{false}, g_resize{false};

// Direct3D
std::mutex g_devMutex;
std::condition_variable g_devCv;
bool g_devReady, g_hwVideo;
ID3D11Device *g_dev;
ID3D11DeviceContext *g_ctx;
IDXGISwapChain *g_swap;
ID3D11RenderTargetView *g_rtv;
ID3D11VertexShader *g_vs;
ID3D11PixelShader *g_ps;
ID3D11SamplerState *g_samp;
ID3D11Buffer *g_cb;
ID3D11RasterizerState *g_rast;
ID3D11Texture2D *g_tex[3];
ID3D11ShaderResourceView *g_srv[3];
int g_texW, g_texH, g_texKind = -1;           // 0 NV12/P010, 1 YUV 8 bit, 2 YUV 10 bit
DXGI_FORMAT g_texFmt;

// Direct2D
ID2D1Factory *g_d2d;
IDWriteFactory *g_dw;
ID2D1RenderTarget *g_rt;
ID2D1SolidColorBrush *g_br;

// Decoder und aktuelles Bild
std::mutex g_decMutex, g_frameMutex;
AVCodecContext *g_dec;
AVBufferRef *g_hw;
AVPacket *g_pkt;
AVFrame *g_next, *g_cur;
bool g_cleared;
int g_vidW, g_vidH;
unsigned g_in, g_out, g_err, g_shown;
double g_decMs, g_decMax;
uint64_t g_t0;

std::mutex g_rectMutex;
std::vector<std::pair<RECT, int>> g_hits;      // sichtbare Schaltflaechen

double qpc() {
    static LARGE_INTEGER f = [] { LARGE_INTEGER x; QueryPerformanceFrequency(&x); return x; }();
    LARGE_INTEGER t;
    QueryPerformanceCounter(&t);
    return t.QuadPart * 1000.0 / f.QuadPart;
}

const char HLSL[] = R"(
cbuffer C : register(b0) { float4 r, g, b; float4 uv; };   // uv.xy = Ausschnitt, uv.z = Skalierung, uv.w = Art
Texture2D t0 : register(t0); Texture2D t1 : register(t1); Texture2D t2 : register(t2);
SamplerState s : register(s0);
struct V { float4 p : SV_Position; float2 t : TEXCOORD0; };
V vs(uint i : SV_VertexID) {
    V o; float2 t = float2((i << 1) & 2, i & 2);
    o.t = t * uv.xy; o.p = float4(t * float2(2, -2) + float2(-1, 1), 0, 1); return o;
}
float4 ps(V v) : SV_Target {
    float3 c; float2 t = min(v.t, uv.xy - 0.0002);
    c.x = t0.Sample(s, t).r;
    if (uv.w < 0.5) c.yz = t1.Sample(s, t).rg;
    else { c.y = t1.Sample(s, t).r; c.z = t2.Sample(s, t).r; }
    float4 y = float4(c * uv.z, 1);
    return float4(saturate(float3(dot(r, y), dot(g, y), dot(b, y))), 1);
}
)";
struct Consts { float r[4], g[4], b[4], uv[4]; };

void dropTextures() {
    for (int i = 0; i < 3; i++) { rel(g_srv[i]); rel(g_tex[i]); }
    g_texKind = -1;
}
void dropTargets() {
    rel(g_br);
    rel(g_rt);
    rel(g_rtv);
    if (g_ctx) { g_ctx->OMSetRenderTargets(0, nullptr, nullptr); g_ctx->ClearState(); }
}
bool makeTargets() {
    ID3D11Texture2D *bb = nullptr;
    if (FAILED(g_swap->GetBuffer(0, __uuidof(ID3D11Texture2D), (void **)&bb))) return false;
    g_dev->CreateRenderTargetView(bb, nullptr, &g_rtv);
    IDXGISurface *surf = nullptr;
    bb->QueryInterface(__uuidof(IDXGISurface), (void **)&surf);
    bb->Release();
    if (surf && g_d2d) {
        UINT dpi = GetDpiForWindow(g_wnd);
        D2D1_RENDER_TARGET_PROPERTIES p = D2D1::RenderTargetProperties(D2D1_RENDER_TARGET_TYPE_DEFAULT,
            D2D1::PixelFormat(DXGI_FORMAT_B8G8R8A8_UNORM, D2D1_ALPHA_MODE_IGNORE), (float)dpi, (float)dpi);
        HRESULT hr = g_d2d->CreateDxgiSurfaceRenderTarget(surf, &p, &g_rt);
        if (FAILED(hr)) logf("Direct2D-Ziel fehlgeschlagen (0x%08lx)", (unsigned long)hr);
        if (g_rt) {
            g_rt->CreateSolidColorBrush(D2D1::ColorF(1, 1, 1), &g_br);
            g_rt->SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        }
    }
    rel(surf);
    return g_rtv != nullptr;
}

bool makeSwap(IDXGIFactory *fac) {
    DXGI_SWAP_CHAIN_DESC d = {};
    d.BufferDesc.Format = DXGI_FORMAT_B8G8R8A8_UNORM;
    d.SampleDesc.Count = 1;
    d.BufferUsage = DXGI_USAGE_RENDER_TARGET_OUTPUT;
    d.BufferCount = 2;
    d.OutputWindow = g_wnd;
    d.Windowed = TRUE;
    d.SwapEffect = DXGI_SWAP_EFFECT_FLIP_DISCARD;
    if (SUCCEEDED(fac->CreateSwapChain(g_dev, &d, &g_swap))) return true;
    d.SwapEffect = DXGI_SWAP_EFFECT_DISCARD;
    d.BufferCount = 1;
    return SUCCEEDED(fac->CreateSwapChain(g_dev, &d, &g_swap));
}

bool makeDevice() {
    static const D3D_FEATURE_LEVEL LV[] = {D3D_FEATURE_LEVEL_11_1, D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_10_1, D3D_FEATURE_LEVEL_10_0};
    struct { D3D_DRIVER_TYPE t; UINT f; } tries[] = {
        {D3D_DRIVER_TYPE_HARDWARE, D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_VIDEO_SUPPORT},
        {D3D_DRIVER_TYPE_HARDWARE, D3D11_CREATE_DEVICE_BGRA_SUPPORT},
        {D3D_DRIVER_TYPE_WARP, D3D11_CREATE_DEVICE_BGRA_SUPPORT}};
    HRESULT hr = E_FAIL;
    for (auto &t : tries) {
        hr = D3D11CreateDevice(nullptr, t.t, nullptr, t.f, LV, 4, D3D11_SDK_VERSION, &g_dev, nullptr, &g_ctx);
        if (hr == E_INVALIDARG)
            hr = D3D11CreateDevice(nullptr, t.t, nullptr, t.f, LV + 1, 3, D3D11_SDK_VERSION, &g_dev, nullptr, &g_ctx);
        if (SUCCEEDED(hr)) { g_hwVideo = t.f & D3D11_CREATE_DEVICE_VIDEO_SUPPORT; break; }
    }
    if (FAILED(hr)) { logf("Direct3D 11 nicht verfügbar (0x%08lx)", (unsigned long)hr); return false; }
    ID3D10Multithread *mt = nullptr;
    if (SUCCEEDED(g_dev->QueryInterface(__uuidof(ID3D10Multithread), (void **)&mt))) { mt->SetMultithreadProtected(TRUE); mt->Release(); }

    IDXGIDevice1 *dx = nullptr;
    IDXGIAdapter *ad = nullptr;
    IDXGIFactory *fac = nullptr;
    g_dev->QueryInterface(__uuidof(IDXGIDevice1), (void **)&dx);
    if (!dx) return false;
    dx->SetMaximumFrameLatency(1);
    dx->GetAdapter(&ad);
    if (ad) {
        DXGI_ADAPTER_DESC d;
        if (SUCCEEDED(ad->GetDesc(&d))) logf("Grafik: %s, Hardware-Dekodierung %s", narrow(d.Description).c_str(), g_hwVideo ? "möglich" : "nein");
        ad->GetParent(__uuidof(IDXGIFactory), (void **)&fac);
    }
    bool ok = fac && makeSwap(fac);
    if (ok) fac->MakeWindowAssociation(g_wnd, DXGI_MWA_NO_WINDOW_CHANGES | DXGI_MWA_NO_ALT_ENTER);
    rel(fac); rel(ad); rel(dx);
    if (!ok) { logf("Swapchain fehlgeschlagen"); return false; }

    ID3DBlob *v = nullptr, *p = nullptr, *e = nullptr;
    if (FAILED(D3DCompile(HLSL, sizeof HLSL - 1, nullptr, nullptr, nullptr, "vs", "vs_4_0", 0, 0, &v, &e)) ||
        FAILED(D3DCompile(HLSL, sizeof HLSL - 1, nullptr, nullptr, nullptr, "ps", "ps_4_0", 0, 0, &p, &e))) {
        logf("Shader: %s", e ? (char *)e->GetBufferPointer() : "?");
        return false;
    }
    g_dev->CreateVertexShader(v->GetBufferPointer(), v->GetBufferSize(), nullptr, &g_vs);
    g_dev->CreatePixelShader(p->GetBufferPointer(), p->GetBufferSize(), nullptr, &g_ps);
    rel(v); rel(p); rel(e);
    D3D11_SAMPLER_DESC sd = {};
    sd.Filter = D3D11_FILTER_MIN_MAG_MIP_LINEAR;
    sd.AddressU = sd.AddressV = sd.AddressW = D3D11_TEXTURE_ADDRESS_CLAMP;
    sd.ComparisonFunc = D3D11_COMPARISON_NEVER;
    sd.MaxLOD = D3D11_FLOAT32_MAX;
    g_dev->CreateSamplerState(&sd, &g_samp);
    D3D11_BUFFER_DESC bd = {};
    bd.ByteWidth = sizeof(Consts);
    bd.Usage = D3D11_USAGE_DEFAULT;
    bd.BindFlags = D3D11_BIND_CONSTANT_BUFFER;
    g_dev->CreateBuffer(&bd, nullptr, &g_cb);
    D3D11_RASTERIZER_DESC rd = {};
    rd.FillMode = D3D11_FILL_SOLID;
    rd.CullMode = D3D11_CULL_NONE;
    rd.DepthClipEnable = TRUE;
    g_dev->CreateRasterizerState(&rd, &g_rast);
    return makeTargets();
}
void dropDevice() {
    dropTextures();
    dropTargets();
    rel(g_rast); rel(g_cb); rel(g_samp); rel(g_ps); rel(g_vs); rel(g_swap); rel(g_ctx); rel(g_dev);
}

bool makeTex(int i, int w, int h, DXGI_FORMAT f) {
    D3D11_TEXTURE2D_DESC d = {};
    d.Width = w; d.Height = h; d.MipLevels = d.ArraySize = 1;
    d.Format = f; d.SampleDesc.Count = 1; d.BindFlags = D3D11_BIND_SHADER_RESOURCE;
    return SUCCEEDED(g_dev->CreateTexture2D(&d, nullptr, &g_tex[i]));
}
bool makeSrv(int i, ID3D11Texture2D *t, DXGI_FORMAT f) {
    D3D11_SHADER_RESOURCE_VIEW_DESC d = {};
    d.Format = f; d.ViewDimension = D3D11_SRV_DIMENSION_TEXTURE2D; d.Texture2D.MipLevels = 1;
    return SUCCEEDED(g_dev->CreateShaderResourceView(t, &d, &g_srv[i]));
}

// Neues Bild in Texturen uebernehmen
bool upload(AVFrame *f) {
    if (f->format == AV_PIX_FMT_D3D11) {
        ID3D11Texture2D *src = (ID3D11Texture2D *)f->data[0];
        D3D11_TEXTURE2D_DESC d;
        src->GetDesc(&d);
        if (g_texKind != 0 || g_texW != (int)d.Width || g_texH != (int)d.Height || g_texFmt != d.Format) {
            dropTextures();
            bool ten = d.Format == DXGI_FORMAT_P010;
            if (!makeTex(0, d.Width, d.Height, d.Format) ||
                !makeSrv(0, g_tex[0], ten ? DXGI_FORMAT_R16_UNORM : DXGI_FORMAT_R8_UNORM) ||
                !makeSrv(1, g_tex[0], ten ? DXGI_FORMAT_R16G16_UNORM : DXGI_FORMAT_R8G8_UNORM)) { dropTextures(); return false; }
            g_texKind = 0; g_texW = d.Width; g_texH = d.Height; g_texFmt = d.Format;
        }
        g_ctx->CopySubresourceRegion(g_tex[0], 0, 0, 0, 0, src, (UINT)(intptr_t)f->data[1], nullptr);
        return true;
    }
    int kind = f->format == AV_PIX_FMT_YUV420P || f->format == AV_PIX_FMT_YUVJ420P ? 1 : f->format == AV_PIX_FMT_YUV420P10 ? 2 : -1;
    if (kind < 0) return false;
    if (g_texKind != kind || g_texW != f->width || g_texH != f->height) {
        dropTextures();
        DXGI_FORMAT fm = kind == 2 ? DXGI_FORMAT_R16_UNORM : DXGI_FORMAT_R8_UNORM;
        for (int i = 0; i < 3; i++) {
            int w = i ? (f->width + 1) / 2 : f->width, h = i ? (f->height + 1) / 2 : f->height;
            if (!makeTex(i, w, h, fm) || !makeSrv(i, g_tex[i], fm)) { dropTextures(); return false; }
        }
        g_texKind = kind; g_texW = f->width; g_texH = f->height;
    }
    for (int i = 0; i < 3; i++) g_ctx->UpdateSubresource(g_tex[i], 0, nullptr, f->data[i], f->linesize[i], 0);
    return true;
}

void drawVideo(AVFrame *f, int W, int H) {
    bool full = f->color_range == AVCOL_RANGE_JPEG || f->format == AV_PIX_FMT_YUVJ420P;
    float kr = 0.2126f, kb = 0.0722f;
    if (f->colorspace == AVCOL_SPC_SMPTE170M || f->colorspace == AVCOL_SPC_BT470BG) { kr = 0.299f; kb = 0.114f; }
    if (f->colorspace == AVCOL_SPC_BT2020_NCL) { kr = 0.2627f; kb = 0.0593f; }
    float kg = 1 - kr - kb, ys = full ? 1.0f : 255.0f / 219, cs = full ? 1.0f : 255.0f / 224;
    float yo = full ? 0.0f : -16.0f / 255 * ys, co = -128.0f / 255 * cs;
    float rv = 2 * (1 - kr), bu = 2 * (1 - kb), gu = -bu * kb / kg, gv = -rv * kr / kg;
    Consts c = {{ys, 0, rv * cs, yo + rv * co}, {ys, gu * cs, gv * cs, yo + (gu + gv) * co}, {ys, bu * cs, 0, yo + bu * co},
                {(float)f->width / g_texW, (float)f->height / g_texH, g_texKind == 2 ? 65535.0f / 1023 : 1.0f, g_texKind ? 1.0f : 0.0f}};
    g_ctx->UpdateSubresource(g_cb, 0, nullptr, &c, 0, 0);
    float k = std::min((float)W / f->width, (float)H / f->height);
    float w = std::round(f->width * k), h = std::round(f->height * k);
    if (W - w <= 2) w = (float)W;             // Rundungsraender vermeiden
    if (H - h <= 2) h = (float)H;
    D3D11_VIEWPORT vp = {std::floor((W - w) / 2), std::floor((H - h) / 2), w, h, 0, 1};
    g_ctx->RSSetViewports(1, &vp);
    g_ctx->RSSetState(g_rast);
    g_ctx->OMSetRenderTargets(1, &g_rtv, nullptr);
    g_ctx->IASetInputLayout(nullptr);
    g_ctx->IASetPrimitiveTopology(D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
    g_ctx->VSSetShader(g_vs, nullptr, 0);
    g_ctx->VSSetConstantBuffers(0, 1, &g_cb);
    g_ctx->PSSetShader(g_ps, nullptr, 0);
    g_ctx->PSSetConstantBuffers(0, 1, &g_cb);
    g_ctx->PSSetSamplers(0, 1, &g_samp);
    g_ctx->PSSetShaderResources(0, 3, g_srv);
    g_ctx->Draw(3, 0);
    ID3D11ShaderResourceView *none[3] = {};
    g_ctx->PSSetShaderResources(0, 3, none);
}

// Rueckfall, falls der Grafiktreiber nicht mitspielt
void useCpu(const char *why) {
    if (!g_set.hwDecode) return;
    logf("%s, Wechsel auf den Prozessor", why);
    g_set.hwDecode = false;
    g_set.save();
    airplay::disconnect();
    android::disconnect();
    toast("Bitte noch einmal verbinden", 6000);
}

// ---------- Oberflaeche ----------
const D2D1_COLOR_F BG = {0.063f, 0.075f, 0.102f, 1}, PANEL = {0.106f, 0.125f, 0.165f, 1}, LINE = {0.23f, 0.27f, 0.34f, 1},
                   TEXT = {0.93f, 0.945f, 0.965f, 1}, MUTED = {0.58f, 0.63f, 0.70f, 1}, ACCENT = {1.0f, 0.60f, 0.38f, 1},
                   DARK = {0.10f, 0.07f, 0.05f, 1};

struct Txt {
    IDWriteTextLayout *l = nullptr;
    float w = 0, h = 0;
    Txt(const std::string &s, float size, int weight, float maxW, bool center = false) {
        IDWriteTextFormat *f = nullptr;
        g_dw->CreateTextFormat(L"Segoe UI", nullptr, (DWRITE_FONT_WEIGHT)weight, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, size, L"de-DE", &f);
        if (!f) return;
        std::wstring t = widen(s);
        g_dw->CreateTextLayout(t.c_str(), (UINT32)t.size(), f, maxW, 4000, &l);
        f->Release();
        if (!l) return;
        if (center) l->SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
        DWRITE_TEXT_METRICS m;
        l->GetMetrics(&m);
        w = m.width; h = m.height;
    }
    ~Txt() { rel(l); }
    void draw(float x, float y, D2D1_COLOR_F c) {
        if (!l) return;
        g_br->SetColor(c);
        g_rt->DrawTextLayout(D2D1::Point2F(x, y), l, g_br, D2D1_DRAW_TEXT_OPTIONS_CLIP);
    }
};
void box(float x, float y, float w, float h, float r, D2D1_COLOR_F c, float stroke = 0) {
    g_br->SetColor(c);
    D2D1_ROUNDED_RECT q = D2D1::RoundedRect(D2D1::RectF(x, y, x + w, y + h), r, r);
    if (stroke > 0) g_rt->DrawRoundedRectangle(q, g_br, stroke); else g_rt->FillRoundedRectangle(q, g_br);
}
void line(float x1, float y1, float x2, float y2, D2D1_COLOR_F c, float s) {
    g_br->SetColor(c);
    g_rt->DrawLine(D2D1::Point2F(x1, y1), D2D1::Point2F(x2, y2), g_br, s);
}
RECT px(float x, float y, float w, float h) {
    float k = GetDpiForWindow(g_wnd) / 96.0f;
    return {(LONG)(x * k), (LONG)(y * k), (LONG)((x + w) * k), (LONG)((y + h) * k)};
}

// iPhone links, Monitor rechts, dazwischen drei Funkpunkte
void drawPicture(float x, float y) {
    box(x + 86, y + 26, 236, 150, 10, PANEL);
    box(x + 86, y + 26, 236, 150, 10, LINE, 2);
    line(x + 204, y + 176, x + 204, y + 206, LINE, 2);
    line(x + 164, y + 207, x + 244, y + 207, LINE, 3);
    box(x + 181, y + 38, 58, 126, 9, ACCENT);             // gespiegeltes Bild
    box(x + 203, y + 44, 14, 4, 2, DARK);
    box(x, y + 60, 72, 152, 14, BG);
    box(x, y + 60, 72, 152, 14, TEXT, 2);
    box(x + 7, y + 67, 58, 138, 8, ACCENT);
    box(x + 28, y + 73, 16, 5, 2.5f, DARK);
}

// Zeichnet eine Schaltflaeche und merkt sich ihre Trefferflaeche
float button(const std::string &t, float right, float y, int id, D2D1_COLOR_F back, D2D1_COLOR_F fore) {
    Txt k(t, 14, 600, 400);
    float w = k.w + 28, x = right - w;
    box(x, y, w, 34, 8, back);
    k.draw(x + 14, y + (34 - k.h) / 2, fore);
    std::lock_guard<std::mutex> l(g_rectMutex);
    g_hits.push_back({px(x, y, w, 34), id});
    return x;
}
struct Qr {
    std::string text;
    std::vector<std::vector<bool>> q;
    void set(const std::string &t) {
        if (t == text) return;
        qrcodegen::QrCode c = qrcodegen::QrCode::encodeText(t.c_str(), qrcodegen::QrCode::Ecc::MEDIUM);
        q.assign(c.getSize(), std::vector<bool>(c.getSize()));
        for (int y = 0; y < c.getSize(); y++) for (int x = 0; x < c.getSize(); x++) q[y][x] = c.getModule(x, y);
        text = t;
    }
    // groesste ganzzahlige Modulgroesse, die in "avail" passt
    float size(float avail) { float k = GetDpiForWindow(g_wnd) / 96.0f; return std::max(2.0f, std::floor(avail * k / (q.size() + 8))) / k * (q.size() + 8); }
    void draw(float qx, float qy, float size) {
        float k = GetDpiForWindow(g_wnd) / 96.0f, m = size / (q.size() + 8);
        int n = (int)q.size();
        qx = std::round(qx * k) / k;
        qy = std::round(qy * k) / k;
        g_rt->SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);
        g_br->SetColor(D2D1::ColorF(1, 1, 1));
        g_rt->FillRectangle(D2D1::RectF(qx, qy, qx + size, qy + size), g_br);
        g_br->SetColor(D2D1::ColorF(0, 0, 0));
        for (int y = 0; y < n; y++) for (int x = 0; x < n; x++) if (q[y][x])
            g_rt->FillRectangle(D2D1::RectF(qx + (x + 4) * m, qy + (y + 4) * m, qx + (x + 5) * m, qy + (y + 5) * m), g_br);
        g_rt->SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
    }
};

// Kopplung fuer Dateien und Zwischenablage; der Code enthaelt den geheimen Schluessel dieses PCs
void drawPairing(float W, float H) {
    static Qr qr;
    std::string adr = austausch::address();
    if (adr.empty()) { Txt("Der Dateiaustausch konnte nicht starten. Details stehen im Protokoll.", 17, 400, W - 64).draw(32, 90, TEXT); return; }
    qr.set(adr);
    bool wide = W >= 720;
    float size = qr.size(wide ? std::min(H - 130, W * 0.42f) : std::min(W - 64, H - 300));
    float qx = wide ? W - size - 56 : (W - size) / 2, qy = wide ? (H - size) / 2 + 20 : 70;
    qr.draw(qx, qy, size);
    float tx = wide ? 64.0f : 32.0f, tw = wide ? qx - tx - 48 : W - 64;
    Txt h("Dateien und Zwischenablage teilen", wide ? 28 : 21, 700, tw);
    Txt t("Scanne den Code mit der Handykamera. Auf der Seite kannst du sofort senden und empfangen. Dort steht auch, wie du beim iPhone das Teilen-Menü einrichtest.", 16, 400, tw);
    Txt w("Zeig den Code niemandem: Wer ihn hat, kann in deinem Netz auf die Zwischenablage des PCs zugreifen.", 13, 400, tw);
    float y = wide ? std::max(80.0f, (H - h.h - t.h - w.h - 34) / 2) : qy + size + 16;
    h.draw(tx, y, TEXT);
    t.draw(tx, y += h.h + 14, TEXT);
    w.draw(tx, y + t.h + 20, MUTED);
}

// Android: gefundene Geraete, darunter Anleitung und QR-Code fuer ein neues Handy
void drawAndroid(const UiState &u, float W, float H) {
    static Qr qr;
    qr.set(android::qr());
    bool wide = W >= 720;
    float tx = wide ? 64.0f : 24.0f, size = qr.size(wide ? std::min(H - 150, W * 0.34f) : std::min(W - 120, H * 0.36f));
    float qx = wide ? W - size - 56 : (W - size) / 2, tw = wide ? qx - tx - 48 : W - 2 * tx;
    float y = wide ? 78.0f : 66.0f;
    Txt h("Android-Handy spiegeln", wide ? 28 : 21, 700, tw);
    h.draw(tx, y, TEXT);
    y += h.h + 14;
    int i = 0;
    for (auto &d : u.android) {
        if (i == 4) break;
        box(tx, y, tw, 54, 10, PANEL);
        bool ok = d.state == "device";
        Txt n(d.name, 16, 600, tw - 150), s(ok ? d.wifi ? "Verbunden über WLAN" : "Verbunden per Kabel" : d.state == "unauthorized" ? "Bestätige „USB-Debugging zulassen“ auf dem Handy" : "Gerade nicht erreichbar", 13, 400, tw - (ok ? 150 : 28));
        float yy = y + (54 - n.h - s.h) / 2;
        n.draw(tx + 14, yy, TEXT);
        s.draw(tx + 14, yy + n.h, MUTED);
        if (ok) button("Spiegeln", tx + tw - 10, y + 10, IDM_DEVICE + i, ACCENT, DARK);
        y += 62;
        i++;
    }
    if (!u.androidStatus.empty() && (u.android.empty() || u.androidStatus != "Suche läuft …")) {
        Txt s(u.androidStatus, 14, 600, tw);
        s.draw(tx, y, ACCENT);
        y += s.h + 12;
    }
    if (!wide) { qr.draw(qx, y, size); y += size + 14; }
    else qr.draw(qx, (H - size) / 2 + 20, size);
    static const char *STEPS[] = {"Entwickleroptionen einmalig freischalten: Einstellungen → Über das Telefon → 7-mal auf „Build-Nummer“ tippen",
                                  "Einstellungen → System → Entwickleroptionen → „Debugging über WLAN“ einschalten und öffnen",
                                  "„Gerät über QR-Code koppeln“ antippen und diesen Code scannen"};
    Txt nh(u.android.empty() ? "Neues Handy einrichten" : "Weiteres Handy einrichten", 16, 600, tw);
    if (y + nh.h > H - 20) return;
    nh.draw(tx, y, TEXT);
    y += nh.h + 10;
    for (int k = 0; k < 3; k++) {
        Txt t(STEPS[k], 14, 400, tw - 36);
        if (y + t.h > H - 14) return;
        box(tx, y - 1, 24, 24, 12, k == 2 ? ACCENT : PANEL);
        Txt n(std::to_string(k + 1), 13, 700, 24, true);
        n.draw(tx, y - 1 + (24 - n.h) / 2, k == 2 ? DARK : TEXT);
        t.draw(tx + 36, y, TEXT);
        y += std::max(24.0f, t.h) + 10;
    }
    Txt c("WLAN-Kopplung geht ab Android 11. Per Kabel: in den Entwickleroptionen „USB-Debugging“ einschalten und das Handy anstecken.", 13, 400, tw);
    if (y + c.h + 4 < H - 10) c.draw(tx, y + 4, MUTED);
}

void drawIdle(const UiState &u, float W, float H) {
    g_rt->Clear(BG);
    bool wide = W >= 860 && H >= 380;
    float left = wide ? 64.0f : 32.0f, tw = wide ? std::min(440.0f, W - 330 - left - 90) : W - 2 * left;
    { std::lock_guard<std::mutex> l(g_rectMutex); g_hits.clear(); }
    float bx = button("Optionen", W - 20, 18, IDM_OPTIONS, PANEL, TEXT);
    if (u.pin.empty()) {
        if (g_set.share && u.panel != Panel::Android) bx = button(u.panel == Panel::Share ? "Zurück" : "Dateien teilen", bx - 10, 18, IDM_PAIR, PANEL, TEXT);
        if (u.panel != Panel::Share) button(u.panel == Panel::Android ? "Zurück" : "Android", bx - 10, 18, IDM_ANDROID, PANEL, TEXT);
    }
    if (!u.updateReady.empty()) {
        Txt t("Version " + u.updateReady + " ist bereit – jetzt neu starten", 14, 600, W - 68);
        float uy = W < 760 ? 60 : 18;
        box(20, uy, t.w + 28, 34, 8, ACCENT);
        t.draw(34, uy + (34 - t.h) / 2, DARK);
        std::lock_guard<std::mutex> l(g_rectMutex);
        g_hits.push_back({px(20, uy, t.w + 28, 34), IDM_RESTART});
    }
    if (!u.pin.empty()) {
        Txt a("Code auf dem iPhone eingeben", 20, 600, W - 40, true), b(u.pin, 96, 700, W - 40, true);
        float y = (H - a.h - b.h - 8) / 2;
        a.draw(20, y, TEXT);
        b.draw(20, y + a.h + 8, ACCENT);
        return;
    }
    if (u.panel == Panel::Share && g_set.share) { drawPairing(W, H); return; }
    if (u.panel == Panel::Android) { drawAndroid(u, W, H); return; }
    std::string head, sub;
    std::vector<std::string> steps;
    switch (u.phase) {
    case Phase::Starting: head = "Einen Moment …"; break;
    case Phase::Idle:
        head = "Bereit für dein iPhone";
        steps = {"Öffne auf dem iPhone das Kontrollzentrum", "Tippe auf „Bildschirmsynchronisierung“", "Wähle „" + g_set.name + "“"};
        break;
    case Phase::Connecting:
    case Phase::Mirroring: head = u.client.empty() ? "Handy verbindet sich …" : u.client + " verbindet sich …"; break;
    case Phase::Audio: head = "Ton läuft"; sub = u.client.empty() ? "" : "Wiedergabe von " + u.client; break;
    case Phase::Error: head = "AirPlay ist nicht bereit"; sub = u.error; break;
    }
    Txt h(head, wide ? 34 : 26, 700, tw);
    float total = h.h, gap = 18;
    std::vector<float> hs;
    if (!sub.empty()) total += 10 + Txt(sub, 17, 400, tw).h;
    if (!steps.empty()) total += 14;
    for (auto &s : steps) { hs.push_back(std::max(30.0f, Txt(s, 17, 400, tw - 46).h)); total += hs.back() + gap; }
    float y = std::max(68.0f, (H - total) / 2 - 6);
    h.draw(left, y, TEXT);
    y += h.h;
    if (!sub.empty()) Txt(sub, 17, 400, tw).draw(left, y + 10, MUTED);
    y += 26;
    for (size_t i = 0; i < steps.size(); i++) {
        bool last = i + 1 == steps.size();
        box(left, y, 30, 30, 15, last ? ACCENT : PANEL);
        Txt n(std::to_string(i + 1), 15, 700, 30, true);
        n.draw(left, y + (30 - n.h) / 2, last ? DARK : TEXT);
        Txt t(steps[i], 17, last ? 600 : 400, tw - 46);
        t.draw(left + 46, y + (hs[i] - t.h) / 2, TEXT);
        y += hs[i] + gap;
    }
    if (wide) drawPicture(W - 330 - 52, H / 2 - 112);
    std::string foot = u.phase == Phase::Idle ? "iPhone und PC müssen im selben Netz sein. PC-Adresse: " + u.ip : "";
    Txt f(foot, 13, 400, W - 2 * left);
    if (y + 8 < H - 24 - f.h) f.draw(left, H - 24 - f.h, MUTED);
}

void drawPill(const std::string &s, float W, float H) {
    Txt t(s, 15, 600, W - 64);
    float w = t.w + 32, h = t.h + 16;
    box((W - w) / 2, H - h - 28, w, h, 10, D2D1::ColorF(0.05f, 0.06f, 0.08f, 0.88f));
    t.draw((W - w) / 2 + 16, H - h - 20, TEXT);
}

void render() {
    if (g_resize.exchange(false)) {
        dropTargets();
        g_ctx->Flush();
        if (FAILED(g_swap->ResizeBuffers(0, 0, 0, DXGI_FORMAT_UNKNOWN, 0)) || !makeTargets()) { logf("Größenänderung fehlgeschlagen"); return; }
    }
    RECT rc;
    GetClientRect(g_wnd, &rc);
    if (!g_rtv || rc.right <= 0 || rc.bottom <= 0) return;
    UiState u = uiGet();

    AVFrame *fresh = nullptr;
    bool cleared;
    {
        std::lock_guard<std::mutex> l(g_frameMutex);
        fresh = g_next;
        g_next = nullptr;
        cleared = g_cleared;
        g_cleared = false;
    }
    if (cleared && g_cur) av_frame_free(&g_cur);
    if (fresh) {
        if (upload(fresh)) {
            av_frame_free(&g_cur);
            g_cur = fresh;
            g_shown++;
        } else {
            logf("Bildformat %s wird nicht unterstützt", av_get_pix_fmt_name((AVPixelFormat)fresh->format));
            if (fresh->format == AV_PIX_FMT_D3D11) useCpu("Darstellung über die Grafikkarte scheitert");
            av_frame_free(&fresh);
        }
    }
    bool showVideo = g_cur && g_texKind >= 0 && u.phase == Phase::Mirroring;
    const float black[4] = {0, 0, 0, 1};
    g_ctx->OMSetRenderTargets(1, &g_rtv, nullptr);
    g_ctx->ClearRenderTargetView(g_rtv, black);
    if (showVideo) drawVideo(g_cur, rc.right, rc.bottom);

    std::string pill;
    if (nowMs() < u.toastUntil) pill = u.toast;
    else if (showVideo && u.paused) pill = "Das Handy hat die Übertragung angehalten";
    if (g_rt && g_br && g_dw && (!showVideo || !pill.empty())) {
        g_ctx->Flush();
        float k = GetDpiForWindow(g_wnd) / 96.0f;
        g_rt->BeginDraw();
        if (!showVideo) drawIdle(u, rc.right / k, rc.bottom / k);
        if (!pill.empty()) drawPill(pill, rc.right / k, rc.bottom / k);
        g_rt->EndDraw();
    }
    if (showVideo) {
        std::lock_guard<std::mutex> l(g_rectMutex);
        g_hits.clear();
    }
    HRESULT hr = g_swap->Present(1, 0);
    if (hr == DXGI_ERROR_DEVICE_REMOVED || hr == DXGI_ERROR_DEVICE_RESET) {
        logf("Grafiktreiber wurde neu gestartet (0x%08lx)", (unsigned long)hr);
        airplay::restart();
        android::disconnect();
        {   // Decoder haengt am alten Geraet und muss vorher weg
            std::lock_guard<std::mutex> d(g_decMutex);
            avcodec_free_context(&g_dec);
            av_buffer_unref(&g_hw);
        }
        {
            std::lock_guard<std::mutex> l(g_frameMutex);
            av_frame_free(&g_next);
        }
        av_frame_free(&g_cur);
        std::lock_guard<std::mutex> l(g_devMutex);
        g_devReady = false;
        dropDevice();
        while (!g_quit && !makeDevice()) { dropDevice(); Sleep(1000); }
        g_devReady = !g_quit;
    }
}

void threadMain() {
    CoInitializeEx(nullptr, COINIT_MULTITHREADED);
    D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, __uuidof(ID2D1Factory), nullptr, (void **)&g_d2d);
    DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED, __uuidof(IDWriteFactory), (IUnknown **)&g_dw);
    {
        std::lock_guard<std::mutex> l(g_devMutex);
        g_devReady = makeDevice();
        if (!g_devReady) dropDevice();
    }
    g_devCv.notify_all();
    if (!g_devReady) {
        MessageBoxW(g_wnd, L"Direct3D 11 ließ sich nicht starten. Bitte aktualisiere den Grafiktreiber.", APP_NAME, MB_ICONERROR);
        PostMessageW(g_wnd, WM_CLOSE, 1, 0);
    }
    while (!g_quit && g_devReady) {
        render();
        UiState u = uiGet();
        uint64_t n = nowMs();
        DWORD wait = u.toastUntil > n ? (DWORD)(u.toastUntil - n + 1) : INFINITE;
        WaitForSingleObject(g_wake, wait);
    }
    av_frame_free(&g_cur);
    dropDevice();
    rel(g_dw);
    rel(g_d2d);
    CoUninitialize();
}

AVPixelFormat pickFormat(AVCodecContext *c, const AVPixelFormat *f) {
    for (const AVPixelFormat *p = f; *p != AV_PIX_FMT_NONE; p++)
        if (*p == AV_PIX_FMT_D3D11 && c->hw_device_ctx) { logf("Dekodierung auf der Grafikkarte, %dx%d", c->width, c->height); return *p; }
    for (const AVPixelFormat *p = f; *p != AV_PIX_FMT_NONE; p++)
        if (!(av_pix_fmt_desc_get(*p)->flags & AV_PIX_FMT_FLAG_HWACCEL)) { logf("Dekodierung auf dem Prozessor, %dx%d", c->width, c->height); return *p; }
    return AV_PIX_FMT_NONE;
}
void closeDecoder() {
    if (!g_dec) return;
    double s = (nowMs() - g_t0) / 1000.0;
    logf("Video beendet: %.1f s, %u Pakete, %u Bilder dekodiert, %u gezeigt, %u Fehler, Dekodierung im Mittel %.2f ms, max. %.1f ms",
         s, g_in, g_out, g_shown, g_err, g_in ? g_decMs / g_in : 0, g_decMax);
    avcodec_free_context(&g_dec);
    av_buffer_unref(&g_hw);
    av_packet_free(&g_pkt);
}
}  // namespace

namespace video {
void start(HWND hwnd) {
    g_wnd = hwnd;
    g_wake = CreateEventW(nullptr, FALSE, FALSE, nullptr);
    g_thread = std::thread(threadMain);
}
void stop() {
    { std::lock_guard<std::mutex> l(g_decMutex); closeDecoder(); }
    g_quit = true;
    SetEvent(g_wake);
    if (g_thread.joinable()) g_thread.join();
}
void resized() { g_resize = true; redraw(); }
void redraw() { if (g_wake) SetEvent(g_wake); }
int hit(POINT p, RECT *r) {
    std::lock_guard<std::mutex> l(g_rectMutex);
    for (auto &h : g_hits) if (PtInRect(&h.first, p)) { if (r) *r = h.first; return h.second; }
    return 0;
}

bool openDecoder(bool hevc) {
    ID3D11Device *dev = nullptr;
    bool hw;
    {
        std::unique_lock<std::mutex> l(g_devMutex);
        if (!g_devCv.wait_for(l, std::chrono::seconds(5), [] { return g_devReady; })) return false;
        dev = g_dev;
        dev->AddRef();
        hw = g_hwVideo && g_set.hwDecode;
    }
    std::lock_guard<std::mutex> l(g_decMutex);
    closeDecoder();
    const AVCodec *c = avcodec_find_decoder(hevc ? AV_CODEC_ID_HEVC : AV_CODEC_ID_H264);
    g_dec = avcodec_alloc_context3(c);
    g_dec->flags |= AV_CODEC_FLAG_LOW_DELAY;
    g_dec->get_format = pickFormat;
    g_dec->thread_type = FF_THREAD_SLICE;
    g_dec->thread_count = hw ? 1 : 4;
    g_dec->extra_hw_frames = 4;
    if (hw && (g_hw = av_hwdevice_ctx_alloc(AV_HWDEVICE_TYPE_D3D11VA))) {
        AVD3D11VADeviceContext *d = (AVD3D11VADeviceContext *)((AVHWDeviceContext *)g_hw->data)->hwctx;
        d->device = dev;                      // Referenz geht an FFmpeg ueber
        dev = nullptr;
        if (av_hwdevice_ctx_init(g_hw) >= 0) g_dec->hw_device_ctx = av_buffer_ref(g_hw);
        else { logf("D3D11VA nicht nutzbar"); av_buffer_unref(&g_hw); }
    }
    rel(dev);
    g_pkt = av_packet_alloc();
    g_in = g_out = g_err = g_shown = 0;
    g_decMs = g_decMax = 0;
    g_vidW = g_vidH = 0;
    g_t0 = nowMs();
    if (avcodec_open2(g_dec, c, nullptr) < 0) { logf("Videodecoder startet nicht"); closeDecoder(); return false; }
    return true;
}
void push(const uint8_t *data, int len) {
    std::lock_guard<std::mutex> l(g_decMutex);
    if (!g_dec || av_new_packet(g_pkt, len) < 0) return;
    memcpy(g_pkt->data, data, len);
    double t = qpc();
    g_in++;
    int r = avcodec_send_packet(g_dec, g_pkt);
    av_packet_unref(g_pkt);
    if (r < 0) {
        if (g_err++ < 5) logf("Dekodierfehler %d", r);
        if (g_err == 20 && !g_out && g_dec->hw_device_ctx) useCpu("Der Grafiktreiber kann den Videostrom nicht dekodieren");
        return;
    }
    for (;;) {
        AVFrame *f = av_frame_alloc();
        if (avcodec_receive_frame(g_dec, f) < 0) { av_frame_free(&f); break; }
        g_out++;
        int w = f->width, h = f->height;
        {
            std::lock_guard<std::mutex> q(g_frameMutex);
            av_frame_free(&g_next);           // nur das neueste Bild zaehlt
            g_next = f;
        }
        if (w != g_vidW || h != g_vidH) {
            g_vidW = w; g_vidH = h;
            PostMessageW(g_wnd, WM_APP_VIDEOSIZE, w, h);
        }
        redraw();
    }
    t = qpc() - t;
    g_decMs += t;
    g_decMax = std::max(g_decMax, t);
}
void closeStream() {
    { std::lock_guard<std::mutex> l(g_decMutex); closeDecoder(); }
    {
        std::lock_guard<std::mutex> l(g_frameMutex);
        av_frame_free(&g_next);
        g_cleared = true;
    }
    redraw();
}
}
