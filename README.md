<p align="center"><img src="brand/banner.svg" alt="Daedalus Lite" width="100%"></p>

<p align="center">
  <img src="brand/icon-64.png" alt="" width="40" align="middle">&nbsp;
  <b>Daedalus Lite</b>: a light, fast editor for every language.
</p>

Daedalus Lite is the Notepad++ of the Daedalus family: one small native window (Rust + egui, no JVM,
no Electron) that opens any file with syntax colouring for every language the Daedalus IDEs know.
It keeps the editor, tabs, search, Run console, terminal and Git, and leaves out the
language-specific tool windows (Gradle, Maven, Cargo, Database).

**Website tools.** Open a site made from the Daedalus website template (`website-next`) and the
Website window (Window › Website, Ctrl+Alt+W) edits the next release: title, summary and notes
tagged New / Better / Fixed / Security for one product or all. Release dates it and makes it the
version every IDE's update check offers; Install packages, Preview, Build and Publish run the site's
npm scripts in a Terminal tab when you click them.

## Download

No need to build from source: get an installer from
[Releases](https://github.com/MrWizardTB/DaedalusLite/releases/latest).

| System | File |
|---|---|
| Windows 10/11 | `daedalus-lite-<version>-windows-x64-setup.exe` (installer) or `-windows-x64.zip` (portable) |
| macOS (Intel + Apple silicon) | `daedalus-lite-<version>-macos-universal.dmg` |
| Debian / Ubuntu | `daedalus-lite_<version>_amd64.deb`, then `sudo apt install ./daedalus-lite_*.deb` |
| Other Linux | `daedalus-lite-<version>-linux-x86_64.tar.gz`, unpack and run `./install.sh` |


Builds are unsigned: on Windows choose *More info › Run anyway*; on macOS
right-click the app › *Open* the first time. `SHA256SUMS.txt` lists the checksums.

## Build from source

```sh
cargo build --release      # edition `lite` by default -> ./target/release/daedalus
cargo run -p daedalus-app -- <dir>   # open a project
scripts/check              # fmt, clippy, tests, cargo deny, cargo audit
```

## Documentation

The full guide is in [docs/REFERENCE.md](docs/REFERENCE.md):

- [Layout](docs/REFERENCE.md#layout)
- [Build & run](docs/REFERENCE.md#build--run)
- [Settings](docs/REFERENCE.md#settings)
- [Templates](docs/REFERENCE.md#templates)
- [Run configurations](docs/REFERENCE.md#run-configurations)
- [Languages](docs/REFERENCE.md#languages)
- [Quality gates](docs/REFERENCE.md#quality-gates)
- [Code insight](docs/REFERENCE.md#code-insight)
- [Version control](docs/REFERENCE.md#version-control)
- [Re-run on save](docs/REFERENCE.md#re-run-on-save)
- [Bookmarks](docs/REFERENCE.md#bookmarks)
- [Tool windows](docs/REFERENCE.md#tool-windows)
- [Icons](docs/REFERENCE.md#icons)
- [Placeholders](docs/REFERENCE.md#placeholders)
- [Fonts](docs/REFERENCE.md#fonts)

Also see [Packaging](docs/Packaging.md) and the brand guidelines in the DaedalusRust repo.

## The Daedalus family

[Web](https://github.com/MrWizardTB/DaedalusWeb) · [Java](https://github.com/MrWizardTB/DaedalusJava) · [C#](https://github.com/MrWizardTB/DaedalusCSharp) · [C/C++ & Assembly](https://github.com/MrWizardTB/DaedalusCpp) · [Rust](https://github.com/MrWizardTB/DaedalusRust) · [Python](https://github.com/MrWizardTB/DaedalusPython) · [Scripting](https://github.com/MrWizardTB/DaedalusScripting) · [Go](https://github.com/MrWizardTB/DaedalusGo) · [Mobile & Apple](https://github.com/MrWizardTB/DaedalusMobile) · [DevOps & Data](https://github.com/MrWizardTB/DaedalusDevOps) · [PHP](https://github.com/MrWizardTB/DaedalusPHP) · **Lite** · [HUB](https://github.com/MrWizardTB/DaedalusHUB)

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. Bundled fonts keep
their own SIL Open Font License. Brand assets and guidelines are in the DaedalusRust repo.

## Source

Daedalus Lite is built from the shared Daedalus platform,
[DaedalusIDEA](https://github.com/MrWizardTB/DaedalusIDEA), together with the
other Daedalus IDEs. This repository holds its releases, brand and README;
the code up to 4.3.1 is in this repository's history (tag `v4.3.1`).

Build it from a DaedalusIDEA checkout:

    cargo run --release -p daedalus-app --no-default-features --features edition-lite
