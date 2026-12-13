# Javser for Windows
Download JavserSetup.exe from https://github.com/javyoff24/Javser/releases and run it. Installation is per-user and does not require administrator rights. The wizard configures PATH, .jv/.jvs file associations, and optional daily automatic updates.

## CLI
```powershell
javser --version
javser run hello.jv
javser check-types hello.jv
javser update --check
javser update --yes
javser packages update
```

## Update security
The updater reads the latest stable GitHub Release, compares semantic versions, downloads the Windows runtime over HTTPS, and verifies its SHA-256 checksum before staging it. On Windows, a PowerShell helper replaces javser.exe only after the running CLI exits. The installer can create a daily scheduled task. A failed checksum prevents replacement.

## Build locally
1. Install stable Rust and Inno Setup 6.
2. Run cargo build --release.
3. Copy target\release\javser.exe to installer\dist\javser.exe.
4. Run ISCC.exe /DAppVersion=0.1.0 installer\javser.iss.
