// AAC-ELD/AAC/ALAC dekodieren und ueber WASAPI ausgeben.
#include "app.h"
#include <audioclient.h>
#include <avrt.h>
#include <mmdeviceapi.h>
#include <algorithm>
#include <cmath>
#include <thread>
extern "C" {
#include <libavcodec/avcodec.h>
#include <libavutil/channel_layout.h>
}
#ifndef AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM
#define AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM 0x80000000
#endif
#ifndef AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY
#define AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY 0x08000000
#endif

namespace {
const int MAXRATE = 48000;
std::atomic<int> g_rate{44100};
std::atomic<bool> g_full{false};               // Android regelt die Lautstaerke selbst
AVCodecContext *g_dec;
AVFrame *g_frame;
AVPacket *g_pkt;
std::mutex g_decMutex, g_ringMutex;
std::vector<float> g_ring(MAXRATE * 2 * 4);      // 4 s Stereo
size_t g_read, g_fill;                        // in Stereo-Frames
size_t g_target = 3087;
bool g_priming = true;
double g_frac;
std::atomic<float> g_db{-8.0f};
std::atomic<bool> g_run{false}, g_exit{false};
std::thread g_thread;
HANDLE g_wake;
unsigned g_underruns, g_packets, g_errors, g_drops, g_fillN;
double g_fillSum;

size_t cap() { return g_ring.size() / 2; }

void ringPush(const float *s, int n) {
    std::lock_guard<std::mutex> l(g_ringMutex);
    for (int i = 0; i < n && g_fill < cap(); i++, g_fill++) {
        size_t w = (g_read + g_fill) % cap();
        g_ring[w * 2] = s[i * 2];
        g_ring[w * 2 + 1] = s[i * 2 + 1];
    }
}

// Liest n Frames; gleicht Uhrendrift durch minimales Resampling (max. 0,2 %) aus.
void ringPull(float *out, int n) {
    static float gain = 0;
    static double avg = 0;
    const int RATE = g_rate;
    float db = g_full ? 0.0f : g_db.load();
    float want = g_set.muted || db <= -29.9f ? 0.0f : powf(10.0f, db / 20.0f);
    std::lock_guard<std::mutex> l(g_ringMutex);
    if (g_priming) {
        if (g_fill < g_target) { std::fill(out, out + n * 2, 0.0f); return; }
        g_priming = false;
        size_t extra = g_fill - g_target;     // beim Oeffnen des Geraets Aufgelaufenes verwerfen
        g_read = (g_read + extra) % cap();
        g_fill -= extra;
        avg = (double)g_fill;
    }
    if (g_fill > g_target + RATE / 10) {      // Stau nach WLAN-Aussetzer verwerfen
        g_drops++;
        size_t drop = g_fill - g_target;
        g_read = (g_read + drop) % cap();
        g_fill -= drop;
        avg = (double)g_fill;
    }
    avg += ((double)g_fill - avg) * 0.02;
    double step = 1.0 + std::clamp((avg - (double)g_target) / RATE * 0.05, -0.002, 0.002);
    g_fillSum += (double)g_fill;
    g_fillN++;
    for (int i = 0; i < n; i++) {
        if (g_fill < 2) {
            std::fill(out + i * 2, out + n * 2, 0.0f);
            g_priming = true;
            g_underruns++;
            return;
        }
        size_t a = g_read, b = (g_read + 1) % cap();
        float t = (float)g_frac;
        gain += (want - gain) * 0.002f;
        out[i * 2] = (g_ring[a * 2] * (1 - t) + g_ring[b * 2] * t) * gain;
        out[i * 2 + 1] = (g_ring[a * 2 + 1] * (1 - t) + g_ring[b * 2 + 1] * t) * gain;
        g_frac += step;
        while (g_frac >= 1.0 && g_fill) { g_frac -= 1.0; g_read = (g_read + 1) % cap(); g_fill--; }
    }
}

template <class T> struct Com {
    T *p = nullptr;
    ~Com() { if (p) p->Release(); }
    T **operator&() { return &p; }
    T *operator->() { return p; }
};

std::wstring defaultId(IMMDeviceEnumerator *en) {
    Com<IMMDevice> d;
    LPWSTR id = nullptr;
    std::wstring s;
    if (SUCCEEDED(en->GetDefaultAudioEndpoint(eRender, eConsole, &d)) && SUCCEEDED(d->GetId(&id))) s = id;
    CoTaskMemFree(id);
    return s;
}

// Spielt, bis gestoppt wird oder das Ausgabegeraet wechselt.
bool playOnce(IMMDeviceEnumerator *en) {
    std::wstring id = defaultId(en);
    if (id.empty()) return false;
    Com<IMMDevice> dev;
    Com<IAudioClient> client;
    Com<IAudioRenderClient> render;
    if (FAILED(en->GetDevice(id.c_str(), &dev)) ||
        FAILED(dev->Activate(__uuidof(IAudioClient), CLSCTX_ALL, nullptr, (void **)&client)))
        return false;
    WAVEFORMATEX f = {};
    f.wFormatTag = WAVE_FORMAT_IEEE_FLOAT;
    f.nChannels = 2;
    const int rate = g_rate;
    f.nSamplesPerSec = rate;
    f.wBitsPerSample = 32;
    f.nBlockAlign = 8;
    f.nAvgBytesPerSec = rate * 8;
    HRESULT hr = client->Initialize(AUDCLNT_SHAREMODE_SHARED,
        AUDCLNT_STREAMFLAGS_EVENTCALLBACK | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
        300000, 0, &f, nullptr);
    if (FAILED(hr)) { logf("Audioausgabe nicht verfügbar (0x%08lx)", (unsigned long)hr); return false; }
    HANDLE ev = CreateEventW(nullptr, FALSE, FALSE, nullptr);
    UINT32 size = 0;
    client->SetEventHandle(ev);
    client->GetBufferSize(&size);
    bool ok = SUCCEEDED(client->GetService(__uuidof(IAudioRenderClient), (void **)&render)) && SUCCEEDED(client->Start());
    if (ok) logf("Audioausgabe läuft, Puffer %u Samples", size);
    uint64_t check = nowMs();
    while (ok && g_run && !g_exit && rate == g_rate) {
        WaitForSingleObject(ev, 200);
        UINT32 pad = 0;
        if (FAILED(client->GetCurrentPadding(&pad))) break;
        UINT32 n = size - pad;
        BYTE *buf;
        if (n) {
            if (FAILED(render->GetBuffer(n, &buf))) break;
            ringPull((float *)buf, (int)n);
            render->ReleaseBuffer(n, 0);
        }
        if (nowMs() - check > 1000) {
            check = nowMs();
            if (defaultId(en) != id) { logf("Standard-Audiogerät gewechselt"); break; }
        }
    }
    client->Stop();
    CloseHandle(ev);
    return ok;
}

void threadMain() {
    CoInitializeEx(nullptr, COINIT_MULTITHREADED);
    DWORD idx = 0;
    HANDLE task = AvSetMmThreadCharacteristicsW(L"Pro Audio", &idx);
    {
        Com<IMMDeviceEnumerator> en;
        CoCreateInstance(__uuidof(MMDeviceEnumerator), nullptr, CLSCTX_ALL, __uuidof(IMMDeviceEnumerator), (void **)&en);
        while (!g_exit) {
            if (!g_run || !en.p) { WaitForSingleObject(g_wake, 1000); continue; }
            if (!playOnce(en.p)) WaitForSingleObject(g_wake, 1000);
        }
    }
    if (task) AvRevertMmThreadCharacteristics(task);
    CoUninitialize();
}

bool g_pcm;
void closeDecoder() {
    if (!g_dec && !g_pcm) return;
    g_pcm = false;
    logf("Ton beendet: %u Pakete, %u Dekodierfehler, %u Unterläufe, %u Stauabbauten, Puffer im Mittel %.0f ms",
         g_packets, g_errors, g_underruns, g_drops, g_fillN ? g_fillSum / g_fillN * 1000 / g_rate : 0);
    avcodec_free_context(&g_dec);
    av_frame_free(&g_frame);
    av_packet_free(&g_pkt);
}
}  // namespace

namespace audio {
static void begin(int rate, int bufferMs) {
    {
        std::lock_guard<std::mutex> r(g_ringMutex);
        g_rate = rate;
        g_target = (size_t)rate * bufferMs / 1000;
        g_fill = 0;
        g_priming = true;
    }
    if (!g_wake) g_wake = CreateEventW(nullptr, FALSE, FALSE, nullptr);
    g_run = true;
    if (!g_thread.joinable()) g_thread = std::thread(threadMain);
    SetEvent(g_wake);
}
void open(int ct) {
    std::lock_guard<std::mutex> l(g_decMutex);
    closeDecoder();
    const int RATE = 44100;
    static const uint8_t ELD[] = {0xf8, 0xe8, 0x50, 0x00}, LC[] = {0x12, 0x10};
    static const uint8_t ALAC[] = {0, 0, 0, 0x24, 'a', 'l', 'a', 'c', 0, 0, 0, 0, 0, 0, 1, 0x60, 0, 0x10, 0x28, 0x0a,
                                   0x0e, 0x02, 0, 0xff, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xac, 0x44};
    const uint8_t *x = ct == 2 ? ALAC : ct == 4 ? LC : ELD;
    int xl = ct == 2 ? (int)sizeof ALAC : ct == 4 ? (int)sizeof LC : (int)sizeof ELD;
    const AVCodec *c = avcodec_find_decoder(ct == 2 ? AV_CODEC_ID_ALAC : AV_CODEC_ID_AAC);
    g_dec = avcodec_alloc_context3(c);
    g_dec->extradata = (uint8_t *)av_mallocz(xl + AV_INPUT_BUFFER_PADDING_SIZE);
    memcpy(g_dec->extradata, x, xl);
    g_dec->extradata_size = xl;
    g_dec->sample_rate = RATE;
    av_channel_layout_default(&g_dec->ch_layout, 2);
    g_frame = av_frame_alloc();
    g_pkt = av_packet_alloc();
    g_packets = g_errors = g_underruns = g_drops = g_fillN = 0;
    g_fillSum = 0;
    g_full = false;
    if (avcodec_open2(g_dec, c, nullptr) < 0) { logf("Audiodecoder für Typ %d startet nicht", ct); closeDecoder(); return; }
    begin(RATE, ct == 8 ? 70 : 400);          // Spiegeln: wenig Verzoegerung; reine Musik: grosszuegig
}
void openPcm(int rate) {
    std::lock_guard<std::mutex> l(g_decMutex);
    closeDecoder();
    g_pcm = true;
    g_packets = g_errors = g_underruns = g_drops = g_fillN = 0;
    g_fillSum = 0;
    g_full = true;
    begin(rate, 80);
}
void pushPcm(const int16_t *s, int n) {
    std::lock_guard<std::mutex> l(g_decMutex);
    if (!g_pcm) return;
    g_packets++;
    static thread_local std::vector<float> out;
    out.resize((size_t)n * 2);
    for (int i = 0; i < n * 2; i++) out[i] = s[i] / 32768.0f;
    ringPush(out.data(), n);
}
void push(const uint8_t *data, int len) {
    std::lock_guard<std::mutex> l(g_decMutex);
    if (!g_dec || av_new_packet(g_pkt, len) < 0) return;
    memcpy(g_pkt->data, data, len);
    g_packets++;
    int r = avcodec_send_packet(g_dec, g_pkt);
    av_packet_unref(g_pkt);
    if (r < 0) { g_errors++; return; }
    static thread_local std::vector<float> out;
    while (avcodec_receive_frame(g_dec, g_frame) >= 0) {
        int n = g_frame->nb_samples, ch = std::max(1, g_frame->ch_layout.nb_channels);
        out.resize((size_t)n * 2);
        for (int c = 0; c < 2; c++) {
            int s = c < ch ? c : 0;
            if (g_frame->format == AV_SAMPLE_FMT_FLTP)
                for (int i = 0; i < n; i++) out[i * 2 + c] = ((float *)g_frame->extended_data[s])[i];
            else if (g_frame->format == AV_SAMPLE_FMT_S16P)
                for (int i = 0; i < n; i++) out[i * 2 + c] = ((int16_t *)g_frame->extended_data[s])[i] / 32768.0f;
            else
                std::fill(out.begin(), out.end(), 0.0f);
        }
        ringPush(out.data(), n);
    }
}
void flush() {
    std::lock_guard<std::mutex> l(g_ringMutex);
    g_fill = 0;
    g_priming = true;
}
void stop() {
    g_run = false;
    std::lock_guard<std::mutex> l(g_decMutex);
    closeDecoder();
}
void shutdown() {
    stop();
    g_exit = true;
    if (g_wake) SetEvent(g_wake);
    if (g_thread.joinable()) g_thread.join();
}
void setVolumeDb(float db) { g_db = std::clamp(db, -30.0f, 0.0f); }
double volumeDb() { return g_db; }
}
