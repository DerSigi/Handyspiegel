#!/bin/bash
# Laedt adb und den scrcpy-Server und baut FFmpeg (nur H.264/HEVC/AAC/ALAC), OpenSSL (libcrypto) und libplist statisch fuer Windows x64.
# Aufruf: ./deps.sh ZIELORDNER    (Ubuntu 24.04, Paket mingw-w64)
set -euo pipefail
P=$(realpath -m "$1"); H=x86_64-w64-mingw32; W=$(mktemp -d); mkdir -p "$P/lib/pkgconfig"; cd "$W"
git clone -q --depth 1 -b n7.1.1 https://github.com/FFmpeg/FFmpeg.git ffmpeg
git clone -q --depth 1 -b openssl-3.5.4 https://github.com/openssl/openssl.git openssl
git clone -q -b 2.7.0 https://github.com/libimobiledevice/libplist.git libplist
(cd libplist; NOCONFIGURE=1 ./autogen.sh
 ./configure --host=$H --prefix="$P" --enable-static --disable-shared --without-cython CC=$H-gcc-posix CXX=$H-g++-posix
 for d in libcnary src; do make -j"$(nproc)" -C $d; make -C $d install; done; make -C include install)
(cd ffmpeg; ./configure --prefix="$P" --cross-prefix=$H- --cc=$H-gcc-posix --cxx=$H-g++-posix --arch=x86_64 --target-os=mingw32 \
   --enable-cross-compile --pkg-config=pkg-config --disable-everything --disable-programs --disable-doc --disable-network \
   --disable-avformat --disable-avdevice --disable-avfilter --disable-swscale --disable-swresample --disable-postproc \
   --disable-autodetect --enable-w32threads --enable-d3d11va --enable-dxva2 --enable-decoder=h264,hevc,aac,alac \
   --enable-parser=h264,hevc,aac --enable-hwaccel=h264_d3d11va,h264_d3d11va2,hevc_d3d11va,hevc_d3d11va2 --enable-static --disable-shared
 make -j"$(nproc)"; make install)
(cd openssl; ./Configure mingw64 --cross-compile-prefix=$H- CC=gcc-posix --prefix="$P" --libdir=lib no-shared no-tests no-apps no-docs \
   no-engine no-dso no-module no-legacy no-dtls no-ssl3 no-comp
 make -j"$(nproc)" build_libs; make install_dev)
# Android: adb und der scrcpy-Server aus dem offiziellen Release (Version auch in src/android.cpp)
mkdir -p "$P/android"
curl -fsSL -o scrcpy.zip https://github.com/Genymobile/scrcpy/releases/download/v5.2/scrcpy-win64-v5.2.zip
echo "f5f70ed1f7fa09577f1b6d79743623bfd52f325c5e4d3c37eec6771d8234e0fa  scrcpy.zip" | sha256sum -c -
unzip -qoj scrcpy.zip '*/adb.exe' '*/AdbWinApi.dll' '*/AdbWinUsbApi.dll' '*/scrcpy-server' -d "$P/android"
rm -rf "$W"
