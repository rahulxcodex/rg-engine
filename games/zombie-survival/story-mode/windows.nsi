Unicode true
Name "Second Bell — West Road"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\Second Bell"
RequestExecutionLevel user
SetCompressor /FINAL zlib
ShowInstDetails nevershow
!include "MUI2.nsh"
!define MUI_FINISHPAGE_RUN "$INSTDIR\Second Bell.exe"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
Section "Second Bell"
  SetOutPath "$INSTDIR"
  File /r "${PAYLOAD}/*"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Second Bell.lnk" "$INSTDIR\Second Bell.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\SecondBell" "DisplayName" "Second Bell — West Road"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\SecondBell" "UninstallString" '"$INSTDIR\Uninstall.exe"'
SectionEnd
Section "Uninstall"
  Delete "$SMPROGRAMS\Second Bell.lnk"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\SecondBell"
  !include "${UNINSTALL_FILES}"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
