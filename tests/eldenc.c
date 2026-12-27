// stdin: s16le stereo 44100 -> stdout: [u16 Laenge][AAC-ELD-Rohframe] ...
#include <fdk-aac/aacenc_lib.h>
#include <stdio.h>
int main(void) {
    HANDLE_AACENCODER h; aacEncOpen(&h, 0, 2);
    aacEncoder_SetParam(h, AACENC_AOT, 39); aacEncoder_SetParam(h, AACENC_SAMPLERATE, 44100);
    aacEncoder_SetParam(h, AACENC_CHANNELMODE, MODE_2); aacEncoder_SetParam(h, AACENC_BITRATE, 128000);
    aacEncoder_SetParam(h, AACENC_TRANSMUX, 0); aacEncoder_SetParam(h, AACENC_GRANULE_LENGTH, 480);
    if (aacEncEncode(h, 0, 0, 0, 0)) return 1;
    AACENC_InfoStruct i; aacEncInfo(h, &i);
    fprintf(stderr, "frame %u conf", i.frameLength); for (unsigned k = 0; k < i.confSize; k++) fprintf(stderr, " %02x", i.confBuf[k]); fputc('\n', stderr);
    short in[960]; unsigned char out[4096];
    while (fread(in, 4, 480, stdin) == 480) {
        void *ip = in, *op = out; int ii = IN_AUDIO_DATA, oi = OUT_BITSTREAM_DATA, is = sizeof in, os = sizeof out, ie = 2, oe = 1;
        AACENC_BufDesc ib = {1, &ip, &ii, &is, &ie}, ob = {1, &op, &oi, &os, &oe}; AACENC_InArgs a = {960, 0}; AACENC_OutArgs o;
        if (aacEncEncode(h, &ib, &ob, &a, &o)) return 2;
        if (o.numOutBytes) { putchar(o.numOutBytes >> 8); putchar(o.numOutBytes & 255); fwrite(out, 1, o.numOutBytes, stdout); }
    }
    return 0;
}
