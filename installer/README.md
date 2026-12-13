# Javser for Windows

The Windows installer is built by GitHub Actions from the Rust release binary.

## Build locally

1. Install the stable Rust toolchain.
2. Install Inno Setup 6.
3. Build the 64-bit Windows executable:

   ```powershell
   cargo build --release
   ```

4. Copy `target\release\javser.exe` to `installer\dist\javser.exe`.
5. Compile the installer:

   ```powershell
   & "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" /DAppVersion=0.1.0 installer\javser.iss
   ```

The output is `installer\output\JavserSetup.exe`.

## Installer behavior

- Installs per-user into `%LOCALAPPDATA%\Programs\Javser`; administrator rights are not required.
- Optionally adds the install directory to the current user's PATH.
- Optionally associates both `.jv` and the legacy `.jvs` extension with Javser.
- Removes its PATH entry during uninstall.
- Builds an x64 Windows installer.

## Use after installation

```powershell
javser --version
javser run hello.jv
javser check-types hello.jv
```

The `.jv` and `.jvs` extensions are both accepted as source-file names. The CLI runs the same interpreter for either extension.
