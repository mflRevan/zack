; `bin\zack.exe` is the command line for terminals and agents: the same file as `zack.exe`, in a
; folder of its own so nothing else ends up on the PATH (Settings, Agents puts it there).
;
; An agent may be running it (`zack mcp`) while zack updates. A running program can't be
; overwritten on Windows, but it can be renamed; the next update removes it.
!macro ZACK_MOVE_ASIDE FOLDER
  Delete "${FOLDER}\zack.old*.exe"
  ${If} ${FileExists} "${FOLDER}\zack.exe"
    Push $0
    System::Call 'kernel32::GetTickCount() i .r0'
    Rename "${FOLDER}\zack.exe" "${FOLDER}\zack.old$0.exe"
    Delete "${FOLDER}\zack.old$0.exe"
    Pop $0
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro ZACK_MOVE_ASIDE "$INSTDIR"
  !insertmacro ZACK_MOVE_ASIDE "$INSTDIR\bin"
!macroend

!macro NSIS_HOOK_POSTINSTALL
  CreateDirectory "$INSTDIR\bin"
  Push $0
  System::Call 'kernel32::CreateHardLinkW(w "$INSTDIR\bin\zack.exe", w "$INSTDIR\zack.exe", p 0) i .r0'
  ${If} $0 = 0
    CopyFiles /SILENT "$INSTDIR\zack.exe" "$INSTDIR\bin\zack.exe"
  ${EndIf}
  Pop $0
!macroend

; Leave nothing behind that starts or finds a zack that is gone (an update keeps it). Mail and
; settings stay: they are the user's, in `data` and `%APPDATA%\zack`.
!macro NSIS_HOOK_PREUNINSTALL
  ${If} $UpdateMode <> 1
    nsExec::Exec '"$INSTDIR\zack.exe" before-uninstall'
    Pop $0
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  Delete "$INSTDIR\bin\zack.exe"
  Delete "$INSTDIR\bin\zack.old*.exe"
  RMDir "$INSTDIR\bin"
  Delete "$INSTDIR\zack.old*.exe"
  RMDir "$INSTDIR"
!macroend
