# Device: Sound BlasterX Katana

> **Status:** Partial hardware observations + `KatanaHacking` cross-reference. Full SDK static analysis and live Windows USBPcap capture pending.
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

## Open Verification Goals `[Open]`

1. Capture live Sound Blaster Connect 2 `v3.4.06.03` + Aurora SDK test sequence via USBPcap.
2. Confirm the OUT transfer method, and how 49 LEDs are chunked across `0x3A 0x04` and `0x3A 0x0a` packets.
3. Document physical LED button & IR remote notifications on Interrupt IN.
4. Confirm power-off persistence commands and check for any `v3.4.x` protocol changes relative to `v0.9.0.0 RC1`.
