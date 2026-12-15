; All-in-one Centre Manager NSIS hooks (Windows V1).
; Scripts are bundled under $INSTDIR\resources\installers\ via tauri resources.

!macro NSIS_HOOK_PREINSTALL
  DetailPrint "Stopping previous Centre Runtime service (if any)…"
  nsExec::ExecToLog 'cmd /c sc stop CBTCentreRuntime'
  Sleep 1500
  nsExec::ExecToLog 'taskkill /F /IM centre-runtime.exe /T'
  nsExec::ExecToLog 'cmd /c if exist "%PROGRAMDATA%\CBT\centre\pgdata\postmaster.pid" if exist "$INSTDIR\resources\pgsql\bin\pg_ctl.exe" "$INSTDIR\resources\pgsql\bin\pg_ctl.exe" stop -D "%PROGRAMDATA%\CBT\centre\pgdata" -m fast'
!macroend

!macro NSIS_HOOK_POSTINSTALL
  DetailPrint "All-in-one: initializing portable PostgreSQL + CBTCentreRuntime service…"
  DetailPrint "Install dir: $INSTDIR"
  DetailPrint "Expect Runtime at $INSTDIR\centre-runtime.exe"
  DetailPrint "Expect Postgres at $INSTDIR\resources\pgsql\bin\pg_ctl.exe"
  nsExec::ExecToLog 'powershell -NoProfile -ExecutionPolicy Bypass -File "$INSTDIR\resources\installers\install-centre-stack.ps1" -InstallDir "$INSTDIR"'
  Pop $0
  DetailPrint "install-centre-stack.ps1 exit code: $0 (0 = portable Postgres + CBTCentreRuntime configured)"
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  DetailPrint "Stopping Centre Runtime service and portable database…"
  nsExec::ExecToLog 'cmd /c sc stop CBTCentreRuntime'
  Sleep 1500
  nsExec::ExecToLog 'cmd /c if exist "$INSTDIR\centre-runtime.exe" "$INSTDIR\centre-runtime.exe" uninstall'
  nsExec::ExecToLog 'taskkill /F /IM centre-runtime.exe /T'
  nsExec::ExecToLog 'cmd /c if exist "%PROGRAMDATA%\CBT\centre\pgdata\postmaster.pid" if exist "$INSTDIR\resources\pgsql\bin\pg_ctl.exe" "$INSTDIR\resources\pgsql\bin\pg_ctl.exe" stop -D "%PROGRAMDATA%\CBT\centre\pgdata" -m fast'
  ; Leave ProgramData (exams/backups) intact for reinstall
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  DetailPrint "Centre Manager removed. Data under %PROGRAMDATA%\CBT\centre was kept."
!macroend
