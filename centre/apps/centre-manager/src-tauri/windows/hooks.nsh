; Centre Manager NSIS hooks.
; Scripts are bundled under $INSTDIR\resources\installers\ via tauri resources.

!macro NSIS_HOOK_PREINSTALL
  DetailPrint "Stopping previous Centre Runtime service (if any)…"
  nsExec::ExecToLog 'cmd /c sc stop CBTCentreRuntime'
  Sleep 1500
  nsExec::ExecToLog 'taskkill /F /IM centre-runtime.exe /T'
!macroend

!macro NSIS_HOOK_POSTINSTALL
  DetailPrint "Configuring centre data directory and CBTCentreRuntime service…"
  DetailPrint "Install dir: $INSTDIR"
  DetailPrint "Expect Runtime at $INSTDIR\centre-runtime.exe"
  nsExec::ExecToLog 'powershell -NoProfile -ExecutionPolicy Bypass -File "$INSTDIR\resources\installers\install-centre-stack.ps1" -InstallDir "$INSTDIR"'
  Pop $0
  DetailPrint "install-centre-stack.ps1 exit code: $0"
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  DetailPrint "Stopping Centre Runtime service…"
  nsExec::ExecToLog 'cmd /c sc stop CBTCentreRuntime'
  Sleep 1500
  nsExec::ExecToLog 'cmd /c if exist "$INSTDIR\centre-runtime.exe" "$INSTDIR\centre-runtime.exe" uninstall'
  nsExec::ExecToLog 'taskkill /F /IM centre-runtime.exe /T'
  ; Leave ProgramData (SQLite file, sealed papers, backups) intact for reinstall
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  DetailPrint "Centre Manager removed. Data under %PROGRAMDATA%\CBT\centre was kept."
!macroend
