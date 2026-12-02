# Lighting Protocol (`0x3A`)

Command `0x3A` handles device capability queries and all Aurora Reactive lighting controls. Byte `3` (first payload byte) is the **subcommand**.

---

## 1. Subcommand Table

| Subcmd | Direction | Request Payload (after `0x3A`) | Meaning & Status |
| :---: | :---: | :--- | :--- |
| `0x00` | R | `[0x00, ...]` | Capability query (`[SDK-RE]`, exact fields `[Open]`) |
| `0x03` | R | `[0x03, <pattern>, 0x03]` | Query periodic time bounds (`max_ms LE16`, `min_ms LE16`; e.g., 6000 ms / 250 ms) `[HW-Verified]` |
| `0x04` | W | `[0x04, 0x00, <pattern>, <group_count LE16>, <led_to_group...>]` | Assign each LED to a group index (`Set LED Grouping`) `[HW-Verified]` |
| `0x05` | R / N | `[0x05, 0x00, <pattern>]` (or `0x05, 0x01, <slot>`) | Read LED → group mapping `[HW-Verified]` `[External-Ref]` |
| `0x06` | W | `[0x06, <0x00|0x01>]` | Master LED Off (`0x00`) / On (`0x01`) (`Set Enabled State`) `[HW-Verified]` `[SDK-RE]` |
| `0x07` | R / N | `[0x07]` | Query or notify current master LED state (`0x00`/`0x01`) `[HW-Verified]` |
| `0x08` | W | `[0x08, <slot>, <pattern>]` | Set pattern mode for profile slot (`Set Mode`) `[HW-Verified]` `[SDK-RE]` |
| `0x09` | R / N | `[0x09, <slot>]` | Read or notify slot pattern (`<slot> <pattern>`) `[HW-Verified]` |
| `0x0a` | W | `[0x0a, <target_type>, <target_val>, <custom_type>, <data...>]` | Set Mode Customization (color, periodic time, direction) `[SDK-RE]` `[HW-Verified]` |
| `0x0b` | R / N | `[0x0b, <target_type>, <target_val>, <custom_type>, ...]` | Read Mode Customization (or button notification on slots `2` and `5`) `[HW-Verified]` |
| `0x0e` | R | `[0x0e, 0x01]` | Init query observed in captures `[HW-Verified]`; exact capability/LED-count payload semantics `[Open]` |
| `0x0f` | W | `[0x0f, <slot>]` | Activate LED profile slot `0..=5` (`Set Active LED Slot`) `[HW-Verified]` `[SDK-RE]` |
| `0x10` | R / N | `[0x10]` | Query or notify active LED profile slot `[HW-Verified]` |
| `0x14` | R | `[0x14, ...]` | Init query observed in captures `[HW-Verified]`; payload semantics `[Open]` |
| `0x15` | W | `[0x15, <slot>, <char_len>, 0x00, <utf16le...>]` | Set LED profile name (`Set LED Profile Name`) `[HW-Verified]` `[SDK-RE]` |
| `0x16` | R | `[0x16, <slot>]` | Get LED profile name (UTF-16LE) `[HW-Verified]` |
| `0x1a` | R | `[0x1a, 0x05]` | Init query observed in captures `[HW-Verified]`; payload semantics `[Open]` |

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

- `target_type = 0x00`, `target_val = <pattern>` (targets a pattern in the active/host context).
- `custom_type`:
  - **`0x01` — Group Colors:** `[0x01, <arg>, <ABGR × group_count>]`
    - Observed `<arg>` equals the starting group ID (`0x01` or `0x02`) in Kratos S5 frames `[HW-Verified]`; whether this byte always denotes starting group index or a layer/offset field remains to be confirmed by disassembly `[Open]`.
    - Color byte order is **A, B, G, R** (e.g., RGB `0x112233` with full brightness `0xFF` → `FF 33 22 11`) `[HW-Verified]`.
    - Alpha byte `A` acts as per-color brightness scaling (`0xFF` = 100%, `0x80` ≈ 50%, `0x00` = off) `[HW-Verified]`.
  - **`0x02` — Second Color Layer:** Rejected with `0x81` on Kratos S5 `[HW-Verified]`.
  - **`0x03` — Periodic Time:** `[0x03, <period_ms u16 LE>]` (e.g., `2500 ms` → `C4 09`) `[HW-Verified]`.
  - **`0x04` — Direction / Flag:** `[0x04, <dir>, (<flag>)]` (`0x01` = Left-to-Right, `0x02` = Right-to-Left on Kratos S5) `[HW-Verified]`. Direction values follow the SDK `CTLED_PatternDirection` enumeration and the optional flag follows `CTLED_PatternDirectionFlag` (`0x00` Looping, `0x01` Bouncing) `[SDK-RE]`; the SDK was captured sending the flag (`0a 01 05 04 01 01`) and the device accepted it `[HW-Verified]`.

---

## 4. Profile Slots & State Machine

Observed on Kratos S5 `[HW-Verified]` (Sound BlasterX Katana slot layout `[Open]`). The device maintains slots `0..=5`:
- **Slot `0`**: Neutral / off-equivalent baseline (`"Neutral"`).
- **Slots `1..=4`**: Built-in preset slots (on Kratos S5: `1` Wave Ice Blue, `2` Wave Rainbow, `3` Solo Orange, `4` Aurora).
- **Slot `5`**: Host / Personal slot used by the SDK and Sound Blaster Connect.

Colors sent via `0x0a` are only visibly displayed if the active slot (`0x0f`) and that slot's pattern (`0x08`) match the target pattern (e.g., slot `5` + pattern `Static (0x03)`) `[HW-Verified]`.

---

## 5. Open Questions

1. **Multi-packet color transfer for Sound BlasterX Katana (49 LEDs):** A single 64-byte report can carry at most `(64 - 8) / 4 = 14` ABGR entries. How `CTHIDRpA.dll` chunks 49 LEDs across multiple `0x0a` packets (using the byte after `0x01` or `0x04` grouping limits).
2. **Group index numbering (`2..9` vs `1..8`):** Why the SDK assigns groups `2..9` in per-LED `Static` mode but `1..8` in `Wave` mode (both work on Kratos S5).
3. **Exact payload semantics** of capability queries `0x00`, `0x0e`, `0x14`, `0x1a` and `target_type = 0x01` / `0xff`.
