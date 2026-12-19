; El instalador. Sin permisos de administrador. Para quien tenga la versión de antes es una actualización: misma carpeta (la que
; eligiera), mismo nombre en «Aplicaciones» y mismos accesos directos. Los datos de cada uno no se tocan.
;   makensis /INPUTCHARSET UTF8 /DVERSION=1.0.0 /DEXE=ruta\cobblemon-studio.exe /DSALIDA=ruta\setup.exe instalador.nsi
; Opciones: /S sin preguntar · /P como /S (lo usa el actualizador de antes) · /R abrir al acabar · /UPDATE no tocar el escritorio
Unicode true
ManifestDPIAware true
SetCompressor /SOLID lzma
!ifndef NOMBRE
  !define NOMBRE "Cobblemon Studio"
!endif
!define BIN "cobblemon-studio.exe"
!define CLAVE "Software\Microsoft\Windows\CurrentVersion\Uninstall\${NOMBRE}"
!include MUI2.nsh
!include FileFunc.nsh
!include LogicLib.nsh
!include x64.nsh

Name "${NOMBRE}"
OutFile "${SALIDA}"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\${NOMBRE}"
ShowInstDetails nevershow
VIProductVersion "${VERSION}.0"
VIAddVersionKey ProductName "${NOMBRE}"
VIAddVersionKey FileDescription "Instalador de ${NOMBRE}"
VIAddVersionKey FileVersion "${VERSION}"
VIAddVersionKey ProductVersion "${VERSION}"
VIAddVersionKey LegalCopyright ""

!define MUI_ICON "..\crates\app\icono\icon.ico"
!define MUI_UNICON "..\crates\app\icono\icon.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\${BIN}"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Spanish"

Var Reabre
Var Actualiza
Var Estaba

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "${NOMBRE} necesita un Windows de 64 bits." /SD IDOK
    Abort
  ${EndIf}
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/P" $1
  ${IfNot} ${Errors}
    SetSilent silent
  ${EndIf}
  ClearErrors
  ${GetOptions} $0 "/R" $1
  ${IfNot} ${Errors}
    StrCpy $Reabre 1
  ${EndIf}
  ClearErrors
  ${GetOptions} $0 "/UPDATE" $1
  ${IfNot} ${Errors}
    StrCpy $Actualiza 1
  ${EndIf}
  ; donde ya esté, salvo que se diga otra cosa con /D= (la ruta se guardó entre comillas)
  ReadRegStr $1 HKCU "${CLAVE}" "InstallLocation"
  ${If} $1 != ""
    StrCpy $2 $1 1
    ${If} $2 == '"'
      StrCpy $1 $1 "" 1
      StrCpy $1 $1 -1
    ${EndIf}
    ${If} ${FileExists} "$1\${BIN}"
      StrCpy $Estaba 1
      ${If} $INSTDIR == "$LOCALAPPDATA\${NOMBRE}"
        StrCpy $INSTDIR $1
      ${EndIf}
    ${EndIf}
  ${EndIf}
FunctionEnd

Function Reabre
  ${If} $Reabre == 1
  ${AndIf} ${FileExists} "$INSTDIR\${BIN}"
    Exec '"$INSTDIR\${BIN}"'
  ${EndIf}
FunctionEnd

; Espera a que la app se cierre: mientras está abierta, Windows no deja cambiar su archivo.
!macro EsperaCierre un
Function ${un}EsperaCierre
  StrCpy $3 0
  otra:
  ${IfNot} ${FileExists} "$INSTDIR\${BIN}"
    Return
  ${EndIf}
  ClearErrors
  FileOpen $4 "$INSTDIR\${BIN}" a
  ${IfNot} ${Errors}
    FileClose $4
    Return
  ${EndIf}
  IntOp $3 $3 + 1
  ${If} $3 < 80 ; 20 segundos
    Sleep 250
    Goto otra
  ${EndIf}
  MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "${NOMBRE} sigue abierta. Ciérrala y pulsa Reintentar." /SD IDCANCEL IDRETRY reintenta
  !if "${un}" == ""
    Call Reabre ; (la que ya estaba)
  !endif
  SetErrorLevel 2
  Quit
  reintenta:
  StrCpy $3 0
  Goto otra
FunctionEnd
!macroend
!insertmacro EsperaCierre ""
!insertmacro EsperaCierre "un."

Section "instala"
  Call EsperaCierre
  SetOutPath "$INSTDIR"
  ; primero con otro nombre y luego en su sitio: si se corta a mitad, sigue la de antes
  ClearErrors
  File "/oname=$INSTDIR\${BIN}.nueva" "${EXE}"
  ${If} ${Errors}
    MessageBox MB_ICONSTOP "No se puede escribir en $INSTDIR." /SD IDOK
    SetErrorLevel 3
    Quit
  ${EndIf}
  ; (si alguien la ha vuelto a abrir justo ahora, se espera otra vez; y la versión solo se apunta si de verdad ha cambiado)
  StrCpy $5 0
  cambia:
  ClearErrors
  Delete "$INSTDIR\${BIN}"
  Rename "$INSTDIR\${BIN}.nueva" "$INSTDIR\${BIN}"
  ${If} ${Errors}
    IntOp $5 $5 + 1
    ${If} $5 < 40
      Sleep 250
      Goto cambia
    ${EndIf}
    Delete "$INSTDIR\${BIN}.nueva"
    MessageBox MB_ICONSTOP "No se ha podido cambiar ${NOMBRE}: sigue la versión de antes." /SD IDOK
    Call Reabre
    SetErrorLevel 4
    Quit
  ${EndIf}
  WriteUninstaller "$INSTDIR\uninstall.exe"

  WriteRegStr HKCU "${CLAVE}" "DisplayName" "${NOMBRE}"
  WriteRegStr HKCU "${CLAVE}" "DisplayIcon" '"$INSTDIR\${BIN}"'
  WriteRegStr HKCU "${CLAVE}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${CLAVE}" "Publisher" "varo0510"
  WriteRegStr HKCU "${CLAVE}" "InstallLocation" '"$INSTDIR"'
  WriteRegStr HKCU "${CLAVE}" "MainBinaryName" "${BIN}"
  WriteRegStr HKCU "${CLAVE}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${CLAVE}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${CLAVE}" "NoModify" 1
  WriteRegDWORD HKCU "${CLAVE}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "${CLAVE}" "EstimatedSize" $0

  CreateShortcut "$SMPROGRAMS\${NOMBRE}.lnk" "$INSTDIR\${BIN}"
  ; (en el escritorio, solo la primera vez: quien lo quitó, lo quitó)
  ${If} $Actualiza != 1
  ${AndIf} $Estaba != 1
    CreateShortcut "$DESKTOP\${NOMBRE}.lnk" "$INSTDIR\${BIN}"
  ${EndIf}
SectionEnd

Function .onInstSuccess
  Call Reabre
FunctionEnd

Section "Uninstall"
  Call un.EsperaCierre
  Delete "$INSTDIR\${BIN}"
  Delete "$INSTDIR\${BIN}.nueva"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR" ; (solo si queda vacía)
  Delete "$SMPROGRAMS\${NOMBRE}.lnk"
  Delete "$DESKTOP\${NOMBRE}.lnk"
  DeleteRegKey HKCU "${CLAVE}"
SectionEnd
