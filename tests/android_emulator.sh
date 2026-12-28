#!/bin/bash
# Spiegelt ein echtes Android (Emulator) mit der Windows-.exe unter Wine und vergleicht das Bild.
set -u
ADB=$ANDROID_HOME/platform-tools/adb; export DISPLAY=:9 WINEPREFIX=$HOME/wp WINEDEBUG=-all WINEARCH=win64
Xvfb :9 -screen 0 1600x1000x24 >/dev/null 2>&1 & sleep 2
WINE=$(command -v wine64 || echo /usr/lib/wine/wine64); timeout 120 $WINE wineboot -i >/dev/null 2>&1
$ADB shell cmd uimode night no >/dev/null
for i in $(seq 30); do $ADB shell am start -a android.settings.SETTINGS >/dev/null; sleep 4; $ADB shell dumpsys window | grep -q 'mCurrentFocus.*ettings' && break; done; sleep 3
$WINE "$1" --test --android emulator-5554 >/dev/null 2>&1 &
LOG="$WINEPREFIX/drive_c/users/$USER/AppData/Roaming/Handyspiegel/protokoll.txt"
for i in $(seq 60); do grep -q "Bildgr" "$LOG" 2>/dev/null && break; sleep 1; done
fail=0
vergleich() {
  sleep 8; $ADB exec-out screencap -p > roh.png; convert roh.png -bordercolor black -border 1 -fuzz 1% -trim +repage soll.png; import -window root voll.png
  convert voll.png -bordercolor black -crop 1600x930+0+70 +repage -fuzz 1% -trim +repage ist.png
  G=$(identify -format '%wx%h' ist.png); convert soll.png -resize "$G!" soll2.png
  R=$(compare -metric RMSE ist.png soll2.png null: 2>&1 | sed 's/.*(\(.*\))/\1/'); echo "$1: Bild $G, Android $(identify -format '%wx%h' soll.png), Abweichung $R"
  convert ist.png soll2.png +append -resize 700x500 -quality 60 b.jpg; echo "BILD-$1 $(base64 -w0 b.jpg)"
  awk "BEGIN{exit !($R<0.12)}" || fail=1
}
vergleich hochkant; H=$G
$ADB shell settings put system accelerometer_rotation 0; $ADB shell settings put system user_rotation 1
vergleich quer
$ADB shell input keyevent KEYCODE_HOME; $ADB emu kill >/dev/null 2>&1; sleep 14
echo "--- Protokoll"; cat "$LOG"
grep -q "nicht mehr erreichbar\|Video beendet" "$LOG" || fail=1
[ "$(grep -c . <<<"$H")" = 1 ] && [ "${H#*x}" -gt 800 ] || { echo "Fenster hat sich nicht angepasst: $H"; fail=1; }
exit $fail
