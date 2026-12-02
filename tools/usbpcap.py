# SPDX-License-Identifier: MPL-2.0
# Minimal USBPcap (DLT 249) reader using Python standard library only.

from __future__ import annotations

import datetime
import struct
from typing import Iterator

FUNC_NAMES = {
    0x08: "CTRL",
    0x09: "BULK/INT",
    0x0A: "ISO",
}


def read_packets(path: str) -> Iterator[dict]:
    """Yield parsed USBPcap packet records from a DLT 249 pcap file."""
    with open(path, "rb") as f:
        data = f.read()

    if len(data) < 24:
        raise ValueError("File too small to be a pcap capture")

    magic = struct.unpack_from("<I", data, 0)[0]
    if magic != 0xA1B2C3D4:
        raise ValueError(f"Unsupported pcap magic {hex(magic)} (expected 0xa1b2c3d4)")

    linktype = struct.unpack_from("<I", data, 20)[0]
    if linktype != 249:
        raise ValueError(f"Unsupported linktype {linktype} (expected USBPcap DLT 249)")

    offset = 24
    while offset + 16 <= len(data):
        ts, us, incl, _orig = struct.unpack_from("<IIII", data, offset)
        offset += 16
        pkt = data[offset : offset + incl]
        offset += incl
        if len(pkt) < 27:
            continue

        hlen, irp, status, func, info, bus, dev, ep, xfer, dlen = struct.unpack_from(
            "<HQIHBHHBBI", pkt, 0
        )
        stage = pkt[27] if xfer == 2 and hlen >= 28 else None
        yield {
            "t": datetime.datetime.fromtimestamp(ts + us / 1e6, datetime.timezone.utc),
            "irp": irp,
            "status": status,
            "func": func,
            "out": not (info & 1),
            "bus": bus,
            "dev": dev,
            "ep": ep,
            "xfer": xfer,
            "stage": stage,
            "data": pkt[hlen : hlen + dlen],
        }
