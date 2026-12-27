; Mullion's installer: Mullion.exe (the suite's tray icon, sign-in entry and settings) and the apps
; you tick, all in one folder, %LOCALAPPDATA%\Mullion, with one Start menu entry and one entry in
; Installed apps. Mullion starts the apps from there with --mullion (core/src/suite.rs), so none of
; them has a tray icon, sign-in entry or uninstaller of its own. Each app's own installer is still
; in the release, for anyone who wants just that one.
; The release workflow builds it after the apps, with:
;   makensis /DVERSION=0.3.0 /DBIN=<folder with the release exes> /DOUTFILE=<exe> mullion.nsi

Unicode true
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "Sections.nsh"
!include "FileFunc.nsh"
!include "WordFunc.nsh"

!define UNINST "Software\Microsoft\Windows\CurrentVersion\Uninstall"
!define RUN "Software\Microsoft\Windows\CurrentVersion\Run"
!define APPROVED "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"
; The WebView2 runtime's id with Edge's updater, which records the version it installed.
!define WEBVIEW2 "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"

Name "Mullion"
OutFile "${OUTFILE}"

; The apps an update brings that the installed Mullion didn't have yet, one per line.
Var NewApps
; An app Mullion's Get it asked for (/add=<App>): ticked, whatever the installed Mullion had.
Var AddApp
InstallDir "$LOCALAPPDATA\Mullion"
; Everything installs per user, so it needs no admin rights.
RequestExecutionLevel user
BrandingText "Mullion ${VERSION}"
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Mullion"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "FileDescription" "Mullion setup"
VIAddVersionKey "CompanyName" "Aduneer"
VIAddVersionKey "LegalCopyright" "Copyright (c) 2026 Aduneer. MIT License."

!define MUI_ICON "..\apps\mullion\src-tauri\icons\icon.ico"
!define MUI_UNICON "..\apps\mullion\src-tauri\icons\icon.ico"
; The pictures: apps\mullion\tools\preview\shots.ps1 -Installer draws them.
!define MUI_WELCOMEFINISHPAGE_BITMAP "sidebar.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "sidebar.bmp"
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_RIGHT
!define MUI_HEADERIMAGE_BITMAP "header.bmp"
!define MUI_HEADERIMAGE_UNBITMAP "header.bmp"
!define MUI_COMPONENTSPAGE_SMALLDESC
!define MUI_WELCOMEPAGE_TITLE "Welcome to Mullion"
!define MUI_WELCOMEPAGE_TEXT "Well-made parts for the Windows desktop. Pick the apps you want on the next page; Mullion Settings turns any of them on or off later.$\r$\n$\r$\nEverything installs for you only, without admin rights."
!define MUI_FINISHPAGE_RUN "$INSTDIR\mullion.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Start Mullion"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_COMPONENTS
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

; Quit a running Mullion and the apps it runs, so their files can be replaced or removed.
!macro QuitMullion
  ${If} ${FileExists} "$INSTDIR\mullion.exe"
    ExecWait '"$INSTDIR\mullion.exe" --quit'
    Sleep 2000
  ${EndIf}
!macroend

Section "Mullion" SecMullion
  SectionIn RO
  !insertmacro QuitMullion
  SetOutPath "$INSTDIR"
  File "${BIN}\mullion.exe"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Mullion.lnk" "$INSTDIR\mullion.exe"
  WriteRegStr HKCU "${UNINST}\Mullion" "DisplayName" "Mullion"
  WriteRegStr HKCU "${UNINST}\Mullion" "DisplayIcon" '"$INSTDIR\mullion.exe"'
  WriteRegStr HKCU "${UNINST}\Mullion" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINST}\Mullion" "Publisher" "Aduneer"
  WriteRegStr HKCU "${UNINST}\Mullion" "URLInfoAbout" "https://github.com/Aduneer/Mullion"
  WriteRegStr HKCU "${UNINST}\Mullion" "InstallLocation" '"$INSTDIR"'
  ; _?= runs the uninstaller where it is. Without it, NSIS copies the uninstaller to %TEMP% and
  ; runs the copy, which Smart App Control blocks: a new unsigned exe nobody installed.
  WriteRegStr HKCU "${UNINST}\Mullion" "UninstallString" '"$INSTDIR\uninstall.exe" _?=$INSTDIR'
  WriteRegStr HKCU "${UNINST}\Mullion" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S _?=$INSTDIR'
  WriteRegDWORD HKCU "${UNINST}\Mullion" "NoModify" 1
  WriteRegDWORD HKCU "${UNINST}\Mullion" "NoRepair" 1
SectionEnd

; One section per app: its exe beside Mullion's. If the app is also installed on its own, offer to
; remove that copy (its settings stay, in %APPDATA%\<App>, and this one uses them).
!macro App NAME EXE DESCRIPTION
  Section "${NAME}" Sec${NAME}
    SetOutPath "$INSTDIR"
    File "${BIN}\${EXE}.exe"
    !if "${EXE}" == "apron"
      ; Gives the taskbar back if Apron stops without doing it itself.
      File "${BIN}\apron-guard.exe"
    !endif
    !if "${EXE}" == "lintel"
      ; The same, for a Lintel that's hiding it.
      File "${BIN}\lintel-guard.exe"
    !endif
    ; Mullion starts it now; a sign-in entry of its own would start it twice.
    DeleteRegValue HKCU "${RUN}" "${NAME}"
    DeleteRegValue HKCU "${APPROVED}" "${NAME}"
    ReadRegStr $1 HKCU "${UNINST}\${NAME}" "UninstallString"
    ReadRegStr $2 HKCU "${UNINST}\${NAME}" "InstallLocation"
    ${If} $1 != ""
    ${AndIf} $2 != ""
      MessageBox MB_YESNO|MB_ICONQUESTION "${NAME} is also installed on its own. Mullion has its own copy of it now. Remove the separate one?$\r$\n$\r$\nYour ${NAME} settings stay either way." /SD IDYES IDNO skip_${EXE}
      StrCpy $2 $2 "" 1
      StrCpy $2 $2 -1
      DetailPrint "Removing the separate ${NAME}..."
      ExecWait '"$2\${EXE}.exe" --quit'
      Sleep 1500
      ; _?= runs the uninstaller in place, so this waits for it.
      ExecWait '$1 /S _?=$2'
      Delete "$2\uninstall.exe"
      RMDir "$2"
      skip_${EXE}:
    ${EndIf}
  SectionEnd
  LangString DESC_${NAME} ${LANG_ENGLISH} "${DESCRIPTION}"
!macroend

!insertmacro App "Oriel" "oriel" "A command centre for your second screen: your PC's vitals, calendar, weather, what's playing and more."
!insertmacro App "Lintel" "lintel" "A menu bar along the top of the screen: the app in front, your open apps, what's playing and the clock."
!insertmacro App "Fanlight" "fanlight" "Search and launch on Alt+Space: apps, files, windows, sums and the clipboard."
!insertmacro App "Bay" "bay" "Every open window at once on Win+Ctrl+Up, as live pictures, to pick the one you want."
!insertmacro App "Sash" "sash" "The window in front snapped to a half, a third or a quarter of the screen on Ctrl+Alt+arrows, or sent to the next screen."
!insertmacro App "Mitre" "mitre" "Hot corners: push the pointer into a corner of a screen for Bay, Fanlight, the desktop, Task View, lock or the screens off."
!insertmacro App "Apron" "apron" "A dock along the bottom of the screen in the taskbar's place: your pinned and open apps, Fanlight's apps and the notification area."
!insertmacro App "Shutter" "shutter" "Windows' nags (finish setting up, tips, offers) closed, and closed again when Windows turns one back on."

Section "Start Mullion when I sign in" SecSignIn
  WriteRegStr HKCU "${RUN}" "Mullion" '"$INSTDIR\mullion.exe" --sign-in'
SectionEnd

; Last: remove the apps left unticked (when changing an install), and note the size.
Section "-Tidy"
  ${IfNot} ${SectionIsSelected} ${SecOriel}
    Delete "$INSTDIR\oriel.exe"
  ${EndIf}
  ${IfNot} ${SectionIsSelected} ${SecLintel}
    Delete "$INSTDIR\lintel.exe"
    Delete "$INSTDIR\lintel-guard.exe"
  ${EndIf}
  ${IfNot} ${SectionIsSelected} ${SecFanlight}
    Delete "$INSTDIR\fanlight.exe"
  ${EndIf}
  ${IfNot} ${SectionIsSelected} ${SecBay}
    Delete "$INSTDIR\bay.exe"
  ${EndIf}
  ${IfNot} ${SectionIsSelected} ${SecSash}
    Delete "$INSTDIR\sash.exe"
  ${EndIf}
  ${IfNot} ${SectionIsSelected} ${SecMitre}
    Delete "$INSTDIR\mitre.exe"
  ${EndIf}
  ${IfNot} ${SectionIsSelected} ${SecApron}
    Delete "$INSTDIR\apron.exe"
    Delete "$INSTDIR\apron-guard.exe"
  ${EndIf}
  ${IfNot} ${SectionIsSelected} ${SecShutter}
    Delete "$INSTDIR\shutter.exe"
  ${EndIf}
  ; New apps an update brings: Mullion leaves them off until they're turned on (one may take the
  ; taskbar's place), and says they're new. Ticked by hand in the installer, they just run.
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/update" $1
  ${IfNot} ${Errors}
  ${AndIf} $NewApps != ""
    CreateDirectory "$APPDATA\Mullion"
    FileOpen $0 "$APPDATA\Mullion\new-apps.txt" a
    FileSeek $0 0 END
    FileWrite $0 $NewApps
    FileClose $0
  ${EndIf}
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0
  WriteRegDWORD HKCU "${UNINST}\Mullion" "EstimatedSize" "$0"
SectionEnd

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SecMullion} "Mullion itself: one icon in the notification area, one sign-in entry and one settings window for the apps you pick."
  !insertmacro MUI_DESCRIPTION_TEXT ${SecOriel} $(DESC_Oriel)
  !insertmacro MUI_DESCRIPTION_TEXT ${SecLintel} $(DESC_Lintel)
  !insertmacro MUI_DESCRIPTION_TEXT ${SecFanlight} $(DESC_Fanlight)
  !insertmacro MUI_DESCRIPTION_TEXT ${SecBay} $(DESC_Bay)
  !insertmacro MUI_DESCRIPTION_TEXT ${SecSash} $(DESC_Sash)
  !insertmacro MUI_DESCRIPTION_TEXT ${SecMitre} $(DESC_Mitre)
  !insertmacro MUI_DESCRIPTION_TEXT ${SecApron} $(DESC_Apron)
  !insertmacro MUI_DESCRIPTION_TEXT ${SecShutter} $(DESC_Shutter)
  !insertmacro MUI_DESCRIPTION_TEXT ${SecSignIn} "Start Mullion, and the apps you picked, each time you sign in to Windows."
!insertmacro MUI_FUNCTION_DESCRIPTION_END

; Changing an install, an app that isn't in its folder: left out if the installed Mullion (version
; $R9) already had it, so it was unticked, but ticked if it's new since then (SINCE, the first
; release with it), as an update should bring it.
!macro Missing NAME EXE SINCE
  ${IfNot} ${FileExists} "$INSTDIR\${EXE}.exe"
  ${AndIf} $AddApp != "${NAME}"
    StrCpy $R8 0
    ${If} $R9 != ""
      ${VersionCompare} $R9 "${SINCE}" $R8
    ${EndIf}
    ${If} $R8 == 2
      StrCpy $NewApps "$NewApps${NAME}$\r$\n"
    ${Else}
      !insertmacro UnselectSection ${Sec${NAME}}
    ${EndIf}
  ${EndIf}
!macroend

Function .onInit
  ; Changing an install: start from what's there.
  ReadRegStr $0 HKCU "${UNINST}\Mullion" "InstallLocation"
  ${If} $0 != ""
    ; It's stored in quotes. Take both off before it becomes $INSTDIR, which drops a stray quote
    ; of its own accord.
    StrCpy $0 $0 "" 1
    StrCpy $0 $0 -1
    StrCpy $INSTDIR $0
    ReadRegStr $R9 HKCU "${UNINST}\Mullion" "DisplayVersion"
    ${GetParameters} $1
    ${GetOptions} $1 "/add=" $AddApp
    !insertmacro Missing "Oriel" "oriel" "0.3.0"
    !insertmacro Missing "Lintel" "lintel" "0.3.0"
    !insertmacro Missing "Fanlight" "fanlight" "0.3.0"
    !insertmacro Missing "Bay" "bay" "0.4.0"
    !insertmacro Missing "Sash" "sash" "0.5.0"
    !insertmacro Missing "Mitre" "mitre" "0.5.0"
    !insertmacro Missing "Apron" "apron" "0.6.0"
    !insertmacro Missing "Shutter" "shutter" "1.2.0"
    ReadRegStr $0 HKCU "${RUN}" "Mullion"
    ${If} $0 == ""
      !insertmacro UnselectSection ${SecSignIn}
    ${EndIf}
  ${EndIf}
  ; The apps' pages are drawn by WebView2, which Windows 11 has and Edge brings to Windows 10.
  ReadRegStr $0 HKLM "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\${WEBVIEW2}" "pv"
  ${If} $0 == ""
  ${OrIf} $0 == "0.0.0.0"
    ReadRegStr $0 HKCU "Software\Microsoft\EdgeUpdate\Clients\${WEBVIEW2}" "pv"
  ${EndIf}
  ${If} $0 == ""
  ${OrIf} $0 == "0.0.0.0"
    MessageBox MB_YESNO|MB_ICONEXCLAMATION "Mullion needs Microsoft's WebView2 runtime, which this PC doesn't have. Open its download page?" /SD IDNO IDNO +2
    ExecShell "open" "https://developer.microsoft.com/microsoft-edge/webview2/"
    Abort
  ${EndIf}
FunctionEnd

; Mullion's Update runs this silently with /update (apps/mullion/src-tauri/src/updates.rs): the
; install quit Mullion, so start it again, with its settings open to show the new version.
Function .onInstSuccess
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/update" $1
  ${IfNot} ${Errors}
    Exec '"$INSTDIR\mullion.exe"'
  ${EndIf}
FunctionEnd

; --- uninstall ------------------------------------------------------------------------------

; An exe that has only just quit can stay locked for a moment, so try again for up to 10 s.
!macro DeleteWhenFree FILE
  StrCpy $R0 0
  ${Do}
    ${IfNot} ${FileExists} "${FILE}"
    ${OrIf} $R0 >= 20
      ${Break}
    ${EndIf}
    Delete "${FILE}"
    ${If} ${FileExists} "${FILE}"
      Sleep 500
    ${EndIf}
    IntOp $R0 $R0 + 1
  ${Loop}
!macroend

Section "un.Mullion and its apps" SecUnMullion
  SectionIn RO
  !insertmacro QuitMullion
  ; Apron and Lintel give the taskbar back as they quit; this makes sure, should one have stopped
  ; some other way.
  ${If} ${FileExists} "$INSTDIR\apron.exe"
    ExecWait '"$INSTDIR\apron.exe" --restore-taskbar'
  ${EndIf}
  ${If} ${FileExists} "$INSTDIR\lintel.exe"
    ExecWait '"$INSTDIR\lintel.exe" --restore-taskbar'
  ${EndIf}
  ; What Shutter remembers of Windows' switches goes with the application data, so it puts them back.
  Call un.PutNagsBack
  !insertmacro DeleteWhenFree "$INSTDIR\mullion.exe"
  !insertmacro DeleteWhenFree "$INSTDIR\oriel.exe"
  !insertmacro DeleteWhenFree "$INSTDIR\lintel.exe"
  !insertmacro DeleteWhenFree "$INSTDIR\lintel-guard.exe"
  !insertmacro DeleteWhenFree "$INSTDIR\fanlight.exe"
  !insertmacro DeleteWhenFree "$INSTDIR\bay.exe"
  !insertmacro DeleteWhenFree "$INSTDIR\sash.exe"
  !insertmacro DeleteWhenFree "$INSTDIR\mitre.exe"
  !insertmacro DeleteWhenFree "$INSTDIR\apron.exe"
  !insertmacro DeleteWhenFree "$INSTDIR\apron-guard.exe"
  !insertmacro DeleteWhenFree "$INSTDIR\shutter.exe"
  ; uninstall.exe and the folder go once it has quit (un.onUninstSuccess).
  Delete "$SMPROGRAMS\Mullion.lnk"
  DeleteRegValue HKCU "${RUN}" "Mullion"
  DeleteRegValue HKCU "${APPROVED}" "Mullion"
  DeleteRegKey HKCU "${UNINST}\Mullion"
SectionEnd

; An app's settings and its WebView's data, unless it's still installed on its own.
!macro UnData NAME IDENTIFIER
  ReadRegStr $0 HKCU "${UNINST}\${NAME}" "UninstallString"
  ${If} $0 == ""
    RMDir /r "$APPDATA\${NAME}"
    RMDir /r "$LOCALAPPDATA\${IDENTIFIER}"
  ${EndIf}
!macroend

Section /o "un.Delete the application data" SecUnData
  RMDir /r "$APPDATA\Mullion"
  RMDir /r "$LOCALAPPDATA\com.aduneer.mullion"
  !insertmacro UnData "Oriel" "dev.oriel.dashboard"
  !insertmacro UnData "Lintel" "com.aduneer.lintel"
  !insertmacro UnData "Fanlight" "com.aduneer.fanlight"
  !insertmacro UnData "Bay" "com.aduneer.bay"
  !insertmacro UnData "Sash" "com.aduneer.sash"
  !insertmacro UnData "Mitre" "com.aduneer.mitre"
  !insertmacro UnData "Apron" "com.aduneer.apron"
  !insertmacro UnData "Shutter" "com.aduneer.shutter"
SectionEnd

; Every nag Shutter closed, put back as it was, if what it remembers of them is about to go (not
; with a Shutter still installed on its own, which keeps it). A function, as it has to come after
; the section it asks about. Left unticked, the closed ones stay closed, and a Shutter installed
; again can still put them back.
Function un.PutNagsBack
  ReadRegStr $0 HKCU "${UNINST}\Shutter" "UninstallString"
  ${If} ${SectionIsSelected} ${SecUnData}
  ${AndIf} $0 == ""
  ${AndIf} ${FileExists} "$INSTDIR\shutter.exe"
    ExecWait '"$INSTDIR\shutter.exe" --put-back'
  ${EndIf}
FunctionEnd

!insertmacro MUI_UNFUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SecUnMullion} "Mullion and every app installed with it."
  !insertmacro MUI_DESCRIPTION_TEXT ${SecUnData} "Also the apps' settings, history and saved data, except for an app that's still installed on its own. The nags Shutter closed are put back as they were."
!insertmacro MUI_UNFUNCTION_DESCRIPTION_END
; The uninstaller's $INSTDIR is the folder it was installed in, which is Mullion's.

; Run in place, the uninstaller can't delete itself, so a hidden cmd (signed by Windows, so Smart
; App Control lets it run) waits for it to quit, then removes it and the folder, if that's empty.
Function un.onUninstSuccess
  ; Out of the folder first: neither it nor the cmd can be working in a folder that's to go.
  SetOutPath "$TEMP"
  ExecShell "open" "$SYSDIR\cmd.exe" '/c ping -n 4 127.0.0.1 >nul & del /f /q "$INSTDIR\uninstall.exe" & rmdir "$INSTDIR"' SW_HIDE
FunctionEnd
