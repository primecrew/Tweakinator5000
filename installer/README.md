# Tweakinator 5000 installer

The Windows x64 setup is built from `installer.nsi` by `scripts/build-release.sh` (NSIS 3, `makensis`). Version, company and file names come from that script, which reads the crate version in `app/Cargo.toml`. A release always ships both the setup and the portable zip, plus `SHA256SUMS.txt`.

Current release names (v2.0.0):

- `Tweakinator5000-v2.0.0-setup.exe`
- `Tweakinator5000-v2.0.0-win64.zip`

Identical copies are also attached under the pre-1.6.4 names (`PrimeCrewTweakinator5000-v2.0.0-setup.exe` and `-win64.zip`) so older in-app updaters can still find a `*-setup.exe` / `*-win64.zip` asset.

## What a user sees

- 64-bit only. The setup asks for Administrator rights.
- A **new** installation goes to `C:\Program Files\Tweakinator 5000\` by default, with an editable “Install to:” path and Browse.
- An **existing** installation is detected from the Add/Remove Programs entry and is updated where it is, never moved. Installs from 1.5.3–1.6.3 stay under `C:\Program Files\PrimeCrew Tweakinator 5000\`; installs from 1.5.2 or earlier stay under `C:\Program Files\PrimeCrew Software\PrimeCrew Tweakinator 5000\`.
- The Start menu shortcut is **PrimeCrew Software\Tweakinator 5000**. Publisher is **PrimeCrew Software**.
- An upgrade removes the old `PrimeCrewTweakinator5000.exe` (if present) and previous shortcuts, and migrates the Add/Remove Programs entry so there is no leftover name.
- Uninstalling does not revert applied tweaks and does not delete `C:\ProgramData\Win10Tweaks`.

The same pages are pictured in the [root README](../README.md#download) (`docs/screenshots/10-` through `14-`).

## License

The installer and the portable zip include [LICENSE](../LICENSE) (GPL-3.0-or-later) and [COPYRIGHT](../COPYRIGHT).
