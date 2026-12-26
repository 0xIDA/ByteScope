![ByteScope’s animated ASCII chip in the desktop workbench](docs/images/bytescope.gif)

# ByteScope

[![Desktop](https://github.com/0xIDA/ByteScope/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/0xIDA/ByteScope/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/0xIDA/ByteScope?color=5ccfff)](https://github.com/0xIDA/ByteScope/releases/latest)
[![License](https://img.shields.io/badge/license-MIT%20or%20Apache%202.0-526d81)](#license)

ByteScope identifies the processor and file format of a binary. Drop in an executable, a firmware image or a folder, then follow a string or certificate back to its bytes. Analysis runs locally.

[Download](https://github.com/0xIDA/ByteScope/releases/latest) · [Desktop guide](docs/desktop.md) · [Browser build](web/README.md)

## Download

| System | Package | Open |
| --- | --- | --- |
| Windows x64 | [ZIP](https://github.com/0xIDA/ByteScope/releases/latest/download/ByteScope-windows-x86_64.zip) | Extract and open `ByteScope.exe` |
| macOS, Apple silicon | [DMG](https://github.com/0xIDA/ByteScope/releases/latest/download/ByteScope-macos-arm64.dmg) | Drag ByteScope to Applications |
| macOS, Intel | [DMG](https://github.com/0xIDA/ByteScope/releases/latest/download/ByteScope-macos-x86_64.dmg) | Drag ByteScope to Applications |
| Linux x64 | [tar.gz](https://github.com/0xIDA/ByteScope/releases/latest/download/ByteScope-linux-x86_64.tar.gz) | Extract and run `./ByteScope/ByteScope` |

The Windows build is unsigned. The Mac builds are ad hoc signed and haven’t been notarized. [SHA-256 checksums](https://github.com/0xIDA/ByteScope/releases/latest/download/SHA256SUMS)

## One file, two processors

Open `/bin/echo` on a Mac. This copy contains both x86-64 and AArch64 code. Press **1** to see the two architectures, then expand the file to inspect each one separately.

[![ByteScope identifies two architectures in the same Mach-O file](docs/images/analysis.png)](docs/images/analysis.png)

<details>
<summary>Hex · read the first eight bytes</summary>

Press **3**. The first four bytes are `CA FE BA BE`. The next four, `00 00 00 02`, give the number of architectures in big-endian order.

[![Hex view of the universal Mach-O header](docs/images/hex.png)](docs/images/hex.png)

</details>

<details>
<summary>Strings · jump to a section name</summary>

Press **5**, select `__TEXT` and choose **show in hex**. The first match in this file starts at `0x4070`.

[![Strings and file offsets for echo](docs/images/strings.png)](docs/images/strings.png)

</details>

<details>
<summary>Certificates · follow a chain</summary>

Open the [sample PEM file](tests/fixtures/certificates/chain.pem) on any platform and press **6**. Select the first certificate and choose **go to issuer**. ByteScope matches issuer names without verifying trust.

[![Three certificates in the sample PEM file](docs/images/certificates.png)](docs/images/certificates.png)

</details>

**2** opens the entropy map. **4** shows the JSON report. For a folder, press **B** to compare files and export the filtered list as CSV or JSON.

## Build from source

Install stable Rust and the [platform dependencies](docs/desktop.md#building-and-running).

```sh
git clone https://github.com/0xIDA/ByteScope.git
cd ByteScope
cargo run --release --locked --manifest-path crates/Cargo.toml -p zrax-desktop --features runtime-shaders
```

## License

[MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE). [Component notices](docs/third-party-firmware-parsers.txt) · [Apeiron](crates/apeiron-core/LICENSE) · [Fonts](web/fonts/README.md)
