; Extra steps for the installer Tauri generates (see bundle > windows > nsis in tauri.conf.json).

; With "Delete the application data" ticked, what Shutter remembers of Windows' switches goes, so
; every nag it closed is put back as it was first, while shutter.exe is still there to do it. Left
; unticked, the closed ones stay closed, and a Shutter installed again can still put them back.
!macro NSIS_HOOK_PREUNINSTALL
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    ExecWait '"$INSTDIR\shutter.exe" --quit'
    ExecWait '"$INSTDIR\shutter.exe" --put-back'
  ${EndIf}
!macroend

; Then also remove what Tauri doesn't know about: %APPDATA%\Shutter and the "Start at sign-in"
; entry. Not during an update, and not when a newer installer runs this uninstaller first (the box
; isn't shown then), so upgrading keeps both.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Shutter"
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run" "Shutter"
    RMDir /r "$APPDATA\Shutter"
  ${EndIf}
!macroend
