@echo off
rem Repair-IconCache.bat
rem Rebuilds the Windows icon cache for the current user (Start menu / shortcut icons).
rem
rem When to use: a pinned Start tile disappears (blank or missing) after clicking,
rem but the app still launches from search. Often a ghost pin plus an icon cache glitch.
rem
rem This only deletes iconcache* in %LOCALAPPDATA%\Microsoft\Windows\Explorer
rem (not thumbcache*, and not any other folder). Explorer is always restarted.
rem Run this as the signed-in account. Do not elevate with a different admin account.
rem
rem Ghost-pin workaround if the tile is still missing after this script:
rem   search the app -> right-click -> Unpin from Start (even if the tile is gone) -> Pin to Start again.
rem
rem Verification:
rem   1. After Explorer restarts, open Start and check the tile.
rem   2. In PowerShell: Get-ChildItem $env:LOCALAPPDATA\Microsoft\Windows\Explorer\iconcache*
rem      New files with fresh timestamps mean the cache was recreated.
rem   3. Get-Process explorer  should show explorer running.
rem
taskkill /f /im explorer.exe
cd /d "%LOCALAPPDATA%\Microsoft\Windows\Explorer"
if not errorlevel 1 del /f /q iconcache*
start explorer.exe
