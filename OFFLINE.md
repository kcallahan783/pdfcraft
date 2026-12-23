# PDFCraft offline desktop

Use the desktop executable or the local CLI from this fork. The upstream README describes other builds. No preference, launcher flag, saved update setting or environment variable turns external services back on here.

The fork disables update checks, installation on exit, the Windows update helper, browser and mail links, linked external PDFs, the window agent bridge, TCP control and CLI MCP. System printer queues can forward jobs, so this build blocks the spooler and discovery. Keep PDF output local. Office conversion and external Tesseract launches are blocked. Local OCR still needs the two matching model files. Bundled fonts and local system fonts are usable. No npm process is needed.

## Frozen build

On a trusted connected staging machine with a matching Rust toolchain, platform libraries and Git, use the repository root. Skip staging if you have the matching vendor archive.

```sh
CARGO_NET_OFFLINE=false cargo vendor --locked --versioned-dirs offline-vendor > .cargo/vendor.toml
```

Keep a verified copy of the checkout, vendor directory, .cargo/vendor.toml, toolchain, native development packages and any approved fonts, OCR models and translations together. The translation revision is in craft-i18n.rev. Control the optional CRAFT_FONTS_DIR and sibling directories. On the disconnected builder run

```sh
cargo --config .cargo/vendor.toml build --frozen --release -p pdfcraft -p pdfcraft-cli
```

Launch target/release/pdfcraft directly. The optional CLI runs local file commands. Do not run development helpers on the secure machine. Cargo and Git can fetch sources during connected staging. Rustup can fetch missing tools. xtask corpus uses Git to fetch pdf.js. Packaging, Flatpak installation, release automation and the separate browser target (including same-origin OCR fetches) are outside this desktop procedure.

## Deployment

Deny outbound traffic and inbound listeners at the OS or VM boundary, including DNS, IPv6, helper processes and proxies. Keep untrusted PDFs away from secrets. Disable network drives, cloud-backed folders, synced clipboard, crash uploads and browser or portal delegation. Use a clean profile with no old launcher or scheduled updater. The system file picker, accessibility and certificate services are separate processes. The app cannot enforce host policy. Flatpak manifests omit network, host update and printer permissions. Local logs, recovery data, recent document paths and caches can still contain sensitive data.

Pin the reviewed revision and hashes. Treat changed source, dependencies or installers as a new review. Cargo offline mode is a default for builds and can be overridden. It is not a process firewall.
