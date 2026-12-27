cmake_minimum_required(VERSION 3.20)
file(READ VERSION APP_VERSION)
string(STRIP "${APP_VERSION}" APP_VERSION)
project(Handyspiegel VERSION ${APP_VERSION} LANGUAGES C CXX RC)
set(CMAKE_CXX_STANDARD 17)
set(DEPS "" CACHE PATH "Vorgebaute Bibliotheken (FFmpeg, OpenSSL, libplist)")

file(GLOB CORE core/*.c core/mdnsd/*.c core/playfair/*.c core/fairplay_v2/*.c core/llhttp/*.c)
add_library(airplay STATIC ${CORE})
target_include_directories(airplay PUBLIC core core/playfair core/fairplay_v2 core/llhttp ${DEPS}/include)
target_compile_definitions(airplay PUBLIC NOHOLD LIBPLIST_STATIC PLIST_210 PLIST_230 OPENSSL_API_COMPAT=0x10101000L
  PRIVATE STANDALONE __STDC_CONSTANT_MACROS __STDC_LIMIT_MACROS TARGET_POSIX _LARGEFILE64_SOURCE _FILE_OFFSET_BITS=64 __USE_MINGW_ANSI_STDIO=1)
target_compile_options(airplay PRIVATE -O2 -w)

add_executable(Handyspiegel WIN32 src/main.cpp src/util.cpp src/video.cpp src/audio.cpp src/airplay.cpp src/firewall.cpp src/update.cpp src/austausch.cpp src/android.cpp src/qrcodegen.cpp res/app.rc)
set_source_files_properties(res/app.rc PROPERTIES OBJECT_DEPENDS "${CMAKE_SOURCE_DIR}/res/seite.html")
string(REPLACE "." "," VC "${APP_VERSION}")
set_source_files_properties(res/app.rc PROPERTIES COMPILE_OPTIONS "-I${DEPS}/android;-DVER_COMMA=${VC},0;-DVER_STR=\\\"${APP_VERSION}\\\"")
target_compile_definitions(Handyspiegel PRIVATE UNICODE _UNICODE _WIN32_WINNT=0x0A00 WINVER=0x0A00 NTDDI_VERSION=0x0A000006
  APP_VERSION="${APP_VERSION}" APP_VERSION_W=L"${APP_VERSION}")
target_compile_options(Handyspiegel PRIVATE -O2 -Wall -Wno-unknown-pragmas)
target_link_libraries(Handyspiegel PRIVATE airplay
  ${DEPS}/lib/libplist-2.0.a ${DEPS}/lib/libavcodec.a ${DEPS}/lib/libavutil.a ${DEPS}/lib/libcrypto.a
  windowscodecs d3d11 dxgi d3dcompiler_47 d2d1 dwrite dwmapi avrt winhttp bcrypt iphlpapi ws2_32 crypt32 comctl32 shell32 ole32 oleaut32 uuid gdi32 user32 advapi32 shlwapi)
target_link_options(Handyspiegel PRIVATE -municode -static -s -Wl,--dynamicbase,--nxcompat,--high-entropy-va)
