# Non-Lighting `0x5A` Commands (Reference)

The same `0x5A` framing and HID interface (Interface `4` on the Kratos S5) also carry audio, DSP, EQ, and routing commands. Many of these commands also appear on the Sound BlasterX G6. All IDs listed below are top-level `0x5A` command bytes (byte `1` of the frame), distinct from `0x3A` lighting subcommands at byte `3` (for example, top-level `0x1a` below is unrelated to `0x3A` subcommand `0x1a`). This summary cross-references our Kratos S5 captures with [`therion23/KatanaHacking`](https://github.com/therion23/KatanaHacking) (`USB.md`) and [`RizeCrime/linuxblaster_control`](https://github.com/RizeCrime/linuxblaster_control) (`UsbProtocol.md`, MIT).

| Command | Name | Observed / Documented Role | Source |
| :---: | :--- | :--- | :--- |
| `0x05` | `DeviceIdentify` | Device identification query during init | `[HW-Verified]` `[External-Ref]` |
| `0x07` | `SystemInfo / Firmware` | `07 01 00` VID/PID/Rev; `07 01 02` FW string; `07 01 03` serial string | `[HW-Verified]` `[External-Ref]` |
| `0x11` | `DSP Feature Read (GetFeature)` | Read `0x5A` DSP / EQ feature registers (`0x95` mic, `0x96` SBX/EQ, `0x97` decoder; not USB HID `GetFeature`) | `[External-Ref]` |
| `0x12` | `DSP Feature Write (SetFeature)` | Write single `0x5A` DSP / EQ feature register (not USB HID `SetFeature`) | `[External-Ref]` |
| `0x1a` | `Profiles` | Audio/device profile selection (`1a 03 00 02 <slot>`) | `[External-Ref]` `[SDK-RE]` |
| `0x1c` | `Copy Profile` | Copy profile slot (`1c 04 03 02 <dst> <src>`, sent by `CTHIDRpA` during Katana scratch-slot initialization) | `[SDK-RE]` |
| `0x20` | `GetHardwareId` | Hardware ID query | `[HW-Verified]` `[External-Ref]` |
| `0x23` | `Volume` | Unsolicited volume notification from Katana (`00 <vol> 00`) | `[External-Ref]` |
| `0x26` | `GlobalProfile` | SBX / Scout Mode / Voice Clarity profile bitmask | `[External-Ref]` |
| `0x2c` | `OutputSelect` | Speakers vs Headphones output routing (`2c 01 01` observed on Kratos S5 init) | `[HW-Verified]` `[External-Ref]` |
| `0x30` | `GetDspVersion` | DSP version query | `[HW-Verified]` `[External-Ref]` |
| `0x9c` | `InputSelect` | Katana input source (`0x01` BT, `0x04` AUX, `0x07` Optical, `0x09` USB, `0x0c` PC) | `[External-Ref]` |

> **Scope Note:** `soundblasterx-hid` currently focuses on `0x3A` lighting and Aurora SDK mapping. Audio/DSP commands are documented here as reference for completeness and potential future expansion.
