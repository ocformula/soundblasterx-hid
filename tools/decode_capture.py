# SPDX-License-Identifier: MPL-2.0
# Decode 0x5A / 0x3A packets from a USBPcap capture (optionally aligned with step/note logs).

from __future__ import annotations

import argparse
import datetime
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from usbpcap import read_packets  # noqa: E402

SUBCOMMANDS_0X3A = {
    0x00: "CapQuery00",
    0x03: "GetPeriodRange",
    0x04: "SetLedGrouping",
    0x05: "GetLedGrouping",
    0x06: "SetMasterLed",
    0x07: "GetMasterLed",
    0x08: "SetSlotPattern",
    0x09: "GetSlotPattern",
    0x0A: "SetCustomization",
    0x0B: "GetCustomization",
    0x0E: "CapQuery0E",
    0x0F: "SetActiveSlot",
    0x10: "GetActiveSlot",
    0x14: "CapQuery14",
    0x15: "SetProfileName",
    0x16: "GetProfileName",
    0x1A: "CapQuery1A",
}


def decode_text_lines(path: str) -> list[str]:
    with open(path, "rb") as f:
        raw = f.read()
    encoding = "utf-16" if raw[:2] in (b"\xff\xfe", b"\xfe\xff") else "utf-8-sig"
    return raw.decode(encoding, errors="replace").splitlines()


def annotate_frame(payload: bytes) -> str:
    trimmed = payload.rstrip(b"\x00")
    hex_str = trimmed.hex(" ")
    if len(trimmed) < 3 or trimmed[0] != 0x5A:
        return hex_str

    cmd = trimmed[1]
    if cmd == 0x02 and len(trimmed) >= 5:
        status = "OK" if trimmed[4] == 0x00 else f"ERR({trimmed[4]:02x})"
        return f"{hex_str}  [ACK cmd={trimmed[3]:02x} {status}]"
    if cmd == 0x07:
        return f"{hex_str}  [SysInfo/FW]"
    if cmd == 0x3A and len(trimmed) >= 4:
        sub = trimmed[3]
        name = SUBCOMMANDS_0X3A.get(sub, f"Sub({sub:02x})")
        return f"{hex_str}  [0x3A {name}]"
    return hex_str


def main() -> int:
    parser = argparse.ArgumentParser(description="Decode Creative 0x5A HID frames from USBPcap")
    parser.add_argument("pcap", help="Path to USBPcap (DLT 249) capture file")
    parser.add_argument("dev", type=int, help="USB device address to filter")
    parser.add_argument("--steps", help="Optional steps.log from CreativeCapture")
    parser.add_argument("--notes", help="Optional notes.log from CreativeCapture")
    args = parser.parse_args()

    events: list[tuple[datetime.datetime, str]] = []

    if args.steps:
        for line in decode_text_lines(args.steps):
            m = re.match(r"(\S+Z) (START|END  |FAIL |  SetLedSettings|  ExecuteCommand)(.*)", line.rstrip())
            if m and m.group(2) in ("START", "  SetLedSettings", "FAIL "):
                ts = datetime.datetime.fromisoformat(m.group(1).replace("Z", "+00:00"))
                events.append((ts, "#" + m.group(2).strip() + m.group(3)))

    if args.notes:
        for line in decode_text_lines(args.notes):
            m = re.match(r"(\S+Z) (.*)", line.strip())
            if m:
                ts = datetime.datetime.fromisoformat(m.group(1).replace("Z", "+00:00"))
                events.append((ts, "## NOTE " + m.group(2)))

    for p in read_packets(args.pcap):
        if p["dev"] != args.dev:
            continue
        d = p["data"]
        if p["xfer"] == 2 and p["stage"] == 0 and p["out"] and len(d) > 8 and d[1] == 0x09:
            events.append((p["t"], "OUT " + annotate_frame(d[8:])))
        elif p["xfer"] == 1 and not p["out"] and len(d) > 0:
            events.append((p["t"], " IN " + annotate_frame(d)))

    events.sort(key=lambda e: e[0])
    for t, s in events:
        print(t.strftime("%H:%M:%S.%f")[:-3], s)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
