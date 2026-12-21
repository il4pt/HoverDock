; Versions up to 4.0.8 had the version in the shortcut name.
!macro RenameOldShortcut DIR
  ${If} ${FileExists} "${DIR}\HoverDock 4.0.lnk"
    ${If} ${FileExists} "${DIR}\${PRODUCTNAME}.lnk"
      Delete "${DIR}\HoverDock 4.0.lnk"
    ${Else}
      Rename "${DIR}\HoverDock 4.0.lnk" "${DIR}\${PRODUCTNAME}.lnk"
    ${EndIf}
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  !insertmacro RenameOldShortcut "$SMPROGRAMS"
  !insertmacro RenameOldShortcut "$DESKTOP"
  ${If} ${Silent}
    Exec '"$INSTDIR\${MAINBINARYNAME}.exe"'
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ${IfNot} ${Silent}
    ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --hd-uninstall'
  ${EndIf}
!macroend
