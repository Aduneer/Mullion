; Extra steps for the installer Tauri generates (see bundle > windows > nsis in tauri.conf.json).

; Before files are replaced or removed: a running Lintel puts the taskbar back as it quits, if it
; was hiding it.
!macro NSIS_HOOK_PREINSTALL
  ExecWait '"$INSTDIR\lintel.exe" --quit'
!macroend
!macro NSIS_HOOK_PREUNINSTALL
  ExecWait '"$INSTDIR\lintel.exe" --quit'
  ExecWait '"$INSTDIR\lintel.exe" --restore-taskbar'
!macroend

; lintel-guard.exe, which gives the taskbar back if Lintel stops without doing it, goes beside
; lintel.exe (built by beforeBundleCommand). The path is from the script Tauri writes, in
; target\release\nsis\x64.
!macro NSIS_HOOK_POSTINSTALL
  SetOutPath $INSTDIR
  File "..\..\lintel-guard.exe"
!macroend

; Tauri's list of files doesn't have the guard, so its folder is left too.
; With "Delete the application data" ticked, also remove what Tauri doesn't know about: the
; settings in %APPDATA%\Lintel and the "Start at sign-in" entry. Not during an update, and not when
; a newer installer runs this uninstaller first (the box isn't shown then), so upgrading keeps both.
!macro NSIS_HOOK_POSTUNINSTALL
  Delete "$INSTDIR\lintel-guard.exe"
  RMDir "$INSTDIR"
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Lintel"
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run" "Lintel"
    RMDir /r "$APPDATA\Lintel"
  ${EndIf}
!macroend
