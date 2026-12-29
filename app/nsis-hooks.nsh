; An agent may be running the bundled `zack.exe` (`zack mcp`) while zack updates. A running
; program can't be overwritten on Windows, but it can be renamed; the next update removes it.
!macro NSIS_HOOK_PREINSTALL
  Delete "$INSTDIR\zack.old*.exe"
  ${If} ${FileExists} "$INSTDIR\zack.exe"
    Push $0
    System::Call 'kernel32::GetTickCount() i .r0'
    Rename "$INSTDIR\zack.exe" "$INSTDIR\zack.old$0.exe"
    Delete "$INSTDIR\zack.old$0.exe"
    Pop $0
  ${EndIf}
!macroend

; Leave no login item behind that starts a zack that is gone (an update keeps it).
!macro NSIS_HOOK_PREUNINSTALL
  ${If} $UpdateMode <> 1
    nsExec::Exec '"$INSTDIR\zack.exe" service uninstall --mine'
    Pop $0
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  Delete "$INSTDIR\zack.old*.exe"
  RMDir "$INSTDIR"
!macroend
