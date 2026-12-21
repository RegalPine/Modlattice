#!/usr/bin/env python3
"""生成 Modlattice 桌面应用图标 icons/icon.png（32x32 RGBA，纯标准库，无网络依赖）。"""
import struct
import zlib
from pathlib import Path

SIZE = 32
out = Path(__file__).resolve().parent.parent / "crates" / "modlattice-desktop" / "icons" / "icon.png"
out.parent.mkdir(parents=True, exist_ok=True)

# 纯色方块（品牌蓝）+ 不透明，够作占位真实图标；真品牌资源后续替换。
R, G, B, A = 37, 99, 235, 255
raw = bytearray()
for y in range(SIZE):
    raw.append(0)  # filter type: None
    for x in range(SIZE):
        raw += bytes((R, G, B, A))


def chunk(tag: bytes, data: bytes) -> bytes:
    return (
        struct.pack(">I", len(data))
        + tag
        + data
        + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)
    )


png = b"\x89PNG\r\n\x1a\n"
png += chunk(b"IHDR", struct.pack(">IIBBBBB", SIZE, SIZE, 8, 6, 0, 0, 0))
png += chunk(b"IDAT", zlib.compress(bytes(raw), 9))
png += chunk(b"IEND", b"")
out.write_bytes(png)
print(f"wrote {out} ({len(png)} bytes)")
