<h1 align="center">iotemplate</h1>

<p align="center">
  <strong>Production-ready starter kit for ESP32 firmware in Rust, with CI/CD, git hooks and releases built in.</strong>
</p>

<p align="center">
  <a href="https://github.com/shba007/iotemplate/releases"><img src="https://img.shields.io/github/v/release/shba007/iotemplate?include_prereleases&style=flat-square&color=blue" alt="Latest Release" /></a>
  <a href="https://github.com/shba007/iotemplate/actions/workflows/integrate.yml"><img src="https://img.shields.io/github/actions/workflow/status/shba007/iotemplate/integrate.yml?branch=develop&label=CI&style=flat-square" alt="CI Status" /></a>
  <a href="https://github.com/shba007/iotemplate/actions/workflows/deploy.yml"><img src="https://img.shields.io/github/actions/workflow/status/shba007/iotemplate/deploy.yml?label=CD&style=flat-square" alt="CD Status" /></a>
  <a href="https://github.com/shba007/iotemplate/blob/main/LICENSE"><img src="https://img.shields.io/github/license/shba007/iotemplate?style=flat-square" alt="License" /></a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Svelte-5-FF3E00?style=flat-square&logo=svelte&logoColor=white" alt="Svelte 5" />
  <img src="https://img.shields.io/badge/TypeScript-6-3178C6?style=flat-square&logo=typescript&logoColor=white" alt="TypeScript" />
  <img src="https://img.shields.io/badge/Tailwind_CSS-v4-06B6D4?style=flat-square&logo=tailwindcss&logoColor=white" alt="Tailwind CSS v4" />
  <img src="https://img.shields.io/badge/Rust-esp_toolchain-DEA584?style=flat-square&logo=rust&logoColor=white" alt="Rust (esp toolchain)" />
  <img src="https://img.shields.io/badge/ESP--IDF-v5.5.3-E7352C?style=flat-square&logo=espressif&logoColor=white" alt="ESP-IDF v5.5.3" />
  <img src="https://img.shields.io/badge/esp--idf--svc-0.54-orange?style=flat-square" alt="esp-idf-svc 0.54" />
  <img src="https://img.shields.io/badge/Conventional_Commits-cocogitto-FE5196?style=flat-square" alt="Conventional Commits" />
</p>

---

iotemplate is an opinionated starter for `std` Rust on the ESP32 (ESP-IDF). Every piece of tooling is Rust: git hooks via `cargo-husky`, commit lint, versioning and changelogs via `cocogitto`, flashing via `espflash`. It ships with every feature switched on; delete what you don't need to get a lean project.

### Features

- 🦀 **`std` Rust on ESP-IDF**: `esp-idf-svc` 0.54 on ESP-IDF v5.5.3, `esp` toolchain pinned in `rust-toolchain.toml`.
- 📶 **Wi-Fi with first-run setup (opt-out feature `wifi`)**: no credentials in the firmware or `.env`. On first boot the board opens a password-protected `<project>-setup` access point (password `<project>@123`) with a captive portal at http://192.168.1.1 that scans networks and takes the password; it is stored in flash.
- 🔎 **mDNS (opt-out feature `mdns`)**: the board answers at `http://<project-name>.local`, no IP hunting.
- 🔄 **OTA updates (opt-out feature `ota`)**: two-slot partition table; an **Update** button that installs the latest GitHub release straight from the board, plus a token-protected file upload (`/admin` page and the web app), `scripts/dev.sh ota` and `install`.
- 🌐 **Web frontend (opt-out feature `web`)**: a Svelte 5 + TypeScript + Tailwind v4 app in `web/`, embedded into the firmware at build time and served by the board over HTTP, with a tiny JSON API (`/api/status`, `/api/led`). The UI is dark and drives the LED through an interactive [Rive](https://rive.app) flashlight that stays in sync with the real LED (tap the switch, or change the LED elsewhere and it follows). Assets are gzip-embedded; the Rive runtime is self-hosted by the board, so it works without internet.
- 🪝 **Git hooks, all Rust**: [`cargo-husky`](https://github.com/rhysd/cargo-husky) installs `pre-commit` (gitleaks → rustfmt → opt-in clippy) and `commit-msg` (cocogitto Conventional Commits lint).
- 🤖 **GitHub CI/CD**: PR checks (fmt, clippy `-D warnings`, release build, secret scan, commit lint), an automated release PR with changelog, a GitHub Release, and signed firmware images attached to it.
- 📦 **Release artifacts**: `.elf`, a merged flashable `.bin`, `SHA256SUMS.txt`, plus build-provenance attestations.
- 🧰 **Two portable scripts**: `scripts/dev.sh` (setup, build, flash, monitor, check, init) and `scripts/release.sh`. The serial port is auto-detected; no hardcoded drive letters or COM numbers.
- 🧱 **Workspace layout**: `firmware/` is its own crate for the xtensa target, so host tooling never fights the `esp` toolchain.
- 📚 **One README**: setup, release process and hardware notes in this file; schematic and pinout in [`assets/`](./assets).

---

## Quick Start

### 1. Scaffold from Template

Clone the template with [`giget`](https://github.com/unjs/giget):

```bash
bunx giget@latest gh:shba007/iotemplate#main my-board
cd my-board
```

Or via standard Git:

```bash
git clone https://github.com/shba007/iotemplate.git my-board
cd my-board
rm -rf .git && git init -b develop
```

### 2. Name it

```bash
scripts/dev.sh init my-board your-github-user/my-board
```

### 3. Install tooling and git hooks

```bash
scripts/dev.sh setup
```

This installs `espup`, `ldproxy`, `espflash` and `cocogitto` if missing, installs the `esp` Rust toolchain, creates `.env` from `.env.example`, and installs the git hooks. [Bun](https://bun.sh) is needed for `web/`. On Linux/macOS also `source ~/export-esp.sh`.

### 4. Configure, build, flash

```bash
scripts/dev.sh flash         # builds web/ + firmware, flashes, opens the serial monitor
```

On first boot join the `iotemplate-setup` Wi-Fi (password `iotemplate@123`), open http://192.168.1.1 and pick your network (see "Network, mDNS and OTA"). After that open `http://iotemplate.local/` (the serial log also prints the IP) for the web app. To work on the UI with hot reload against the real board:

```bash
cd web && bun install
VITE_DEVICE_URL=http://<board-ip> bun run dev
```

---

## Project Structure

```text
.
├── .cargo-husky/hooks/   # pre-commit, commit-msg (installed into .git/hooks by cargo-husky)
├── .github/workflows/    # integrate.yml (CI + release PR), release.yml, deploy.yml (CD)
├── .vscode/              # rust-analyzer + recommended extensions
├── assets/               # schematic.dot/.svg (Graphviz) + pinout.svg
├── firmware/             # the ESP32 crate (target: xtensa-esp32-espidf, toolchain: esp)
│   ├── .cargo/config.toml
│   ├── src/{main.rs, wifi.rs, web.rs}
│   ├── build.rs          # links ESP-IDF, injects .env values, embeds web/dist
│   ├── sdkconfig.defaults
│   └── rust-toolchain.toml
├── web/                  # Svelte 5 + TypeScript + Tailwind v4 frontend (bun)
├── hooks/lib.rs          # empty host crate whose only job is to install the hooks
├── scripts/              # dev.sh (setup/build/flash/monitor/check/init), release.sh
├── cog.toml              # commit types, bump + changelog rules
├── Cargo.toml            # host workspace root (hooks crate; firmware is excluded)
└── .env.example          # copy to .env, never commit .env
```

## Project Customization

| File                           | Target Fields / Keys                     | Purpose                                      |
| :----------------------------- | :--------------------------------------- | :------------------------------------------- |
| `scripts/dev.sh init`          | run once                                 | Renames crate, repo URLs, cog remote         |
| `firmware/Cargo.toml`          | `description`, `authors`, `repository`   | Crate metadata                               |
| `firmware/.cargo/config.toml`  | `MCU`, `build.target`, `ESP_IDF_VERSION` | Chip and ESP-IDF version (see "Other chips") |
| `firmware/sdkconfig.defaults`  | `CONFIG_*`                               | ESP-IDF build configuration                  |
| `.env`                         | `OTA_TOKEN`                              | Optional build-time admin token (git-ignored) |
| `web/index.html`, `web/package.json` | title, name                        | Frontend identity                            |
| `cog.toml`                     | `owner`, `repository`, `[commit_types]`  | Changelog links and bump rules               |
| `.github/workflows/deploy.yml` | `CHIP`                                   | Chip used to build the merged flash image    |

## Network, mDNS and OTA

- **First-run Wi-Fi setup.** No credentials are built in. On first boot (or when the saved network can't be joined) the board opens a Wi-Fi network named `iotemplate-setup` (password `iotemplate@123`) with a captive portal: join it from a phone, then open **http://192.168.1.1** if the page does not appear by itself, pick your network from the scan list, type the password and optionally an *admin token*, then save. The board reboots and joins; the credentials live in flash and survive updates. If the saved network is unreachable the portal comes back and the board retries it every 5 minutes. Use `http://iotemplate.local/admin` → **Forget Wi-Fi** (needs the token) to start over.
- **mDNS.** Once online the board is `http://iotemplate.local` (hostname = crate name, `firmware/src/mdns.rs`). `bun run dev` proxies to it; set `VITE_DEVICE_URL=http://<ip>` if your network blocks mDNS.
- **Updating from the board's own page.** `http://iotemplate.local/admin` (the web app's firmware card does the same) offers two ways:
  - **Check / Update**: the board looks up the project's latest GitHub release, downloads `iotemplate-<tag>.ota.bin` over HTTPS and flashes it. No token needed, since it can only install the official release.
  - **Upload**: choose a `.ota.bin` and give the admin token (the one from the setup portal, or `OTA_TOKEN` from `.env` for locally built firmware).
- **Updating from the terminal.** `scripts/dev.sh ota` builds and uploads (`--release[=tag]` uploads a published image instead); `scripts/dev.sh install` flashes a published release over USB.
- **Rollback.** A new image is marked valid once it boots and serves HTTP. Automatic bootloader rollback is not enabled: if a bad image boots but never serves, reflash over USB.
- **Serial port.** `scripts/dev.sh flash` and `monitor` auto-detect the port (`espflash` matches known dev-board USB chips and asks if there are several). `scripts/dev.sh ports` lists them; `ESPFLASH_PORT=COM3` pins one.

## Scripts

Plain bash; on Windows use Git Bash.

| Command                          | Purpose                                                                           |
| :------------------------------- | :-------------------------------------------------------------------------------- |
| `scripts/dev.sh setup`           | Install tooling, create `.env`, install git hooks                                 |
| `scripts/dev.sh build [--release]` | Build `web/` then the firmware                                                  |
| `scripts/dev.sh flash [--release]` | Build, flash, open the serial monitor (`ESPFLASH_PORT=COM3` to pick a port)     |
| `scripts/dev.sh monitor`         | Serial monitor only                                                               |
| `scripts/dev.sh install [tag]` | Flash a published GitHub release (latest by default) over USB, checksum-verified, no toolchain build |
| `scripts/dev.sh ports`           | List detected serial ports                                                        |
| `scripts/dev.sh ota [host]`      | Build `--release` and update the board over Wi-Fi (default `<project>.local`)     |
| `scripts/dev.sh check`           | What CI runs: web type-check, fmt, clippy `-D warnings`, release build            |
| `scripts/dev.sh init <name> [owner/repo]` | Rename the template for your project                                     |
| `scripts/release.sh version <x.y.z>` | Sync Cargo and `package.json` versions (called by `cog bump`)                 |
| `scripts/release.sh notes <x.y.z>`   | Print one version's section from `CHANGELOG.md` (used by `release.yml`)       |

## Web frontend

`web/` is a Svelte 5 + TypeScript + Tailwind v4 app built with Bun and [Vite+](https://vite.dev). `scripts/dev.sh build` runs `bun run build`, and `firmware/build.rs` embeds every file of `web/dist` into the firmware (`include_bytes!`). The board serves them, so there is no separate hosting.

| Endpoint                 | Purpose                                                             |
| :----------------------- | :------------------------------------------------------------------ |
| `GET /`                  | The embedded app                                                    |
| `GET /api/status`        | `{"version":"0.1.0","uptime_s":12,"led":false}`                     |
| `POST /api/led`          | Body `{"on":true}`; sets the onboard LED, returns the status        |

Frontend scripts (`cd web`): `bun run dev` (HMR, proxies `/api` to `VITE_DEVICE_URL`), `build`, `check` (svelte-check + tsc), `lint`, `format`. `typescript` is pinned to 6.x because `svelte-check` does not support 7 yet.

## Git Hooks

[`cargo-husky`](https://github.com/rhysd/cargo-husky) copies `.cargo-husky/hooks/*` into `.git/hooks/` the first time the root host crate is built, i.e. on `cargo test` (done by `scripts/dev.sh setup`). The firmware crate can't do this itself because it only builds for the xtensa target.

| Hook         | What it does                                                                                           |
| :----------- | :----------------------------------------------------------------------------------------------------- |
| `pre-commit` | `gitleaks` on the staged diff (blocks on a finding), `svelte-check` when `web/` changed, `rustfmt` on staged `.rs` files (re-staged) |
| `commit-msg` | `cog verify`: the message must follow [Conventional Commits](https://www.conventionalcommits.org)      |

Clippy against the firmware needs the esp toolchain and is slow, so it is opt-in locally and always on in CI:

```bash
HUSKY_CLIPPY=1 git commit -m "feat: add sensor driver"
```

Allowed types: `feat fix perf refactor docs style test build ci chore revert`. Skip hooks only in emergencies (`git commit --no-verify`); CI re-checks everything.

## CI/CD

Branching model: work on `develop`, release from `main`.

```text
 commits ──▶ develop ──▶ [integrate.yml]  web check/build · build · fmt · clippy · gitleaks
                              │
                              └─▶ opens "ci(release): update version" PR (version bump + CHANGELOG)
                                      │  merge into develop
 develop ──▶ main  (MERGE COMMIT, don't squash)
                              │
                       [release.yml]  creates GitHub Release v<version> with the changelog
                              │  release.published
                       [deploy.yml]   builds firmware → .elf + merged .bin + SHA256SUMS + provenance
```

| Workflow        | Trigger                | Result                                                               |
| :-------------- | :--------------------- | :------------------------------------------------------------------- |
| `integrate.yml` | PR, push to `develop`  | Checks; on `develop` also the release PR via `cog bump --auto`       |
| `release.yml`   | push to `main`         | `gh release create` when `firmware/Cargo.toml`'s version is untagged |
| `deploy.yml`    | release published      | Firmware assets uploaded to the release                              |

> [!WARNING]
> Release assets are public. CI builds never get your `.env`; `build.rs` falls back to `.env.example`, so a released image carries no secrets and no admin token (set one in the setup portal). Wi-Fi is entered on the board, so a released image works on any network. Don't wire repo secrets into `deploy.yml` unless the repository is private.

### Releasing

1. **Develop.** Commit to `develop` (directly or via PRs) with Conventional Commits. The `commit-msg` hook and the `commits` CI job both enforce this.
2. **Release PR.** A green push to `develop` runs `cog bump --auto`. If there is at least one releasable commit it opens or updates a single PR `release/update-version` → `develop` titled `ci(release): update version`. `scripts/release.sh version` (a cocogitto `pre_bump_hook`) writes the new version into `Cargo.toml`, `Cargo.lock` and `web/package.json`; `CHANGELOG.md` gets the new section and the PR body holds the same notes. No releasable commits means no PR.
3. **Merge the release PR** into `develop`. Nothing is published yet, and CI skips this push (its message contains `ci(release):`).
4. **Promote** `develop` → `main` with a **merge commit** (not squash/rebase, or `cog` can't find the previous tag in `develop`'s history).
5. **Release.** `release.yml` creates the GitHub Release at that commit using the `CHANGELOG.md` section, unless `v<version>` is already tagged.
6. **Deploy.** The published release triggers `deploy.yml`: `<name>-<tag>.elf`, `<name>-<tag>.bin` (merged image, flash at `0x0`), `SHA256SUMS.txt` and a provenance attestation.

| Commit type                                                           | Effect                                  |
| :-------------------------------------------------------------------- | :-------------------------------------- |
| `feat`                                                                | minor                                   |
| `fix`, `perf`, `refactor`, `docs`, `style`, `test`, `build`, `revert` | patch                                   |
| `ci`, `chore`                                                         | no release, hidden from the changelog   |
| any type with `!` / `BREAKING CHANGE:`                                | minor below `1.0.0`, major from `1.0.0` |

**One-time GitHub setup:**

- Repository secret **`GH_PAT`**: fine-grained token with *Contents: read & write*. Needed because releases created with the default `GITHUB_TOKEN` do not trigger `deploy.yml`.
- *Settings → Actions → General → Workflow permissions*: enable **Allow GitHub Actions to create and approve pull requests**.
- Default branch `main`; create `develop` from it.

Flashing a released image:

```bash
espflash write-bin 0x0 <name>-<tag>.bin
sha256sum -c SHA256SUMS.txt
gh attestation verify <name>-<tag>.bin --repo <owner>/<repo>
```

By hand: `cog bump --auto --dry-run` (next version), `cog bump --auto` (bump, changelog, commit, tag), `cog changelog --at v1.2.3`.

## Hardware notes

### LED pin

The web flashlight and the blink example drive one LED. `LED_PIN` (default `2`) and `LED_ACTIVE_LOW` (default `false`)
in `.env` choose the pin and polarity. Many DevKits have an LED on GPIO2, some boards have none (only a power LED): wire
an external LED with a resistor to any free output pin and set `LED_PIN`. Rebuild and reflash after changing it.

### Schematic and pinout

![iotemplate wiring schematic](./assets/schematic.svg)

Source: [`assets/schematic.dot`](./assets/schematic.dot) ([Graphviz](https://graphviz.org), plain text). Edit it, then re-render with
`dot -Tsvg assets/schematic.dot -o assets/schematic.svg`. Blue = logic, red = power, black = ground, orange = motor,
purple dashed = wireless.

![iotemplate pinout](./assets/pinout.svg)

Pinout overlay on the ESP32-DevKitC board art ([`assets/pinout.svg`](./assets/pinout.svg), editable SVG; open it full size to zoom).

| Pin     | Use                                           |
| :------ | :-------------------------------------------- |
| GPIO2   | Onboard LED (optionally an external LED + 330 Ω) |
| GPIO1/3 | UART0 TX/RX through the USB-serial bridge     |
| 3V3     | Optional sensors (≤ ~500 mA)                  |
| GND     | Common ground                                 |

### Board facts

| Item            | Value (classic ESP32 DevKit)                                               |
| :-------------- | :------------------------------------------------------------------------- |
| Onboard LED     | `GPIO2` (used by the template)                                             |
| Boot button     | `GPIO0` (hold during reset to enter the serial bootloader)                 |
| USB-UART        | CP2102 / CH340 / CH9102: no native USB, so flashing goes over a COM port   |
| Strapping pins  | `GPIO0, 2, 5, 12, 15`: avoid pulling them at boot                          |
| ADC2            | Unavailable while Wi-Fi is active; use ADC1 (`GPIO32-39`)                  |
| Input-only pins | `GPIO34-39` (no output, no internal pull-ups)                              |

If the board doesn't enter download mode by itself, hold `BOOT`, tap `EN`, release `BOOT` when `Connecting...` appears. Pin a serial port with `ESPFLASH_PORT=COM3` (Windows) or `/dev/ttyUSB0` (Linux).

## Removing features

Everything is enabled by default; each feature is a few clearly marked blocks (`// feature: x` ... `// end feature: x`).

### Remove the web frontend (keep Wi-Fi)

1. `firmware/Cargo.toml`: delete the `web` feature and drop it from `default`.
2. Delete `firmware/src/web.rs` and `web/`.
3. `firmware/src/main.rs`: delete the `// feature: web` blocks and the `#[cfg(feature = "web")]` LED line (keep the blink branch).
4. `firmware/build.rs`: delete `content_type`, `collect`, `embed_web_assets` and the `feature: web` block.
5. In `.github/workflows/`: delete the `Setup Bun` and `Build Web App` steps (`integrate.yml`, `deploy.yml`); `.cargo-husky/hooks/pre-commit`: delete step 2; `dev.sh` keeps working (it skips `web/` when absent).

### Remove Wi-Fi (also removes the web frontend)

1. Do the web removal above.
2. `firmware/Cargo.toml`: delete the `wifi` feature and set `default = []`.
3. Delete `firmware/src/{wifi.rs,portal.html,store.rs}` and the `feature: wifi` blocks in `main.rs`; drop `serde_json` from `Cargo.toml`.

To merely build without a feature: `cargo build --no-default-features`.

### Remove mDNS or OTA

- **mDNS:** delete the `mdns` feature, `src/mdns.rs`, its `// feature: mdns` lines in `main.rs` and the `espressif/mdns` entry under `extra_components`.
- **OTA:** delete the `ota` feature, `src/ota.rs` and `src/admin.html`, the `ota::register` call in `web.rs`, the `OTA_TOKEN` block in `.env.example` / `build.rs`, the OTA card in `web/src/App.svelte`, `uploadFirmware` / `getUpdate` / `startUpdate` in `web/src/lib/api.ts`, `cmd_ota` in `dev.sh`, `partitions.csv` and the `--partition-table` flags.

### Remove other pieces

| To drop…            | Do                                                                                                    |
| :------------------ | :---------------------------------------------------------------------------------------------------- |
| Release automation  | Delete `release.yml`, `deploy.yml`, the `release` job in `integrate.yml`, `cog.toml`'s bump hook, `scripts/release.sh` |
| Secret scanning     | Remove the `secrets` job in `integrate.yml` and the gitleaks block in `.cargo-husky/hooks/pre-commit` |
| Git hooks           | Delete `.cargo-husky/`, `hooks/`, root `Cargo.toml`, then `.git/hooks/{pre-commit,commit-msg}`        |
| VS Code settings    | Delete `.vscode/`                                                                                     |
| Schematic / pinout  | Edit `assets/schematic.dot` and `assets/pinout.svg`, or delete `assets/` and the "Hardware notes" section |

## Other chips

The template targets the classic ESP32 (Xtensa). For others change `firmware/.cargo/config.toml` (`build.target`, `MCU`) and `CHIP` in `deploy.yml`:

| Chip                        | `build.target`                                                   | Toolchain / extra                         |
| :-------------------------- | :--------------------------------------------------------------- | :---------------------------------------- |
| ESP32 / S2 / S3             | `xtensa-esp32{,s2,s3}-espidf`                                    | `channel = "esp"`                         |
| ESP32-C3 / C6 / H2 (RISC-V) | `riscv32imc-esp-espidf` (C3) / `riscv32imac-esp-espidf` (C6, H2) | `nightly` + `rust-src`, no Xtensa fork    |
| ESP8266                     | not supported by ESP-IDF                                         | needs a separate `no_std` project         |

## Troubleshooting

- **Windows: `Too long output directory`.** esp-idf-sys caps `OUT_DIR` at 88 characters, which a normal project path exceeds. `firmware/.cargo/config.toml` sets `ESP_IDF_PATH_ISSUES = "warn"` so the build proceeds in-project. If you still hit `path too long` errors deep in the ESP-IDF build, enable Windows long paths (`LongPathsEnabled=1`, then `git config --system core.longpaths true`) or keep the repo in a shallower folder.
- **`Tool doesn't match supported version` from CMake after changing `ESP_IDF_VERSION`.** The old CMake cache in the target dir still points at the previous toolchain. Delete the target dir (`cargo clean`, or remove `$CARGO_TARGET_DIR`) and rebuild.
- **`web/dist not found` warning.** Run `scripts/dev.sh build` (or `bun run build` in `web/`) before a plain `cargo build`.
- **`rust-analyzer` shows errors in `main.rs`.** Open the repo root (not `firmware/`) so `.vscode/settings.json` applies, and install the `esp` toolchain.
- **Wrong or no serial port.** `ESPFLASH_PORT=COM3 scripts/dev.sh flash` (or `/dev/ttyUSB0`).
- **`cog: command not found` in the hook.** `cargo install cocogitto --locked`. The hook only warns and skips when it's missing; CI still lints.
- **Hooks not firing.** Run `cargo test` at the repo root once.

## License

MIT

## Credits

- Flashlight UI animation by [matthew.jedrzejewskI](https://rive.app/marketplace/19227-36161-flashlight-ui/), licensed [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
