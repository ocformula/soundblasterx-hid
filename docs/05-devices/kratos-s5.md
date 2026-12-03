# Device: Sound BlasterX Kratos S5

> **Status:** USBPcap captured and verified via a standalone HID test on Windows; Linux operation confirmed through a separate HID host program (`[HW-Verified]`, records R1–R3 in [`07-test-records.md`](../07-test-records.md)).

## Identifiers

| Property | Value | Status |
| :--- | :--- | :--- |
| USB VID:PID | `0x041E:0x30CA` | `[HW-Verified]` |
| `bcdDevice` | `0x1010` | `[HW-Verified]` |
| Firmware (`5A 07 01 02`) | `"1.1.170323.1430"` | `[HW-Verified]` |
| Lighting HID Interface | Interface `4`, Usage Page `0xFF00`, Usage `0x01`, 64-byte reports | `[HW-Verified]` |
| Official Windows Software | Sound Blaster Connect 2 (`v3.2.22.0`) | `[SBC-RE]` `[HW-Verified]` |

---

## Physical LED Layout `[HW-Verified]`

Total **8 RGB LEDs** (located inside the left and right satellite speakers, **not** the subwoofer):
- **Indices `0..=3`**: Left satellite speaker, left-to-right.
- **Indices `4..=7`**: Right satellite speaker, left-to-right.

---

## Physical LED Button Behavior `[HW-Verified]`

Pressing the hardware **LED** button cycles the device autonomously and sends unsolicited `0x3A` notifications (`07`, `09`, `10`, plus `05`/`0b` when entering slot `2` or slot `5`) over Interrupt IN:

```text
Off (slot 0) ──▶ Slot 1 (Wave Ice Blue) ──▶ Slot 2 (Wave Rainbow) ──▶ Slot 3 (Solo Orange) ──▶ Slot 4 (Aurora) ──▶ Off
```

- When lighting was off and host slot `5` holds prior host data, the first press jumps to slot `5`.
- Because `0x3A 0x10` arrives at the end of every button press sequence, a host driver can treat the physical button as a clean on/off toggle while actively streaming.

---

## Slot 5 Backup & Restore `[HW-Verified]`

Because host streaming overwrites slot `5` (`0f 05`, `08 05 03`, `04 ...`, `0a ...`), cleanly restoring the pre-existing state on exit requires reading slot `5` metadata before taking over:
1. Read current master state (`07`), active slot (`10`), and slot `5` pattern (`09 05`), name (`16 05`), LED grouping (`05 00 <pat>`), colors (`0b 00 <pat> 01 01 08`), periodic time (`0b 00 <pat> 03`), and direction (`0b 00 <pat> 04`).
2. On exit, restore slot `5` parameters, then reactivate the original slot (`0f <slot>`) and master state (`06 <on>`).

---

## Measured Performance `[HW-Verified]`

Tested at **30 Hz** and **60 Hz** via HidSharp (`Control SET_REPORT` + Interrupt IN ACK):
- Mean ACK latency: **2.04 ms**
- Max ACK latency: **4.5 ms**
- Failed frames: **0**
