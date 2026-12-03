# Creative Aurora Reactive SDK Architecture

The official **Creative Aurora Reactive Lighting System SDK** (`v0.9.0.0 RC1`, Windows 7+ x86/x64, C++ COM) splits lighting control across six native DLLs `[SDK-RE]`:

```text
  Application / Game
         │
         ▼  COM (ICTLEDMgr)
  ┌──────────────┐
  │  CTLEDMgr    │  0.9.0.0 — Top-level manager, grouping & pattern helpers
  └──────┬───────┘
         ├───────────────────────────────┐
         ▼ (USB HID devices)             ▼ (PCIe devices, e.g. AE-5)
  ┌──────────────┐                ┌──────────────┐
  │  CTHIDRpA    │  1.7.11.0      │ CTDrvLedMgr  │  1.0.0.31
  └──────┬───────┘                └──────┬───────┘
         │                               ▼
         ▼                        ┌──────────────────┐
  ┌──────────────┐                │ ClplLEDController│  1.0.6.0
  │    CTHID     │  1.7.11.0      └──────────────────┘
  └──────┬───────┘
         ▼
  Win32 HID.DLL / SETUPAPI.DLL
```

`CTIntrfu.dll` (`3.5.0.0`) acts as the shared COM/registry helper and dynamic loader (`CTCreateInstance`) `[SDK-RE]`.

---

## Layer Responsibilities

1. **`CTLEDMgr.dll`** (3.2 MB, statically linked MFC) `[SDK-RE]`:
   - Implements `ICTLEDMgr` (`Initialize`, `EnumSupportedDevices`, `EnumConnectedDevices`, `Open`, `PrepareLedGrouping`, `PrepareLedInfo`, `ExecuteCommand`, `Close`, `Shutdown`).
   - Maintains LED grouping arrays, color layers, and host-side timer/pattern calculators.
2. **`CTHIDRpA.dll`** (1.4 MB, no MFC, `CCTHIDRpA`) `[SDK-RE]`:
   - **Core protocol layer.** Translates LED/device parameters into `0x5A`-framed `CTSPP` packets and processes incoming HID interrupt reports.
   - Contains non-lighting `CTSPP` helpers as well (firmware query, module mode, jack state, Conexant/VT1728 DSP helpers, etc.).
   - Preserves rich UTF-16 debug log strings (`Op: 0x%02x (...)`, `[StartID: 0x5A]`, `CCTHIDRpA::*`), which makes static analysis straightforward.
3. **`CTHID.dll`** (129 KB, `CCTHID`) `[SDK-RE]`:
   - Thin Win32 HID wrapper importing `HID.DLL` and `SETUPAPI.dll` (`HidD_SetOutputReport`, `HidD_GetFeature`, `HidD_SetFeature`, `HidD_GetInputReport`, `HidP_GetCaps`).
   - Runs background worker threads (`WorkerThreadForReceivingHidReportsViaInterruptTransfer` / polling) and synchronous request-response helpers (`SetOutputReportThenGetInterruptTransferInputReport`).

---

## Devices Referenced in SDK Strings

Devices referenced in `CTHIDRpA.dll` / `CTLEDMgr.dll` strings `[SDK-RE]`:

| Device Name | VID | PID | Transport Path |
| :--- | :---: | :---: | :--- |
| Sound BlasterX Katana | `0x041E` | `0x3247` | USB HID (`CTHIDRpA`) |
| Sound BlasterX Kratos S5 | `0x041E` | `0x30CA` | USB HID (`CTHIDRpA`) |
| Sound BlasterX Vanguard K08 (US English) | `0x041E` | `0x3126` | USB HID (`CTHIDRpA`) |
| Sound BlasterX Vanguard K08 (German) | `0x041E` | `0x3128` | USB HID (`CTHIDRpA`) |
| Sound BlasterX Vanguard K08 (Nordic) | `0x041E` | `0x3129` | USB HID (`CTHIDRpA`) |
| Sound BlasterX Siege M04 | `0x041E` | `0x3127` | USB HID (`CTHIDRpA`) |
| Sound BlasterX AE-5 | `0x1102` | `0x0051` | PCIe Driver (`CTDrvLedMgr`) |

---

## Call Graph and Layer Interactions

1. **`CCTLEDMgr` → `CCTHIDRpA` (`ICTLEDMgr::ExecuteCommand`) `[SDK-RE]`:**
   - `CTLEDMGRCMD_SetLedSettings` copies the caller's `CTLEDMGRCMDPARAM_SetLedSettings` fields into an internal `SetLedV2Settings` message, validates the requested pattern against a per-device bitmask (`ColourCycle`, `Static`, `Wave`, `Pulsate`, and `Aurora` for Katana, Kratos S5, and AE-5; `Static`/`Wave`/`Pulsate` only for Vanguard K08 and Siege M04), clamps group counts to the device LED count (`49` on Katana, `8` on Kratos S5), and forwards the request to `CCTHIDRpA::SetGeneralControlParam`.
   - Inside `CCTHIDRpA::SetGeneralControlParam`, Katana (`0x3247`) and Kratos S5 (`0x30CA`) share the **exact same `SetLedSettings` handler**, which decomposes each update into individual `0x3A` `Get`/`Set` transactions (`0x06`, `0x0e`, `0x10`, `0x09`, `0x08`, `0x0a`, `0x04`). The only PID-specific difference in that path is the default LED count (`49` vs `8`) when expanding a single global group.
   - `CCTHIDRpA` also contains three scratch-slot and enable helpers (named explicitly in `1.7.45.0` debug strings `[SBC-RE]`):
     - Katana (`0x3247`): `CopyToAudioScratchSlotProfileAndSetItAsActive` sends top-level `0x1C` and `0x1A` when the active profile slot is `0` `[SDK-RE]` `[SBC-RE]`.
     - Kratos S5 (`0x30CA`): `CopyToLedScratchSlotProfileAndSetItAsActive` queries `0x3A 0x0e`/`0x10` and issues `0x3A 0x1a`/`0x0f` when the active LED slot is not the last slot `[SDK-RE]` `[SBC-RE]`.
     - Both devices: `SetLedStateToOn` queries `0x3A 0x07` and writes `0x3A 0x06 0x01` if lighting is currently off `[SDK-RE]` `[SBC-RE]`.
2. **`CCTHID` (`CTHID.dll`) synchronization & retries `[SDK-RE]`:**
   - Acquires a cross-process named Windows mutex `Global\MutexForHIDReport_VID0x%04X_PID0x%04X_SRN%s` (falling back to `..._PID0x%04X` if reading the USB serial number fails) with an infinite wait (`INFINITE`), holding it across the entire send-wait-retry cycle (see [`02-transport-and-framing.md`](02-transport-and-framing.md) for timeout and retry constants).

---

## SDK RC1 (`1.7.11.0`) vs. Sound Blaster Connect 2 (`1.7.45.0`) Differences

- **Identical `0x3A` packet encoding `[SDK-RE]` `[SBC-RE]`:** `CTHIDRpA.dll 1.7.45.0` (shipped with Sound Blaster Connect 2 `v3.4.06.03`) constructs identical `0x3A` lighting frames to SDK RC1 `1.7.11.0`, including the `0x0a` Direction `len = 0x05` quirk and the fact that `0x3A 0x11` (`Save LED profile`) is never emitted.
- **Additional device and host-based lighting coexistence in `1.7.45.0` `[SBC-RE]`:**
  - Adds Sound BlasterX G6 (`0x3256`) and `ClplLEDController.dll` integration.
  - Introduces an unowned named Windows mutex as an existence flag for host-driven lighting (`CTLEDMgr::Open()` → `CCTHIDRpA::OptimiseForClientDrivenLightingEffects(TRUE)` creates it via `CreateMutexW(NULL, FALSE, name)` and broadcasts `RegisterWindowMessageW`/`PostMessageW(HWND_BROADCAST, msg, 1, 0)`; `Close()` closes the handle; other processes probe with `OpenMutexW` + immediate `CloseHandle`):
    - **USB HID devices (with serial):** `Global\MutexForHostBasedLightingEffects_VID0x%04X_PID0x%04X_SRN%s` (using the same raw USB serial descriptor string as `Global\MutexForHIDReport_...`)
    - **USB HID devices (without serial):** `Global\MutexForHostBasedLightingEffects_VID0x%04X_PID0x%04X`
    - **PCIe Sound BlasterX AE-5 (`0x1102:0x0051`):** `Global\MutexForHostBasedLightingEffects_VID0x%04X_PID0x%04X_LED0x%04X`
  - **Per-device enforcement scope `[SBC-RE]`:**
    - On **PCIe AE-5**, Sound Blaster Connect 2 blocks `SetLedV2Settings` (`E_ACCESSDENIED`, except Master LED Off) and `ResetLedV2Settings`, and its window procedure sets Master LED Off upon receiving the broadcast message.
    - On **USB HID devices (Katana `0x3247`, G6 `0x3256`, Kratos S5 `0x30CA`)**, `SetLedV2Settings` and `ResetLedV2Settings` do **not** check the mutex. Instead, while the mutex exists, `CTHIDRpA` does not call `CTHIDRpANotifyProc` for incoming `SetCreativeLedColour` HID notifications, and blocks `SETDEVICECONTROL_Msg_FactoryReset` (`5A 9B`) with `E_ACCESSDENIED`.
  - SDK RC1 (`1.7.11.0`) neither creates nor checks this mutex.
- **Unchanged HID wrapper `[SDK-RE]` `[SBC-RE]`:** `CTHID.dll 1.7.45.0` has no functional transport changes relative to `1.7.11.0`.

---

## Sharing the Named Mutexes Across Processes `[HW-Verified]`

When an elevated host process creates `Global\MutexForHIDReport_...` or `Global\MutexForHostBasedLightingEffects_...` with Windows' default administrator-only DACL, a standard-user Sound Blaster Connect 2 process fails with `ERROR_ACCESS_DENIED` and cannot share either mutex. Granting `MUTEX_ALL_ACCESS` to `Authenticated Users` (e.g., SDDL `D:(A;;GA;;;AU)`) allows elevated and standard-user clients to share both mutexes cleanly (R7).
