# soundblasterx-hid

Protocol documentation, test vectors, and a Rust library/CLI for Creative Sound BlasterX USB HID devices (currently focused on RGB lighting), without Creative's Windows-only software.

| Device | VID:PID | LEDs | Status |
| :--- | :---: | :---: | :--- |
| **Sound BlasterX Kratos S5** | `041E:30CA` | 8 (4 left + 4 right) | Lighting protocol verified on hardware |
| **Sound BlasterX Katana** | `041E:3247` | 49 | Direct HID lighting tested on hardware; capture and analysis in progress |

This project documents the `0x5A` USB HID protocol these devices use, and how Creative's Aurora Reactive SDK and Sound Blaster Connect map their operations to packets, so other software and platforms can control the devices directly.

**Status:** early stage. `sbx-ctl` currently only lists devices; lighting control is not implemented yet.

**Not supported:** Sound Blaster Katana V2 / V2X use a different protocol (USB serial); see [`v2x`](https://crates.io/crates/v2x).

## Documentation

| Document | Contents |
| :--- | :--- |
| [`docs/00-methodology.md`](docs/00-methodology.md) | Repository content rules, evidence tags, and analysis baselines |
| [`docs/01-sdk-architecture.md`](docs/01-sdk-architecture.md) | Aurora Reactive SDK DLL stack (`CTLEDMgr` → `CTHIDRpA` → `CTHID`) and USB vs PCIe routing |
| [`docs/02-transport-and-framing.md`](docs/02-transport-and-framing.md) | USB HID transport, `0x5A` framing, ACK format (`5A 02 0A`), and unsolicited notifications |
| [`docs/03-lighting-protocol-0x3a.md`](docs/03-lighting-protocol-0x3a.md) | `0x3A` lighting subcommands, customization encoding, ABGR color order, profile slots |
| [`docs/04-sdk-to-packet-mapping.md`](docs/04-sdk-to-packet-mapping.md) | `ICTLEDMgr` API calls and flags (`fPersistent`, `RestoreDefault`) mapped to packets; Sound Blaster Connect conflicts |
| [`docs/05-devices/katana.md`](docs/05-devices/katana.md) | Sound BlasterX Katana: hardware details, software/firmware notes, open questions |
| [`docs/05-devices/kratos-s5.md`](docs/05-devices/kratos-s5.md) | Sound BlasterX Kratos S5: LED layout, LED button behavior, latency measurements |
| [`docs/06-non-lighting-commands.md`](docs/06-non-lighting-commands.md) | Non-lighting `0x5A` commands on the same HID interface (reference only) |
| [`docs/07-test-records.md`](docs/07-test-records.md) | Devices, firmware, hosts, and software versions behind every hardware-verified claim |

## Repository Layout

```text
soundblasterx-hid/
├── Cargo.toml          # Rust workspace
├── docs/               # Protocol and SDK reverse-engineering documentation
├── test-vectors/       # Language-neutral JSON test vectors
├── crates/
│   ├── sbx-proto/      # Protocol encoder/decoder (no OS or HID dependencies)
│   ├── sbx-hid/        # USB HID transport via hidapi
│   └── sbx-cli/        # Command-line tool (sbx-ctl)
├── tools/              # Python 3 USBPcap capture decoders
└── udev/               # Linux udev rules for non-root access
```

## Build and Usage

Requires Rust 1.85 or newer (edition 2024).

```sh
cargo build --release
./target/release/sbx-ctl list
```

On Linux, building `hidapi` requires `pkg-config` and the `libudev` development package. To access the devices without root, install the udev rules:

```sh
sudo cp udev/70-soundblasterx-hid.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules && sudo udevadm trigger --subsystem-match=hidraw
```

## Caution

Lighting commands change the device's lighting profile slots (for example, host lighting overwrites profile slot 5 on the Kratos S5), and whether some settings persist across power cycles is not fully understood yet. Use at your own risk.

## Contributing

Captures and test results from Sound BlasterX Katana owners are especially welcome. Please open an issue first. Raw USB captures include device serial numbers, so do not attach them publicly.

## Repository Content Policy

This repository contains only original specifications, test vectors, and code. It does **not** contain:

- Creative binaries (`.dll`, `.exe`) or SDK headers (`.h`)
- Raw decompiler output
- Raw `.pcap` captures or device serial numbers

## Credits and References

- [`rajkosto/SBAuroraR.NET`](https://github.com/rajkosto/SBAuroraR.NET) — .NET wrapper for the Aurora Reactive SDK; reference for SDK usage and device IDs.
- [`antonpup/Aurora`](https://github.com/antonpup/Aurora) — Sound BlasterX device integration used as a reference.
- [`therion23/KatanaHacking`](https://github.com/therion23/KatanaHacking) — USB HID (`USB.md`) and IR documentation for the Sound BlasterX Katana.
- [`RizeCrime/linuxblaster_control`](https://github.com/RizeCrime/linuxblaster_control) — Sound BlasterX G6 `0x5A` protocol reference (`UsbProtocol.md`), cross-referenced for shared non-lighting commands.
- [`v2x`](https://crates.io/crates/v2x) — Katana V2 / V2X library and CLI; model for this project's crate + CLI structure.

## License

- **Code, test vectors, tools, and udev rules** (`crates/`, `test-vectors/`, `tools/`, `udev/`): Mozilla Public License 2.0 (`MPL-2.0`) — see [`LICENSE`](LICENSE).
- **Documentation** (`docs/`): Creative Commons Attribution-ShareAlike 4.0 International (`CC-BY-SA-4.0`) — see [`docs/LICENSE`](docs/LICENSE).

This project is not affiliated with or endorsed by Creative Technology Ltd. Creative, the Creative logo, Sound Blaster and the BlasterX logo are trademarks or registered trademarks of Creative Technology Ltd in the United States and/or other countries. All other trademarks are the property of their respective owners.
