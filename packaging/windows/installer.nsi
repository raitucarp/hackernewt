; HackerNewt per-user installer (no administrator rights needed).
; Build with packaging/windows/build.ps1, or:
;   makensis /DVERSION=0.1.0 packaging/windows/installer.nsi
; Optional defines:
;   NUMVERSION  numeric x.y.z for the file version (default: VERSION; the
;               build script strips any "-beta.1"-style suffix)
;   BINDIR      folder holding hackernewt.exe (default: target\release; use
;               target\<triple>\release for a --target build)

Unicode true
!include "MUI2.nsh"

!ifndef VERSION
  !define VERSION "0.1.0"
!endif
!ifndef NUMVERSION
  !define NUMVERSION "${VERSION}"
!endif
!define APP "HackerNewt"
!define EXE "hackernewt.exe"
!define ROOT "..\.."
!ifndef BINDIR
  !define BINDIR "${ROOT}\target\release"
!endif
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP}"

Name "${APP}"
OutFile "${ROOT}\target\dist\${APP}-${VERSION}-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\${APP}"
InstallDirRegKey HKCU "Software\${APP}" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma

VIProductVersion "${NUMVERSION}.0"
VIAddVersionKey "ProductName" "${APP}"
VIAddVersionKey "FileDescription" "${APP} installer"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "CompanyName" "raitucarp"
VIAddVersionKey "LegalCopyright" "MIT License - made by @raitucarp"

!define MUI_ICON "${ROOT}\crates\hackernewt\assets\windows\hackernewt.ico"
!define MUI_UNICON "${ROOT}\crates\hackernewt\assets\windows\hackernewt.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\${EXE}"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Section "Install"
  SetOutPath "$INSTDIR"
  File "${BINDIR}\${EXE}"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\${APP}.lnk" "$INSTDIR\${EXE}"
  CreateShortcut "$DESKTOP\${APP}.lnk" "$INSTDIR\${EXE}"
  WriteRegStr HKCU "Software\${APP}" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${APP}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "raitucarp"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "URLInfoAbout" "https://raitucarp.name"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "HelpLink" "https://github.com/raitucarp"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\${EXE}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\${EXE}"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${APP}.lnk"
  Delete "$DESKTOP\${APP}.lnk"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  DeleteRegKey HKCU "Software\${APP}"
  ; The cache and your themes in %LOCALAPPDATA%\HackerNewt are kept.
SectionEnd
