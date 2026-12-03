# Device: Sound BlasterX Katana

> **Status:** Lighting path statically analyzed in SDK RC1 (`CTHIDRpA.dll 1.7.11.0`) and Sound Blaster Connect 2 (`CTHIDRpA.dll 1.7.45.0`); direct-HID queries and 49-LED streaming tested on hardware (R6); live Windows USBPcap capture of Sound Blaster Connect 2 pending.
> *(Note: Referred to informally as "Katana V1" in community tools to distinguish it from later `Sound Blaster Katana V2` / `V2X` / `SE` models, which use a different CDC-ACM protocol.)*

## Identifiers

| Property | Value | Status |
| :--- | :--- | :--- |
| USB VID:PID | `0x041E:0x3247` | `[SDK-RE]` `[External-Ref]` |
| LED Count | `49` (under-bar RGB strip, LED `0` = far left; `3A 00` returns `0xB1 & 0x7F = 49`) | `[HW-Verified]` |
| `bcdDevice` | `0x0206` | `[HW-Verified]` |
| Lighting HID Interface | Interface `4`, Usage Page `0xFF00`, Usage `0x01` (interface `3` is HID consumer control, interface `0` audio) | `[HW-Verified]` |
| Official Windows Software | Sound Blaster Connect 2 (`v3.4.06.03` on the test unit's host) | `[HW-Verified]` |
| Known Firmware | `v2.1` (`2.1.210426.140`), `v2.6` (source to be cited) | `[External-Ref]` |
| Test Unit Firmware String | `2.6.220401.080` (`5A 07 01 02`, R6) | `[HW-Verified]` |

---

## Direct HID Probe Results (R6) `[HW-Verified]`

- **Capability & info queries:** `5A 07 01 02` returns firmware `2.6.220401.080`; `0x3A 0x00` returns `49` LEDs (`0xB1 & 0x7F`); `0x3A 0x0e 0x01` returns `6` profile slots (`0..5`); `0x3A 0x14` returns max profile name length `32`.
- **`0x3A 0x0F` rejected:** Sending `5A 3A 02 0F 05` is rejected by Katana with ACK `status = 0x81`, consistent with the `[SDK-RE]` / `[SBC-RE]` finding that the SDK uses top-level `5A 1C` / `5A 1A` on Katana instead of `0x3A 0x0F`.
- **49-LED `Static` chunking live check:** One `0x04` grouping report (`len = 54`, groups `2..50`) followed by four `0x0a` color reports (`14 + 14 + 14 + 7` ABGR entries with `start_group` `0x02`, `0x10`, `0x1E`, `0x2C`) all ACKed `0x00`. Streaming 60 frames (240 chunks) at 30 Hz produced 0 timeouts and 0 rejects, with ~1.86 ms average ACK latency per chunk (max 2.42 ms) and ~7.43 ms per 4-chunk frame (max 8.41 ms).

---

## Known Behavior & Observations

- **Mode Switch on Exit `[HW-Verified]`:** Writing per-LED colors via the SDK switches the bar to local/host pattern mode; if a client closes without switching the device back to global pattern mode, Sound Blaster Connect does not set the mode again, so its profile switching has no visible effect.
- **Coexistence with Sound Blaster Connect 2 (`v3.4.06.03`) `[HW-Verified]`:** A direct-HID streaming client and non-elevated Sound Blaster Connect 2 operate concurrently without crashes or lighting interruption (including toggling lighting off in SBC 2) when the host creates both `Global\MutexForHostBasedLightingEffects_...` and `Global\MutexForHIDReport_...` with an `Authenticated Users` DACL (`D:(A;;GA;;;AU)`), serializes each HID transaction under `MutexForHIDReport`, and ignores replicated `0x3A 0x10` startup query replies from SBC 2 (R7).
- **Power-Loss / Persistence:**
  - Turning lighting off via Sound Blaster Connect survives full AC power cycling of the soundbar `[HW-Verified]`.
  - When the PC was shut down while an SDK client was running and the client's exit cleanup did not run, the last frame stayed frozen, and AC power cycling the soundbar with the PC still off turned lighting back on `[HW-Verified]`. The same test with a forcibly killed client has not been done yet `[Open]`.
  - Whether non-persistent writes alter flash state or Sound Blaster Connect sends a separate persistence command remains unverified `[Open]`.

---

## Static Analysis Findings (`CTHIDRpA.dll` `1.7.11.0` & `1.7.45.0`)

- **Shared `0x3A` handler `[SDK-RE]` `[SBC-RE]`:** Katana (`0x3247`) shares the exact `SetLedSettings` packet builder with Kratos S5 (`0x30CA`), differing only in the default LED count (`49` vs `8`).
- **49-LED per-LED `Static` encoding `[SDK-RE]` `[SBC-RE]` `[HW-Verified]`:** Emits one `0x04` grouping report (`length = 54`, group IDs `2..50`) followed by four `0x0a` color reports (`14 + 14 + 14 + 7` entries with `start_group` values `0x02`, `0x10`, `0x1E`, `0x2C`).
- **Scratch-slot initialization `[SDK-RE]` `[SBC-RE]`:** Unlike Kratos S5 (which uses `0x3A 0x1a` + `0x0f`), Katana's `CopyToAudioScratchSlotProfileAndSetItAsActive` issues top-level `0x1C` (`5A 1C 04 03 02 <last> 00`) and `0x1A` (`5A 1A 03 00 02 <last>`) when the active profile slot is `0`.
- **`fPersistent` & `0x11` `[SDK-RE]` `[SBC-RE]`:** `fPersistent` is ignored and `0x3A 0x11` (`Save LED profile`) is never emitted in either `1.7.11.0` or `1.7.45.0`.

---

## Open Verification Goals `[Open]`

1. Capture live Sound Blaster Connect 2 `v3.4.06.03` + Aurora SDK sequence via USBPcap on Katana (especially profile switching via `5A 1A` / `5A 1C` and OUT transfer method).
2. Test active-slot preparation through `5A 1C` / `5A 1A` before streaming, and which slot then shows host colors.
3. Document physical LED button & IR remote notifications on Interrupt IN.
4. Confirm how power-off persistence works in hardware (whether `0x06`/`0x1A` is persisted by firmware or SBC 2 sends an additional command).
