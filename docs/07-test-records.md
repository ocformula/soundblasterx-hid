# Test Records

Every `[HW-Verified]` claim in `docs/` comes from one of the test records below. Each record states the device, its firmware, the host, and the exact software versions used, because results may differ between firmware and software versions.

Device serial numbers are never recorded here.

## Record Fields

| Field | Content |
| :--- | :--- |
| Date | Test date and time (KST) |
| Device | Model, `VID:PID`, `bcdDevice`, firmware string (`5A 07 01 02` or vendor software) |
| Host | OS, edition, and build (Windows) or distribution and kernel (Linux) |
| Software | Vendor software and SDK DLL versions, capture tool version, test tool and its version (for programs from this repository: the commit and the Rust toolchain version) |
| Tested | What was exercised |
| Used by | Documents that rely on this record |

Values that were not recorded at test time are marked *not recorded*.

---

## R1 — Kratos S5: Aurora SDK and Sound Blaster Connect 2 capture (Windows)

| Field | Content |
| :--- | :--- |
| Date | 2026-11-28 16:43–16:51 KST |
| Device | Sound BlasterX Kratos S5, `041E:30CA`, `bcdDevice 0x1010`, firmware `1.1.170323.1430` |
| Host | Windows 11 Pro 10.0.26300 |
| Software | Aurora Reactive SDK `v0.9.0.0 RC1` x64 (`CTLEDMgr.dll 0.9.0.0`, `CTHIDRpA.dll 1.7.11.0`, `CTHID.dll 1.7.11.0`); Sound Blaster Connect 2 `3.2.22.0`; USBPcapCMD `1.5.4.0` |
| Tested | 48 scripted SDK steps (`SetLedSettings` with static, wave, pulsate, grouping, persistent and restore-default variants), 11 LED button presses, Wave Rainbow selected in Sound Blaster Connect 2 |
| Used by | `02` (framing, ACK, notifications), `03`, `04`, `05-devices/kratos-s5.md`, `test-vectors/` |

## R2 — Kratos S5: direct HID test without Creative software (Windows)

| Field | Content |
| :--- | :--- |
| Date | 2026-11-28 17:06–17:12 KST |
| Device | Same unit as R1 |
| Host | Same as R1 |
| Software | Standalone .NET 10 test program using HidSharp `2.6.4` (not part of this repository); Creative software not running |
| Tested | Setup sequence, single-report color streaming at 30 Hz and 60 Hz (ACK latency), LED positions, alpha as brightness, groups `1..8` in static mode, Wave direction, Pulsate, LED button notifications, slot 5 overwrite |
| Used by | `03`, `04` (direct HID optimization), `05-devices/kratos-s5.md` |

## R3 — Kratos S5: Linux operation

| Field | Content |
| :--- | :--- |
| Date | 2026-11-28 |
| Device | Same unit as R1 |
| Host | CachyOS (GNOME, Wayland); kernel *not recorded* |
| Software | Separate HID host program implementing this protocol, not part of this repository (HidSharp `2.6.4`) |
| Tested | Lighting control through `hidraw`, lighting off on `SIGTERM` |
| Used by | `05-devices/kratos-s5.md` |

## R4 — Sound BlasterX Katana: Aurora SDK observations (Windows)

| Field | Content |
| :--- | :--- |
| Date | 2026-11-08 to 2026-11-19 |
| Device | Sound BlasterX Katana, `041E:3247`, `bcdDevice 0x0206` (read in R5; firmware string *not recorded*) |
| Host | Windows 11 Home (build at test time *not recorded*; 10.0.26300 in R5) |
| Software | Aurora Reactive SDK `v0.9.0.0 RC1` x64 DLLs (same files as R1, SHA-256 checked) driven by a separate SDK client program, not part of this repository; Sound Blaster Connect 2 `3.4.06.03` installed (whether it was running during each test *not recorded*) |
| Tested | LED count and order, exit cleanup (master off and global pattern mode), Sound Blaster Connect profile switching after exit, lighting state after PC shutdown and AC power cycle; on 2026-11-19, a `SetLedSettings` failure with `0x80004005` followed by `Open()` calls that took about 60 s, until the soundbar was power cycled |
| Used by | `02` (`Open()` stalls), `04` (`fPersistent`, `Open()` stalls), `05-devices/katana.md` |

## R5 — Sound BlasterX Katana: device and software inventory (Windows, read-only)

| Field | Content |
| :--- | :--- |
| Date | 2026-12-03 |
| Device | Same unit as R4: `bcdDevice 0x0206` (`REV_0206`) |
| Host | Windows 11 Home 10.0.26300.10075 (same host as R4) |
| Software | Sound Blaster Connect 2 `3.4.06.03` (installed 2025-07-13), Sound Blaster USB Audio Drivers Installer `1.0.03.02`; Windows Plug and Play device properties read with PowerShell |
| Tested | USB interfaces and HID usages (interface `0` audio, `3` consumer control `0x000C/0x0001`, `4` vendor `0xFF00/0x0001`); versions and architecture of the LED stack DLLs installed by Sound Blaster Connect 2. No commands were sent to the device |
| Used by | `00`, `01`, `02`, `05-devices/katana.md`, `udev/` |

## R6 — Sound BlasterX Katana: direct HID probe (Windows)

| Field | Content |
| :--- | :--- |
| Date | 2026-12-03 |
| Device | Same unit as R4/R5 (`041E:3247`, `bcdDevice 0x0206`, firmware `2.6.220401.080` via `5A 07 01 02`) |
| Host | Same as R5 (`Windows 11 Home 10.0.26300.10075`) |
| Software | Standalone .NET 10 direct-HID test program using HidSharp `2.6.4` (not part of this repository); Creative software not running |
| Tested | Firmware query (`5A 07 01 02`), capability queries (`3A 00` = 49, `3A 0e 01` = 6, `3A 14` = 32), slot names via `3A 16` (`0`/`1` "Lights Off", `2` "Wave Rainbow", `3` "Solo Orange", `4` "Aurora", `5` "Lights Off"; names stored on this unit) and slot `5` pattern `Static` via `3A 09`, 49-LED `0x04` (`len = 54`) + 4-packet `0x0a` (`14 + 14 + 14 + 7`, `start_group` `0x02`/`0x10`/`0x1E`/`0x2C`) 60-frame 30 Hz streaming (240 chunks, 0 timeouts/rejects, avg 1.86 ms/chunk, 7.43 ms/frame), and `0x3A 0x0F 05` rejection (`status 0x81`) |
| Used by | `00`, `03`, `04`, `05-devices/katana.md` |

## R7 — Sound BlasterX Katana: direct HID coexistence with Sound Blaster Connect 2 (Windows)

| Field | Content |
| :--- | :--- |
| Date | 2026-12-03 |
| Device | Same unit as R4–R6 (`041E:3247`, `bcdDevice 0x0206`, firmware `2.6.220401.080`) |
| Host | Same as R5/R6 (`Windows 11 Home 10.0.26300.10075`) |
| Software | Elevated .NET 10 direct-HID host program using HidSharp `2.6.4` (not part of this repository) running concurrently with non-elevated Sound Blaster Connect 2 `3.4.06.03` (`CTHIDRpA.dll`/`CTHID.dll 1.7.45.0`) |
| Tested | Launching and operating Sound Blaster Connect 2 during live 49-LED `0x3A 0x0A` streaming: without `MutexForHIDReport` or with default admin-only DACL (reproduced `AccessViolationException` in `ICTHIDRpA::GetDeviceControlParam` during `GetCreativeLedSlotProfileName`, and observed replicated `0x3A 0x10` startup replies), vs. sharing both `Global\MutexForHostBasedLightingEffects_...` and `Global\MutexForHIDReport_...` with `D:(A;;GA;;;AU)` DACL and per-transaction locking (zero crashes, no lighting interruption, and working lighting-off control in SBC 2) |
| Used by | `01`, `04`, `05-devices/katana.md` |
