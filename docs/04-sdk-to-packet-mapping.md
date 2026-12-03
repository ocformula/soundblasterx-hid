# Aurora Reactive SDK to Packet Mapping

This document maps `ICTLEDMgr` operations and Sound Blaster Connect behavior to actual USB HID packet sequences.

---

## 1. Initialization & First Frame `[HW-Verified]`

When `ICTLEDMgr::Open` + first `ExecuteCommand(CTLEDMGRCMD_SetLedSettings)` runs on Kratos S5:

1. **Device identification & capability queries:** `5A 07 01 02` (firmware string), `0x3A` subcommands `0x0e 01`, `0x10`, `0x1a 05`.
2. **Host slot selection:** `5A 3A 02 0F 05` (activate slot `5`) and `5A 3A 03 08 05 03` (set slot `5` pattern to `Static`).
3. **Every SDK `SetLedSettings` call** sends **3 reports**, even if colors or grouping did not change:
   1. `5A 3A 02 06 01` (Master LED On)
   2. `5A 3A 0D 04 00 03 08 00 02 03 04 05 06 07 08 09` (Assign LEDs 1..8 to groups 2..9)
   3. `5A 3A 25 0A 00 03 01 02 <ABGR × 8>` (Write 8 colors)

**Direct HID optimization `[HW-Verified]`:** After initial setup (`0f 05` → `08 05 03` → `04 ...` → `06 01`), streaming hosts only need to send **1 report per frame** (`0a ...`), sustaining 60 Hz cleanly at ~2 ms ACK latency.

---

## 2. `fPersistent` Flag Behavior

- **Kratos S5 `[HW-Verified]`:** USBPcap capture confirmed that `fPersistent = TRUE` and `fPersistent = FALSE` produce **identical** packets (`5A 3A 02 06 00` for master off). No flash-commit packet is sent for Kratos S5.
- **Sound BlasterX Katana `[Open]`:** Live tests observed that Sound Blaster Connect preserves an "Off" state across AC power loss, whereas a frame left by an SDK client whose exit cleanup did not run (PC shutdown) reappeared after an AC power cycle with the PC off. Further static analysis of `CTHIDRpA.dll` and live Katana capture will determine whether Katana issues a different commit packet or if `CTHIDRpA` handles `fPersistent` per PID.

---

## 3. `RestoreDefaultLedSettings` `[HW-Verified]`

On Kratos S5, `CTLEDMGRCMD_RestoreDefaultLedSettings` does **not** turn LEDs off; it overwrites slot `5` with a `Wave` preset (2000 ms, direction `1`, 8-color rainbow: red, orange, yellow, green, cyan, blue, indigo `0x4B0082`, white).

---

## 4. Sound Blaster Connect Coexistence Conflict `[SBC-RE]` `[HW-Verified]`

Capturing Sound Blaster Connect 2 `3.2.22.0` revealed why running SBC alongside another RGB client causes lighting lockups or overrides:
- SBC polls every ~5 seconds (`03 08 03`, `0b 00 08 03`, `16 04`) and periodically re-asserts `0f 04` (activating slot 4), overwriting slot 5 host lighting.
- Concurrent `SET_REPORT` / Interrupt IN access from two user-space clients on the same HID interface has no device-side ownership lock.

---

## 5. Open SDK Mapping Questions

- Exact mapping of `fGlobalPatternMode` (`TRUE` vs `FALSE`), `dwLedIndex`, `dwFlagForApplySettings`, `fIgnoreProfileID`, and `dwProfileIDMain`/`Sub`.
- Origin of `HRESULT 0x80004005` (`E_FAIL`) and ~60 s `Open()` stalls observed in `CTHID.dll` / `CTHIDRpA.dll`.
- SDK grouping helpers (`PrepareLedGrouping` `xAxis` / `yAxis` / `Mirror`) vs `0x3A 0x04` packet generation.
