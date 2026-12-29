# WA Lite v0.1.0 — experimental
Unofficial Windows x64 wrapper of https://web.whatsapp.com/ using Rust/Tauri 2 and system WebView2. No bundled Chromium, custom login server, telemetry code or page injection. Not affiliated with Meta.
Download the WA-Lite-Windows-x64 artifact from the successful Actions run. Installer is unsigned. Local build: use build-windows.bat with Node.js, Rust stable and MSVC tools.
Dedicated WebView2 profile is local; never upload it. Close hides the window; tray restores or exits. External navigation and popups are blocked; remote Tauri IPC is not granted.
Login, notification, attachment handling, persistent session and RAM savings are not verified. WhatsApp may reject embedded browsers. No native notification bridge, autostart or single-instance enforcement. Test all these behaviors on Windows before relying on the app. Dependencies are resolved during build; lockfiles should be committed after validation.
