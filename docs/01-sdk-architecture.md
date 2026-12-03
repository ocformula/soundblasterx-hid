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

## Open Static Analysis Questions

- Exact call graph from `CCTLEDMgr` methods to `CCTHIDRpA` methods.
- `CCTHID::Open` / `SetOutputReportThenGetInterruptTransferInputReport` timeout and retry behavior (explaining observed 60 s hangs and `0x80004005` / `E_FAIL`).
- Differences between SDK `v0.9.0.0 RC1` (`CTHIDRpA.dll 1.7.11.0`) and the newer x86 builds shipped with Sound Blaster Connect 2 `v3.4.06.03` (`CTHIDRpA.dll 1.7.45.0`, `CTLEDMgr.dll 0.9.8.12`).
