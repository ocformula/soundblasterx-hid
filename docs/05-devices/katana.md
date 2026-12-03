# Device: Sound BlasterX Katana

> **Status:** Lighting path statically analyzed in SDK RC1 (`CTHIDRpA.dll 1.7.11.0`) and Sound Blaster Connect 2 (`CTHIDRpA.dll 1.7.45.0`); live Windows USBPcap capture pending.
> *(Note: Referred to informally as "Katana V1" in community tools to distinguish it from later `Sound Blaster Katana V2` / `V2X` / `SE` models, which use a different CDC-ACM protocol.)*

## Identifiers

| Property | Value | Status |
| :--- | :--- | :--- |
| USB VID:PID | `0x041E:0x3247` | `[SDK-RE]` `[External-Ref]` |
| LED Count | `49` (under-bar RGB strip, LED `0` = far left) | `[HW-Verified]` |
| `bcdDevice` | `0x0206` | `[HW-Verified]` |
| Lighting HID Interface | Interface `4`, Usage Page `0xFF00`, Usage `0x01` (interface `3` is HID consumer control, interface `0` audio) | `[HW-Verified]` |
| Official Windows Software | Sound Blaster Connect 2 (`v3.4.06.03` on the test unit's host) | `[HW-Verified]` |
| Known Firmware | `v2.1` (`2.1.210426.140`), `v2.6` (source to be cited) | `[External-Ref]` |
| Test Unit Firmware String | Not recorded yet (records R4, R5 in [`07-test-records.md`](../07-test-records.md)) | `[Open]` |

---

## Known Behavior & Observations

- **Mode Switch on Exit `[HW-Verified]`:** Writing per-LED colors via the SDK switches the bar to local/host pattern mode; if a client closes without switching the device back to global pattern mode, Sound Blaster Connect does not set the mode again, so its profile switching has no visible effect.
- **Power-Loss / Persistence:**
  - Turning lighting off via Sound Blaster Connect survives full AC power cycling of the soundbar `[HW-Verified]`.
  - When the PC was shut down while an SDK client was running and the client's exit cleanup did not run, the last frame stayed frozen, and AC power cycling the soundbar with the PC still off turned lighting back on `[HW-Verified]`. The same test with a forcibly killed client has not been done yet `[Open]`.
  - Whether non-persistent writes alter flash state or Sound Blaster Connect sends a separate persistence command remains unverified `[Open]`.

---

## Static Analysis Findings (`CTHIDRpA.dll` `1.7.11.0` & `1.7.45.0`)

- **Shared `0x3A` handler `[SDK-RE]` `[SBC-RE]`:** Katana (`0x3247`) shares the exact `SetLedSettings` packet builder with Kratos S5 (`0x30CA`), differing only in the default LED count (`49` vs `8`).
- **49-LED per-LED `Static` encoding `[SDK-RE]` `[SBC-RE]`:** Emits one `0x04` grouping report (`length = 54`, group IDs `2..50`) followed by four `0x0a` color reports (`14 + 14 + 14 + 7` entries with `start_group` values `0x02`, `0x10`, `0x1E`, `0x2C`).
- **Scratch-slot initialization `[SDK-RE]` `[SBC-RE]`:** Unlike Kratos S5 (which uses `0x3A 0x1a` + `0x0f`), Katana's `CopyToAudioScratchSlotProfileAndSetItAsActive` issues top-level `0x1C` (`5A 1C 04 03 02 <last> 00`) and `0x1A` (`5A 1A 03 00 02 <last>`) when the active profile slot is `0`.
- **`fPersistent` & `0x11` `[SDK-RE]` `[SBC-RE]`:** `fPersistent` is ignored and `0x3A 0x11` (`Save LED profile`) is never emitted in either `1.7.11.0` or `1.7.45.0`.

---

## Open Verification Goals `[Open]`

1. Capture live Sound Blaster Connect 2 `v3.4.06.03` + Aurora SDK test sequence via USBPcap on Katana and record the unit's firmware string (`5A 07 01 02`).
2. Confirm the OUT transfer method and the 49-LED `0x04` + 4-packet `0x0a` reports on wire.
3. Document physical LED button & IR remote notifications on Interrupt IN.
4. Confirm how power-off persistence works in hardware (whether `0x06`/`0x1A` is persisted by firmware or SBC 2 sends an additional command).
