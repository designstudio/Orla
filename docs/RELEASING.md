# Releasing Orla

Work from a clean clone of designstudio/Orla. Use [the Windows toolchain](../README.md#build-and-contribute) and Inno Setup 6.

```powershell
cargo build --locked --profile fast -p smooth-shell
./distribution/package.ps1
```

Check the portable executable and installer in `out`. Test a clean install, upgrade, startup preference, exit, recovery and uninstall on a disposable Windows account.

Update VERSION and [the changelog](../CHANGELOG.md) in a reviewed commit. Push only the matching new vX.Y.Z tag to origin. The [workflow](../.github/workflows/release.yml) builds a draft. Verify the installer, Orla.exe, source archive and SHA256SUMS.txt before publishing. Never push all tags from an upstream checkout.

## Upstream

Keep origin pointed at Orla. Run `./distribution/check-upstream.ps1` with the upstream remote set to https://github.com/laroping/smooth-desktop.git. Review changes against the fork, port selected fixes and record attribution. Keep Orla's version, release channel and installer independent.

## Gallery

Run `cargo test --locked --profile fast -p smooth-shell render_gallery -- --ignored` from the repository root for the banner and [social preview](orla/social.png). Use `./out/Orla.exe --render islands docs/orla/islands.png en dark` for a single scene. Review every animation for personal data before committing.

![Islands](orla/islands.png)
![Player](orla/islands-player.png)
![Waveform](orla/islands-wave.png)
![Toast](orla/islands-toast.png)
