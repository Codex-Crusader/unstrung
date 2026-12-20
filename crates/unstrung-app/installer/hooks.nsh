; Start menu shortcut for safe start (see safe.rs), next to the main one.
!macro NSIS_HOOK_POSTINSTALL
  CreateShortCut "$SMPROGRAMS\${PRODUCTNAME} (Safe start).lnk" "$INSTDIR\${MAINBINARYNAME}.exe" "--safe-start"
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    Delete "$SMPROGRAMS\${PRODUCTNAME} (Safe start).lnk"
  ${EndIf}
!macroend

; Tauri's check asks the Restart Manager who uses the exe. That also counts a
; program that only reads the file. Windows' own Inventory and Compatibility
; Appraisal service does that just after Unstrung closes, and it cannot be
; closed, so the uninstall stopped. Ask only when an Unstrung process exists.
; Otherwise wait up to 10 seconds until the file is free.
!macro CloseUnstrung
  nsis_tauri_utils::FindProcess "${MAINBINARYNAME}.exe"
  Pop $R0
  ${If} $R0 = 0
    !insertmacro CheckIfAppIsRunning "$INSTDIR\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"
  ${EndIf}
  ${For} $R1 1 20
    ${IfNot} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
      ${ExitFor}
    ${EndIf}
    ClearErrors
    FileOpen $R0 "$INSTDIR\${MAINBINARYNAME}.exe" a
    ${IfNot} ${Errors}
      FileClose $R0
      ${ExitFor}
    ${EndIf}
    Sleep 500
  ${Next}
  ClearErrors
!macroend
