@echo off
title webuild
cd /d "%~dp0"

rem Preferencia: app desktop (janela nativa com WebView2).
if exist "dist\webuild-app.exe" (
  start "" "dist\webuild-app.exe"
  exit /b 0
)

if exist "dist\webuild.exe" (
  set "WEBUILD_EXE=dist\webuild.exe"
) else if exist "target\release\webuild.exe" (
  set "WEBUILD_EXE=target\release\webuild.exe"
) else if exist "target\debug\webuild.exe" (
  set "WEBUILD_EXE=target\debug\webuild.exe"
) else (
  echo.
  echo webuild nao encontrado.
  echo Compile primeiro com: cargo build --release
  echo.
  pause
  exit /b 1
)

echo Iniciando webuild com a pasta do projeto: %~dp0
echo Feche esta janela para encerrar o servidor.
echo.
"%WEBUILD_EXE%" ui --root "%~dp0."

if errorlevel 1 (
  echo.
  echo O webuild terminou com erro.
  pause
)
