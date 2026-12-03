# Lighting Protocol (`0x3A`)

Command `0x3A` handles device capability queries and all Aurora Reactive lighting controls. Byte `3` (first payload byte) is the **subcommand**.

---

## 1. Subcommand Table

| Subcmd | Direction | Request Payload (after `0x3A`) | Meaning & Status |
| :---: | :---: | :--- | :--- |
| `0x00` | R | `[0x00]` | `Get LED Info`: response byte `4` masked with `0x7F` gives total LED count (`dwTotalNumLeds`) `[SDK-RE]` `[HW-Verified]` |
| `0x01` | R | — | `Get Supported Modes`: named in logger; not emitted by `CTHIDRpA.dll` `1.7.11.0`/`1.7.45.0` `[SDK-RE]` |
| `0x02` | R | — | `Get Supported Mode Customization`: named in logger; not emitted by `CTHIDRpA.dll` `1.7.11.0`/`1.7.45.0` `[SDK-RE]` |
| `0x03` | R | `[0x03, <pattern>, 0x03]` | `Get Supported Mode Customization Parameter Support`: periodic time bounds (`max_ms LE16`, `min_ms LE16`; e.g., 6000 ms / 250 ms) `[SDK-RE]` `[HW-Verified]` |
| `0x04` | W | `[0x04, <target_type>, <target_val>, <group_count>, 0x00, <led_to_group...>]` | `Set LED Grouping`: assign each LED to a 1-based group index (`total_leds + 5 <= 61`, fitting up to 56 LEDs including Katana's 49 in one report; because the count never exceeds 56, `<group_count>, 0x00` is the same as a little-endian 16-bit count) `[SDK-RE]` `[HW-Verified]` |
| `0x05` | R / N | `[0x05, <target_type>, <target_val>]` | `Get LED Grouping`: read LED → group mapping `[SDK-RE]` `[HW-Verified]` `[External-Ref]` |
| `0x06` | W | `[0x06, <0x00|0x01>]` | `Set Enabled State`: Master LED Off (`0x00`) / On (`0x01`) `[HW-Verified]` `[SDK-RE]` |
| `0x07` | R / N | `[0x07]` | `Get Enabled State`: query or notify current master LED state (`0x00`/`0x01`) `[SDK-RE]` `[HW-Verified]` |
| `0x08` | W | `[0x08, <slot>, <pattern>]` | `Set Mode`: set pattern mode for profile slot `[HW-Verified]` `[SDK-RE]` |
| `0x09` | R / N | `[0x09, <slot>]` | `Get Mode`: read or notify slot pattern (`<slot> <pattern>`) `[SDK-RE]` `[HW-Verified]` |
| `0x0a` | W | `[0x0a, <target_type>, <target_val>, <custom_type>, <data...>]` | `Set Mode Customization` (color, periodic time, direction) `[SDK-RE]` `[HW-Verified]` |
| `0x0b` | R / N | `[0x0b, <target_type>, <target_val>, <custom_type>, ...]` | `Get Mode Customization` (`len = 3` generic/direction, `len = 4` `[..., 0x03]` speed, `len = 6` `[..., 0x01\|0x02, <start_group>, <count>]` colors; or button notification on slots `2` and `5`) `[SDK-RE]` `[HW-Verified]` |
| `0x0c` | W | `[0x0c]` | `Set Restart`: sent by `RestartLedSettings` on Katana and Kratos S5 `[SDK-RE]` |
| `0x0d` | R | — | `Get LED Transition Counter`: named in logger; not emitted by `CTHIDRpA.dll` `1.7.11.0`/`1.7.45.0` `[SDK-RE]` |
| `0x0e` | R | `[0x0e, 0x01]` | `Get LED Slot Support`: response byte `5` (`[0x0e, 0x01, <count>]`) gives supported slot count (`dwNum`) `[SDK-RE]` `[HW-Verified]` |
| `0x0f` | W | `[0x0f, <slot>]` | `Set Active LED Slot`: activate LED profile slot (0-based); rejected with `status 0x81` on Katana in R6, where the SDK uses top-level `0x1A` instead `[HW-Verified]` `[SDK-RE]` |
| `0x10` | R / N | `[0x10]` | `Get Active LED Slot`: query or notify active LED profile slot `[SDK-RE]` `[HW-Verified]` |
| `0x11` | W | — | `Save LED profile`: named in logger; **never emitted** by `CTHIDRpA.dll` `1.7.11.0` or `1.7.45.0` `[SDK-RE]` `[SBC-RE]` |
| `0x12`..`0x13` | — | — | Unused (`ERROR: UNUSED OPERATION` in logger) `[SDK-RE]` |
| `0x14` | R | `[0x14]` | `Get LED Profile Name Support`: response byte `4` gives maximum profile name character length (`dwMaxLen`) `[SDK-RE]` `[HW-Verified]` |
| `0x15` | W | `[0x15, <slot>, <char_len>, 0x00, <utf16le...>]` | `Set LED Profile Name` `[HW-Verified]` `[SDK-RE]` |
| `0x16` | R | `[0x16, <slot>]` | `Get LED Profile Name` (UTF-16LE) `[SDK-RE]` `[HW-Verified]` |
| `0x17` | W | — | `Set LED Profile State`: named in logger; not emitted `[SDK-RE]` |
| `0x18` | R | — | `Get LED Profile State`: named in logger; not emitted `[SDK-RE]` |
| `0x19` | W | `[0x19, <arg0>, <arg1>]` | `Restore LED Profile` (`len = 3`) `[SDK-RE]` |
| `0x1a` | W | `[0x1a, <dst_slot>, <src_slot>]` | `Copy LED Profile` (`len = 3`; e.g., `5A 3A 03 1A 05 00` copies slot `0` into slot `5` on Kratos S5 init) `[SDK-RE]` `[HW-Verified]` |
| `0x1b` | W | `[0x1b, <slot_a>, <slot_b>]` | `Swap LED Profile` (`len = 3`) `[SDK-RE]` |

---

## 2. Pattern IDs (`LedPattern`)

Pattern identifiers match the SDK `CTLED_Pattern` enumeration `[SDK-RE]` (the SDK also reserves `0x02` SpectrumAnalyzer, `0x06` Blink, and `0x07` Morph for future use; not observed on devices):

| ID | Name | Notes |
| :---: | :--- | :--- |
| `0x00` | `None` | `[SDK-RE]` |
| `0x01` | `ColourCycle` | Observed in SDK test captures `[HW-Verified]` |
| `0x03` | `Static` | Used for host per-LED RGB streaming (`fGlobalPatternMode = FALSE`) `[HW-Verified]` |
| `0x04` | `Wave` | Supports LED colors + periodic time + direction `[HW-Verified]` |
| `0x05` | `Pulsate` | Supports LED color(s) + periodic time `[HW-Verified]` |
| `0x08` | `Aurora` | Built-in Aurora effect `[HW-Verified]` |

---

## 3. `0x0a` / `0x0b` Mode Customization Structure

Debug strings in `CTHIDRpA.dll` identify the three header fields after `0x0a`:
`Target Type`, `Target Value`, and `Customisation Type` `[SDK-RE]`:

- `target_type`: `0x00` = `DEFINITION_CreativeLEDTarget_LedPattern` (`target_val` = pattern ID), `0x01` = `DEFINITION_CreativeLEDTarget_LedSlotProfile` (`target_val` = 0-based slot index) `[SDK-RE]`.
- `custom_type` (all 6 types recognized in `CTHIDRpA.dll`'s `0x3A` logger `[SDK-RE]`):
  - **`0x01` — Colour (`Customisation Type Colour`):** `[0x01, <start_group>, <ABGR × count>]`
    - `<start_group>` is confirmed to be the **1-based starting group index** of the first color entry in this packet `[SDK-RE]`.
    - **Grouping (`0x04`) and chunking (`0x0a`) rules `[SDK-RE]` `[HW-Verified]`:**
      - Default group indices are `1..N`. **For `Static (0x03)` with `group_count > 1`**, `CTHIDRpA` shifts group indices to **`2..N+1`**, reserving group `1` for single-group global `Static`.
      - `0x0a` splits group colors across packets of **at most 14 (`0x0E`) ABGR entries** per report (`payload_len = 5 + 4 * count`, max `61`). For Katana's 49 per-LED `Static` groups (`2..50`), this yields 4 reports with `start_group` values `0x02` (14 colors), `0x10` (14), `0x1E` (14), and `0x2C` (7), verified live in R6 `[HW-Verified]`.
      - *SDK quirk:* for non-`Static` patterns with more than 14 groups, both `CTHIDRpA.dll` `1.7.11.0` and `1.7.45.0` omit advancing `start_group` inside the chunk loop (leaving it `0x01`) `[SDK-RE]` `[SBC-RE]`.
    - Color byte order is **A, B, G, R** (e.g., RGB `0x112233` with full brightness `0xFF` → `FF 33 22 11`) `[HW-Verified]`.
    - Alpha byte `A` acts as per-color brightness scaling (`0xFF` = 100%, `0x80` ≈ 50%, `0x00` = off) `[HW-Verified]`.
  - **`0x02` — Colour2 (`Customisation Type Colour2`):** Second color layer; rejected with `0x81` on Kratos S5 `[HW-Verified]`.
  - **`0x03` — Speed (`Customisation Type Speed`):** `[0x03, <period_ms u16 LE>]` (e.g., `2500 ms` → `C4 09`) `[HW-Verified]`.
  - **`0x04` — Direction (`Customisation Type Direction`):** `[0x04, <dir>, (<flag>)]` (`0x01` = Left-to-Right, `0x02` = Right-to-Left on Kratos S5) `[HW-Verified]`. Direction values follow `CTLED_PatternDirection` and the flag follows `CTLED_PatternDirectionFlag` (`0x00` Looping, `0x01` Bouncing) `[SDK-RE]`. Note a `CTHIDRpA.dll` quirk (`1.7.11.0` and `1.7.45.0`): both hardcode frame `length = 0x05` even while writing the 6th payload byte `<flag>` at frame offset `8` (e.g., `5a 3a 05 0a 01 05 04 01 01` in Kratos S5 captures, accepted by hardware) `[SDK-RE]` `[SBC-RE]` `[HW-Verified]`.
  - **`0x05` — Gradient (`Customisation Type Gradient`):** Named in `CTHIDRpA.dll` logger; not emitted by `1.7.11.0`/`1.7.45.0` `[SDK-RE]`.
  - **`0x06` — Left-Right (`Customisation Type Left-Right`):** Named in `CTHIDRpA.dll` logger; not emitted by `1.7.11.0`/`1.7.45.0` `[SDK-RE]`.

---

## 4. Profile Slots & State Machine

Observed on Kratos S5 `[HW-Verified]`. The device maintains slots `0..=5`:
- **Slot `0`**: Neutral / off-equivalent baseline (`"Neutral"`).
- **Slots `1..=4`**: Built-in preset slots (on Kratos S5: `1` Wave Ice Blue, `2` Wave Rainbow, `3` Solo Orange, `4` Aurora).
- **Slot `5`**: Host / Personal slot used by the SDK and Sound Blaster Connect.

Colors sent via `0x0a` are only visibly displayed if the active slot (`0x0f`) and that slot's pattern (`0x08`) match the target pattern (e.g., slot `5` + pattern `Static (0x03)`) `[HW-Verified]`.

On Sound BlasterX Katana, `0x0e 0x01` also reports `6` slots, but `0x3A 0x0F` is rejected with `status 0x81` (R6) `[HW-Verified]`; the SDK selects Katana slots with top-level `0x1A` (`5A 1A 03 00 02 <slot>`) instead `[SDK-RE]`. On the R6 unit, `0x16` returned the slot names `0`/`1` "Lights Off", `2` "Wave Rainbow", `3` "Solo Orange", `4` "Aurora", and `5` "Lights Off" (names stored on that device) `[HW-Verified]`; the roles of Katana's slots are not documented yet `[Open]`.

---

## 5. Open Questions `[Open]`

1. **Multi-packet non-`Static` patterns on Katana firmware:** Test whether advancing `start_group` works for non-`Static` multi-packet patterns on Katana firmware (bypassing `CTHIDRpA`'s un-advanced `start_group` quirk).
2. **Un-emitted subcommands & customization types:** Wire formats for `0x01`, `0x02`, `0x0d`, `0x11`, `0x17`, `0x18`, and `custom_type` `0x05`/`0x06`, which appear only in `CTHIDRpA.dll`'s logger.
3. **Unsolicited `target_type = 0xFF`:** Exact semantics of `target_type = 0xFF` observed in Kratos S5 hardware button notifications (`0b ff ...`).
