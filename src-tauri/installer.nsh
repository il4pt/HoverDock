!macro NSIS_HOOK_POSTINSTALL
  ${If} ${Silent}
    Exec '"$INSTDIR\${MAINBINARYNAME}.exe"'
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ${IfNot} ${Silent}
    ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --hd-uninstall'
  ${EndIf}
!macroend
