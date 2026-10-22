; CraftCrew's Windows installer (NSIS 3): `cargo xtask bundle --windows --dist` builds it with
; makensis (`brew install makensis`, `apt install nsis`) into dist/CraftCrew-windows-x64-setup.exe.
;
; For this user only (no administrator): the programs go to %LOCALAPPDATA%\Programs\CraftCrew,
; that folder onto the user's PATH (so `craftcrew` works in a new Command Prompt), CraftCrew into
; the Start menu and onto the desktop, and an entry into Settings > Apps. The uninstaller undoes it
; and leaves the user's data (%USERPROFILE%\.craftcrew, %USERPROFILE%\CraftCrew) alone.
;
; makensis /DVERSION=<x.y.z> /DSRC=<folder with the programs> /DICON=<.ico> /DOUT=<setup.exe>
;          [/DSIGN=<script that signs the file it is given in place>]

Unicode true
SetCompressor /SOLID lzma

!include "MUI2.nsh"
!include "StrFunc.nsh"
${StrStr}
${UnStrRep}

!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\CraftCrew"
; The longest PATH this script reads safely (NSIS strings hold 1024 characters).
!define PATH_MAX 1000

Name "CraftCrew ${VERSION}"
; The uninstaller is written while the installer is built: signed then, like the programs.
!ifdef SIGN
  !uninstfinalize '"${SIGN}" "%1"' = 0
!endif
OutFile "${OUT}"
InstallDir "$LOCALAPPDATA\Programs\CraftCrew"
RequestExecutionLevel user

!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"
!define MUI_FINISHPAGE_RUN "$INSTDIR\craftcrew-app.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Open CraftCrew"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

; A daemon of an earlier install holds its program open: stop it first.
!macro StopDaemon
  IfFileExists "$INSTDIR\craftcrew.exe" 0 +2
    nsExec::Exec '"$INSTDIR\craftcrew.exe" daemon --stop'
!macroend

Section "CraftCrew"
  !insertmacro StopDaemon
  SetOutPath "$INSTDIR"
  File "${SRC}\craftcrew-app.exe"
  File "${SRC}\craftcrew.exe"
  File "${SRC}\README.txt"
  WriteUninstaller "$INSTDIR\uninstall.exe"

  CreateShortcut "$SMPROGRAMS\CraftCrew.lnk" "$INSTDIR\craftcrew-app.exe"
  CreateShortcut "$DESKTOP\CraftCrew.lnk" "$INSTDIR\craftcrew-app.exe"

  ; The folder onto the user's PATH, once.
  ReadRegStr $0 HKCU "Environment" "Path"
  StrLen $1 $0
  IntCmp $1 ${PATH_MAX} 0 0 path_too_long
  ${StrStr} $2 ";$0;" ";$INSTDIR;"
  StrCmp $2 "" 0 path_done
  StrCmp $0 "" 0 +3
    StrCpy $0 "$INSTDIR"
    Goto +2
    StrCpy $0 "$0;$INSTDIR"
  WriteRegExpandStr HKCU "Environment" "Path" "$0"
  SendMessage ${HWND_BROADCAST} ${WM_SETTINGCHANGE} 0 "STR:Environment" /TIMEOUT=5000
  Goto path_done
  path_too_long:
    MessageBox MB_OK|MB_ICONINFORMATION "Your PATH is too long for this installer to change safely. To type craftcrew in a Command Prompt, add $INSTDIR to PATH yourself."
  path_done:

  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "CraftCrew"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\craftcrew-app.exe"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  !insertmacro StopDaemon
  Delete "$INSTDIR\craftcrew-app.exe"
  Delete "$INSTDIR\craftcrew.exe"
  Delete "$INSTDIR\README.txt"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\CraftCrew.lnk"
  Delete "$DESKTOP\CraftCrew.lnk"

  ; The folder off the user's PATH: ";<path>;" without ";<folder>;", then the outer ";" dropped.
  ReadRegStr $0 HKCU "Environment" "Path"
  StrLen $1 $0
  IntCmp $1 ${PATH_MAX} 0 0 unpath_done
  ${UnStrRep} $0 ";$0;" ";$INSTDIR;" ";"
  StrCpy $0 $0 "" 1
  StrCpy $0 $0 -1
  WriteRegExpandStr HKCU "Environment" "Path" "$0"
  SendMessage ${HWND_BROADCAST} ${WM_SETTINGCHANGE} 0 "STR:Environment" /TIMEOUT=5000
  unpath_done:

  DeleteRegKey HKCU "${UNINSTALL_KEY}"
SectionEnd
