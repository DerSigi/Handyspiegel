# Handyspiegel

AirPlay-Empfänger für Windows: spiegelt den Bildschirm von iPhone, iPad oder Mac mit Ton auf den PC. Auf dem iPhone muss nichts installiert werden.

![Symbol](res/icon.png)

## Benutzen

1. `Handyspiegel-Setup.exe` aus den [Releases](../../releases/latest) starten und die Firewall-Freigabe bestätigen.
2. iPhone und PC ins selbe Netz bringen.
3. Auf dem iPhone: Kontrollzentrum → **Bildschirmsynchronisierung** → Name des PCs.

| Aktion | Bedienung |
|---|---|
| Optionen | Rechtsklick |
| Vollbild | F11 oder Doppelklick, zurück mit Esc |
| Immer im Vordergrund | Strg+T |
| Ton aus/an | M |

## Funktionen

- 1080p mit 60 Bildern/s (H.264), wahlweise 1440p oder 4K (HEVC, neuere Geräte)
- Dekodierung auf der Grafikkarte (D3D11VA), Rückfall auf den Prozessor
- Fenster folgt dem Drehen des iPhones
- Optionaler Code für neue Geräte
- Aktualisiert sich selbst über GitHub-Releases (SHA-256-geprüft)

Nicht möglich: DRM-geschützte Videos (Netflix, Disney+ usw.), sie bleiben beim Spiegeln schwarz. Den PC zum Steuern des iPhones nutzen geht über AirPlay ebenfalls nicht.

## Fehlersuche

- **PC taucht nicht auf:** Optionen → Einstellungen → Firewall-Freigabe. Gast-WLAN, Client-Isolation im Access Point oder ein VPN auf dem PC blockieren die Suche oft.
- **Protokoll:** Optionen → Einstellungen → Protokoll öffnen. Ausführlich mit `Handyspiegel.exe --debug`.

## Bauen

Ubuntu 24.04 mit `mingw-w64 nsis nasm ninja-build cmake autoconf automake libtool pkg-config`:

```bash
./deps.sh "$PWD/deps"
./build.sh deps
```

Neue Version: `VERSION` ändern, committen, dann auf GitHub ein Release mit Tag `vX.Y.Z` anlegen (oder den Tag pushen). Der Workflow baut beide .exe-Dateien und hängt sie an, laufende Installationen aktualisieren sich.

`tests/fake_iphone.py` simuliert ein iPhone mit vollständigem Handshake und verschlüsseltem Strom.

## Lizenz

GPL-3.0. Der AirPlay-Kern in `core/` stammt aus [UxPlay](https://github.com/FDH2/UxPlay) (dort gelten zusätzlich die Lizenzhinweise in den Dateien) und wurde für Windows angepasst: Zeitlimits der Videoverbindung, Auswahl des Netzwerkadapters, eigener mDNS-Hostname. Enthalten sind außerdem FFmpeg (LGPL-2.1+), OpenSSL (Apache-2.0) und libplist (LGPL-2.1+). Kein Produkt von Apple.
