Target amd64-unicode
Unicode true
!include MUI2.nsh
Name "Handyspiegel"
OutFile "${OUT}"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\Handyspiegel"
SetCompressor /SOLID lzma
!define MUI_ICON "../res/app.ico"
!define MUI_UNICON "../res/app.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\Handyspiegel.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Handyspiegel starten"
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "German"
VIProductVersion "${VER}.0"
VIAddVersionKey /LANG=1031 "ProductName" "Handyspiegel"
VIAddVersionKey /LANG=1031 "FileDescription" "Handyspiegel Setup"
VIAddVersionKey /LANG=1031 "FileVersion" "${VER}"
VIAddVersionKey /LANG=1031 "LegalCopyright" "GPL-3.0"
!define UN "Software\Microsoft\Windows\CurrentVersion\Uninstall\Handyspiegel"

!macro CloseApp
  FindWindow $0 "HandyspiegelFenster"
  StrCmp $0 0 +4
  SendMessage $0 ${WM_COMMAND} 129 0 /TIMEOUT=3000   ; Menuepunkt "Beenden"
  Sleep 1500
  Goto -4
!macroend

Section "Handyspiegel" S1
  SectionIn RO
  !insertmacro CloseApp
  SetOutPath "$INSTDIR"
  File "${EXE}"
  File "/oname=Lizenz.txt" "../LICENSE"
  WriteUninstaller "$INSTDIR\Deinstallieren.exe"
  CreateShortcut "$SMPROGRAMS\Handyspiegel.lnk" "$INSTDIR\Handyspiegel.exe"
  WriteRegStr HKCU "${UN}" "DisplayName" "Handyspiegel"
  WriteRegStr HKCU "${UN}" "DisplayIcon" "$INSTDIR\Handyspiegel.exe"
  WriteRegStr HKCU "${UN}" "Publisher" "Kai Kleber"
  WriteRegStr HKCU "${UN}" "UninstallString" '"$INSTDIR\Deinstallieren.exe"'
  WriteRegDWORD HKCU "${UN}" "NoModify" 1
  WriteRegDWORD HKCU "${UN}" "NoRepair" 1
SectionEnd
Section "Verknüpfung auf dem Desktop" S2
  CreateShortcut "$DESKTOP\Handyspiegel.lnk" "$INSTDIR\Handyspiegel.exe"
SectionEnd
Section "Uninstall"
  !insertmacro CloseApp
  Delete "$INSTDIR\Handyspiegel.exe"
  Delete "$INSTDIR\Handyspiegel.exe.alt"
  Delete "$INSTDIR\Lizenz.txt"
  Delete "$INSTDIR\Deinstallieren.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Handyspiegel.lnk"
  Delete "$DESKTOP\Handyspiegel.lnk"
  DeleteRegKey HKCU "${UN}"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Handyspiegel"
SectionEnd
