# Contributing to Orla

English and Brazilian Portuguese are welcome. Abra uma issue em português se preferir.

Read the [design notes](docs/DESIGN.md) and [build instructions](README.md#build-and-contribute). Keep changes focused. Preserve the native renderer, Explorer recovery and upstream credits.

```powershell
cargo test --locked -p smooth-core -p smooth-motion -p smooth-shapes -p winrust-common
cargo test --locked --profile fast -p smooth-shell
```

For desktop changes, start with `--try`. Describe Windows build, screen scaling and how you tested exit and recovery. Use sample data in screenshots. Keep both READMEs in sync.

[Packaging](docs/RELEASING.md) · [Original engineering notes](CONTRIBUTING-UPSTREAM.md)
