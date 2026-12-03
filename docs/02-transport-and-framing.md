# Transport Layer and `0x5A` Framing (`CTSPP`)

## 1. USB HID Transport

On **Kratos S5** (`041E:30CA`) `[HW-Verified]`:

- **USB Interfaces:**
  - Interfaces `0..2`: USB Audio
  - Interface `3`: HID Consumer Controls
  - Interface **`4`**: Vendor HID lighting/control interface
    - Usage Page: `0xFF00`, Usage: `0x0001`
    - Report ID: None (OS HID APIs such as HidSharp/hidapi prepend a `0x00` report ID byte for 65-byte buffers; wire payload is 64 bytes)
    - Input: 64 bytes via Interrupt IN endpoint (`0x84`, 2 ms interval)
    - Output: 64 bytes via Control `SET_REPORT` (`bmRequestType = 0x21`, `bRequest = 0x09`, `wValue = 0x0200`, `wIndex = 0x0004`, `wLength = 0x0040`) because there is no Interrupt OUT endpoint

On **Sound BlasterX Katana** (`041E:3247`):
- The vendor HID interface is also Interface **`4`** (Usage Page `0xFF00`, Usage `0x0001`); Interface `3` is HID Consumer Controls `[HW-Verified]`.
- Uses 64-byte zero-padded HID reports with identical `0x5A` framing (`KatanaHacking` `USB.md`) `[External-Ref]`. Endpoints and OUT transfer type (Control `SET_REPORT` vs Interrupt OUT) remain unverified by live capture `[Open]`.

---

## 2. Notation and Conventions

- **Wire frame vs. `0x3A` subcommand payload:** Full HID frames are written starting from byte `0` (`5A <cmd> <len> <payload...>`). When documenting `0x3A` subcommands, shorthand tables show only `<payload...>` (starting at byte `3`, after `5A 3A <len>`). Trailing `0x00` padding to 64 bytes is omitted unless noted.
- **Hex formatting:** Individual values and byte offsets in prose and tables use `0x`-prefixed hexadecimal (e.g., `0x3A`), while multi-byte raw wire sequences and `test-vectors/*.json` use lowercase space-separated hex bytes (`5a 3a 02 06 01`).
- **LED indexing:** Host-side layouts in this documentation use zero-based indices (`0..N-1`, e.g., `0..=7` on Kratos S5, `0..=48` on Katana). Note that the SDK and wire protocol internally assign 1-based group numbers (`1..8` or `2..9`) in `0x04` grouping packets.
- **`CTSPP` naming:** Internal protocol identifier observed in UTF-16 debug strings inside `CTHIDRpA.dll` `[SDK-RE]`.

---

## 3. Frame Layout (`0x5A` / `CTSPP`)

All requests and responses occupy a 64-byte report padded with trailing `0x00` bytes `[HW-Verified]`:

| Byte Offset | Field | Value / Description |
| :---: | :--- | :--- |
| `0` | `start_id` | Always `0x5A` (`[StartID: 0x5A]` in `CTHIDRpA.dll` `[SDK-RE]`) |
| `1` | `command` | Command family ID (e.g., `0x02` Ack, `0x07` FW/SysInfo, `0x3A` Lighting) |
| `2` | `length` | Number of payload bytes following byte `2` (`0..=61`) |
| `3 .. 3+length` | `payload` | Command-specific data |
| `3+length .. 64` | `padding` | Zero-padded (`0x00`) |

---

## 4. Command Acknowledgment (`0x02`)

Write commands do **not** return a command-specific packet; instead the device sends an acknowledgment on Interrupt IN:

```text
5A 02 0A <echoed_cmd> <status> <request_header_echo...>
```

| Status Byte | Meaning | Observed Behavior |
| :---: | :--- | :--- |
| `0x00` | `OK` | Command accepted and applied |
| `0x81` | `REJECT` | Unsupported command/subcommand or invalid parameter (e.g., second color layer on Kratos S5 Wave) |

- `<request_header_echo>` repeats the leading fields of the request, but **not always byte-for-byte** `[HW-Verified]`: for `0x3A 0x04` the request `04 00 03 08 00 …` is acknowledged as `04 00 03 00 08` (the two bytes after the pattern ID come back in reverse order), and for `0x3A 0x0a` the request `0a 00 03 01 02 <colors…>` is acknowledged as `0a 00 03 01 00`. Hosts should match ACKs on `(echoed_cmd, subcommand)` rather than on the full echo.
- On Kratos S5, typical round-trip ACK latency is **~2.0 ms** (measured mean `2.04 ms`, max `4.5 ms` at 30 Hz and 60 Hz with 0 failures) `[HW-Verified]`.
- When a write fails or times out, the Creative SDK was observed in captures to wait ~3 seconds, retry once, and return `HRESULT 0x80004005` (`E_FAIL`) `[HW-Verified]`. Static analysis of `CTHIDRpA.dll` and `CTHID.dll` confirms the exact internal timing and locking behavior `[SDK-RE]`:
  - `CCTHIDRpA` initializes `dwTimeout = 3000 ms` and `dwMaxRetries = 1` (2 total attempts = **6 seconds** per HID transaction) before returning `0x80004005` (`E_FAIL`).
  - Inside `CCTHID::SetOutputReport`, a failed `HidD_SetOutputReport` retries once after a `100 ms` sleep.
  - Inside `CCTHID::SetOutputReportThenGetInterruptTransferInputReport`, `Global\MutexForHIDReport_...` is acquired with an `INFINITE` wait and held for the entire send + wait + retry loop; if an unrelated Interrupt IN packet signals the event, the wait restarts with a full `3000 ms` timeout.
  - Inside `CCTHIDRpA::Open` for Katana (`0x3247`) and Kratos S5 (`0x30CA`), the firmware version query (`5A 07 01 02`) retries up to **30 iterations** with a `100 ms` sleep between failures. With the 6-second transaction timeout above, `Open()` can block for up to about 183 s (`30 × (2 × 3000 + 100) ms`) when the device stops responding, which is consistent with the ~60 s `Open()` calls observed on Katana (R4); how many iterations ran in that case was not measured.

> Note: `therion23/KatanaHacking` (`USB.md`) documented `0x02` as "Error (response only)" because it did not check byte `4` (`0x00` vs `0x81`). Confirming `0x00 = success` vs `0x81 = reject` resolves that ambiguity.

---

## 5. Read Responses and Unsolicited Notifications

- **Synchronous Read Responses:** `5A <cmd> <len> <data...>` (e.g., `5A 07 10 "1.1.170323.1430"`) `[HW-Verified]`.
- **Unsolicited Device Notifications:** Hardware button presses emit `0x3A` reports on Interrupt IN without a prior host request (e.g., Kratos S5 LED button emits `07`, `09`, `10`, plus `05`/`0b` when entering slot `2` or slot `5`) `[HW-Verified]`.
- **Concurrency Requirement:** Because Interrupt IN carries both synchronous ACK/read replies and unsolicited notifications, host implementations should run a dedicated reader loop that matches ACKs by `(command, subcommand)` while forwarding unsolicited packets to an event callback (design recommendation).
