# Aurora Reactive SDK to Packet Mapping

This document maps `ICTLEDMgr` operations and Sound Blaster Connect behavior to actual USB HID packet sequences.

---

## 1. Initialization & First Frame

When `ICTLEDMgr::Open` + first `ExecuteCommand(CTLEDMGRCMD_SetLedSettings)` runs on Kratos S5 (Katana differences are noted per step):

1. **Scratch-slot preparation (`CopyToLedScratchSlotProfileAndSetItAsActive`) `[SDK-RE]` `[HW-Verified]`:** Queries `0x3A 0x0e 0x01` (`Get LED Slot Support` → `6`) and `0x3A 0x10` (`Get Active LED Slot`). If the active slot is not the last slot (`5`), `CTHIDRpA` sends **`5A 3A 03 1A 05 <active>`** (`Copy LED Profile`, e.g., `5A 3A 03 1A 05 00` when active slot is `0`) and **`5A 3A 02 0F 05`** (`Set Active LED Slot`).
   - On **Katana (`0x3247`)**, the equivalent scratch-slot helper (`CopyToAudioScratchSlotProfileAndSetItAsActive`) instead sends top-level **`5A 1C 04 03 02 <last> 00`** + **`5A 1A 03 00 02 <last>`** when the active audio profile slot is `0` `[SDK-RE]` `[SBC-RE]`. In R6, Katana rejected `5A 3A 02 0F 05` (`0x3A 0x0F`) with `status 0x81` `[HW-Verified]`.
2. **Mode selection `[SDK-RE]` `[HW-Verified]`:** Queries `0x3A 0x09 0x05` (`Get Mode`) and writes `5A 3A 03 08 05 03` (`Set Mode` slot `5` → `Static`) if needed.
   - On **Katana**, step 1 switches slots only when the active profile slot is `0`, so the slot this step targets is not necessarily `5`; which slot the SDK queries and sets on Katana has not been confirmed `[Open]`.
3. **Every SDK `SetLedSettings` call** sends **3 reports** (or `1 + 1 + 4 = 6` reports for Katana's 49 LEDs), even if colors or grouping did not change `[SDK-RE]` `[HW-Verified]`:
   1. `5A 3A 02 06 01` (Master LED On)
   2. `5A 3A 0D 04 00 03 08 00 02 03 04 05 06 07 08 09` (Assign LEDs 1..8 to groups 2..9; on Katana, 1 report of length `54` with groups `2..50`)
   3. `5A 3A 25 0A 00 03 01 02 <ABGR × 8>` (Write 8 colors; on Katana, 4 `0x0a` chunks of `14 + 14 + 14 + 7` colors)

**Direct HID optimization `[HW-Verified]`:** After initial setup (`0f 05` → `08 05 03` → `04 ...` → `06 01`), streaming hosts only need to send **1 report per frame** (`0a ...`) on Kratos S5, sustaining 60 Hz cleanly at ~2 ms ACK latency (R2). On Katana, one frame is four chunked `0x0a` reports; 60 frames at 30 Hz (240 reports) were all accepted, at ~1.86 ms average ACK latency per report and ~7.43 ms per frame (R6). How Katana's active slot should be prepared before streaming (`0x3A 0x0F` is rejected; the SDK uses top-level `5A 1C` / `5A 1A`) has not been tested on hardware `[Open]`.

---

## 2. `fPersistent` Flag Behavior

- **Kratos S5 `[HW-Verified]`:** USBPcap capture confirmed that `fPersistent = TRUE` and `fPersistent = FALSE` produce **identical** packets (`5A 3A 02 06 00` for master off). No flash-commit packet is sent for Kratos S5.
- **Sound BlasterX Katana `[SDK-RE]` `[SBC-RE]` `[Open]`:** Static analysis of `CTHIDRpA.dll` (`1.7.11.0` and `1.7.45.0`) confirmed that `fPersistent` is **ignored** for both Katana and Kratos S5, and `0x3A 0x11` (`Save LED profile`) is never emitted by either DLL. Thus Katana's observed AC-power-cycle persistence of Sound Blaster Connect 2's "Off" state is not caused by `fPersistent` triggering `0x11` in `CTHIDRpA`; whether Katana firmware automatically persists `0x06`/`0x1A` state or Sound Blaster Connect 2 issues another command remains to be confirmed by live Katana USBPcap capture `[Open]`.

---

## 3. `RestoreDefaultLedSettings` & `RestartLedSettings`

- **Kratos S5 `[HW-Verified]`:** `CTLEDMGRCMD_RestoreDefaultLedSettings` does **not** turn LEDs off; it overwrites slot `5` with a `Wave` preset (2000 ms, direction `1`, 8-color rainbow: red, orange, yellow, green, cyan, blue, indigo `0x4B0082`, white).
- **`CTLEDMgr` preset vs `CTHIDRpA` restart `[SDK-RE]`:** `CTLEDMgr.dll` builds that preset `Wave` payload per PID (7 color layers for Katana / Vanguard K08, 8 for Kratos S5, 5 for Siege M04) and executes `SetLedSettings`. Separately, `CTHIDRpA`'s internal `RestartLedSettings` command emits `5A 3A 01 0C` (`Set Restart`) on Katana and Kratos S5.

---

## 4. Sound Blaster Connect Coexistence Conflict `[SBC-RE]` `[HW-Verified]` `[SDK-RE]`

Capturing Sound Blaster Connect 2 `3.2.22.0` revealed why running SBC alongside another RGB client causes lighting lockups or overrides:
- SBC polls every ~5 seconds (`03 08 03`, `0b 00 08 03`, `16 04`) and periodically re-asserts `0f 04` (activating slot 4), overwriting slot 5 host lighting.
- Both `CTHID.dll 1.7.11.0` and `1.7.45.0` share `Global\MutexForHIDReport_...` (`INFINITE` wait) to serialize individual HID transactions.
- `CTHIDRpA.dll 1.7.45.0` additionally introduces `Global\MutexForHostBasedLightingEffects_...` (see [`01-sdk-architecture.md`](01-sdk-architecture.md)): on PCIe AE-5, Sound Blaster Connect 2 yields to the mutex (`SetLedV2Settings` fails with `E_ACCESSDENIED`), whereas on USB HID devices (Katana, G6, Kratos S5) the mutex does not block `SetLedV2Settings`; instead, while it exists, `SetCreativeLedColour` notifications do not reach `CTHIDRpANotifyProc` and `FactoryReset` (`5A 9B`) is blocked. SDK RC1 (`1.7.11.0`) does not create this mutex.
- **Live Katana + Sound Blaster Connect 2 `3.4.06.03` coexistence `[HW-Verified]`:**
  - Sound Blaster Connect 2 crashed (`Creative.SBConnect.exe`, `AccessViolationException` in `ICTHIDRpA::GetDeviceControlParam` while reading profile names with `GetCreativeLedSlotProfileName` / `0x3A 0x16`) when the host streamed `0x3A 0x0A` without holding `Global\MutexForHIDReport_...` around each transaction, or created that mutex with the default administrator-only DACL that the non-elevated SBC 2 process cannot open (R7). The likely cause is the host's `0x0A` ACKs arriving while SBC 2 waits for its own reply; this was not confirmed by capture.
  - Windows delivers each HID Interrupt IN report on interface `4` to every open handle, so the replies to SBC 2's startup `0x3A 0x10` active-slot queries also reach other HID clients; on Katana they must not be mistaken for hardware button presses (R7).
  - Creating both `Global\MutexForHostBasedLightingEffects_...` and `Global\MutexForHIDReport_...` with an `Authenticated Users` DACL (`D:(A;;GA;;;AU)`), acquiring `MutexForHIDReport` around each transaction, and ignoring replicated `0x3A 0x10` replies allows continuous 49-LED Katana streaming and Sound Blaster Connect 2 `3.4.06.03` (including toggling lighting off from SBC 2) to run concurrently without crashes or lighting interruption (R7).

---

## 5. Mapped vs. Ignored `SetLedSettings` Fields (Katana & Kratos S5)

Static analysis of `CTLEDMgr.dll 0.9.0.0` and `CTHIDRpA.dll 1.7.11.0`/`1.7.45.0` resolved the remaining parameter mappings:
- **Ignored on Katana & Kratos S5 `[SDK-RE]`:** `dwFlagForApplySettings`, `fIgnoreProfileID`, `dwProfileIDMain`, `dwProfileIDSub`, `fPersistent`, and `dwLedIndex` (used only by Vanguard K08 / Siege M04).
- **`fGlobalPatternMode` `[SDK-RE]` `[Open]`:** `CTLEDMgr.dll` forwards caller-supplied `fGlobalPatternMode` (or auto-sets `FALSE` for `Static`/`Pulsate`/`Blink` and `TRUE` for `ColourCycle`/`Wave`/`Aurora` when `fIgnoreGlobalPatternMode = TRUE`), while `CTHIDRpA`'s Katana/Kratos S5 `SetLedSettings` handler does not inspect `fGlobalPatternMode` directly — meaning visible mode switching stems from the `patternLed` (`0x08`) / slot state. The exact packet sequence behind Katana's observed global-mode recovery on exit awaits live Katana USBPcap capture `[Open]`.
- **`0x80004005` & ~60 s `Open()` stalls `[SDK-RE]`:** Consistent with the `CTHID.dll` / `CTHIDRpA.dll` timeout, retry, and mutex behavior (see [`02-transport-and-framing.md`](02-transport-and-framing.md)); the stalls themselves were observed on Katana in R4.
