# Capture Decoding Tools

Python 3 scripts (standard library only) for inspecting USBPcap (DLT 249) captures of Creative `0x5A` / `0x3A` HID traffic.

- [`usbpcap.py`](usbpcap.py) — Minimal USBPcap DLT 249 packet reader.
- [`decode_capture.py`](decode_capture.py) — Extracts Control `SET_REPORT` (`OUT`) and Interrupt IN (`IN`) 64-byte reports for a target USB device address and annotates `0x5A` / `0x02` / `0x3A` commands.

## Usage

1. Capture USB HID traffic on Windows with USBPcap (`USBPcapCMD -A`). The reader accepts classic `.pcap` only; if you capture with Wireshark, save as "Wireshark/tcpdump/... - pcap", not `.pcapng`.
2. Find the USB device address (`dev`) of the Sound BlasterX speaker in Wireshark or the USBPcap stream.
3. Run the decoder:

```sh
python3 tools/decode_capture.py path/to/capture.pcap <usb_dev_addr>
```

## Optional Log Alignment (`--steps`, `--notes`)

`--steps` and `--notes` are **optional** UTC timestamp logs that interleave test-step markers with decoded USB packets:

```sh
python3 tools/decode_capture.py capture.pcap 11 --steps steps.log --notes notes.log
```

- `--steps`: Expects UTC ISO-8601 lines such as `2026-11-28T07:45:12.345Z START <step_name>` (UTF-8 or UTF-16).
- `--notes`: Expects UTC ISO-8601 lines such as `2026-11-28T07:46:00.000Z <operator note>` (UTF-8 or UTF-16).
