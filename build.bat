@echo off
echo Building DNS Speed Tester for Windows...
cargo build --release
echo.
echo Build complete! Executable is at: target\release\dns-speed-tester.exe
pause
