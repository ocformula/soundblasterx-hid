# Methodology, Repository Content Rules, and Evidence Tags

## 1. Repository Content Rules

To keep this repository free of proprietary material and safe for downstream integration:

1. **No proprietary binaries or headers:** Never commit Creative DLLs, installers, `.i64`/`.pdb` files, or SDK C/C++ headers.
2. **No raw decompilation output:** Reverse-engineering findings must be expressed as original protocol descriptions, tables, state machines, and test vectors.
3. **No raw captures or personal identifiers:** Never commit `.pcap`/`.pcapng` dumps or real device serial numbers (replace with `<serial>`).

---

## 2. Evidence Tagging Convention

Every protocol claim in `docs/` is tagged by verification status:

| Tag | Meaning |
| :--- | :--- |
| `[SDK-RE]` | Observed in the official Creative Aurora Reactive SDK: its public headers and documentation, or static inspection of its binaries (exports, RTTI, debug strings, disassembly). |
| `[SBC-RE]` | Observed via static inspection or capture of Sound Blaster Connect / Connect 2 binaries. |
| `[HW-Verified]` | Directly confirmed via live USBPcap capture and/or independent HID hardware testing on real devices. The device, firmware, host, and software versions of each test are listed in [`07-test-records.md`](07-test-records.md). |
| `[External-Ref]` | Cross-referenced from cited third-party open-source documentation (e.g., `KatanaHacking`, `linuxblaster_control`). |
| `[Open]` | Known unknown requiring further static analysis or live hardware capture. |

---

## 3. Analysis Baselines

| Component | Version / Timestamp | Role in Research |
| :--- | :--- | :--- |
| **Aurora Reactive SDK** | `v0.9.0.0 RC1` (`2017-09-29`, Windows x86/x64) | Official developer SDK (`CTLEDMgr.dll` `0.9.0.0`, `CTHIDRpA.dll` `1.7.11.0`, `CTHID.dll` `1.7.11.0`). Primary baseline for `ICTLEDMgr` API → packet mapping. |
| **Sound Blaster Connect 2 (Kratos S5)** | `v3.2.22.0` (Windows) | Captured alongside SDK tests on Kratos S5 (`bcdDevice 0x1010`, FW `1.1.170323.1430`). |
| **Sound Blaster Connect 2 (Katana)** | `v3.4.06.03` (Windows) | Official Sound BlasterX Katana software. Ships 32-bit (x86) LED stack DLLs newer than the SDK: `CTLEDMgr.dll` `0.9.8.12`, `CTHIDRpA.dll` `1.7.45.0`, `CTHID.dll` `1.7.45.0`, `CTIntrfu.dll` `3.5.0.0`, `CTDrvLedMgr.dll` `1.0.0.34`, `ClplLEDController.dll` `1.1.2.0` (pending DLL diff and live capture). |
| **Sound BlasterX Katana Firmware** | `v2.1` / `v2.6` | Target firmware revisions for Sound BlasterX Katana verification (pending hardware capture). |
