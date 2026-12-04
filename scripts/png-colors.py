#!/usr/bin/env python3
"""Reports how much of a screenshot is each of the iOS smoke test's colours.

    scripts/png-colors.py <screenshot.png>

The smoke app paints a 0x14141f background, a 0x7c5cff button and white text. The script prints
what it finds, so a CI log shows whether the app really drew, and exits 1 if the background
or the button is missing. It reads 8-bit RGB and RGBA PNGs without interlacing, which is what
`simctl io screenshot` writes.
"""
import collections
import struct
import sys
import zlib

BACKGROUND = (0x14, 0x14, 0x1F)
BUTTON = (0x7C, 0x5C, 0xFF)
WHITE = (0xFF, 0xFF, 0xFF)
TOLERANCE = 8


def read_png(path):
    data = open(path, "rb").read()
    assert data[:8] == b"\x89PNG\r\n\x1a\n", "not a PNG"
    pos, idat, header = 8, b"", None
    while pos < len(data):
        length, kind = struct.unpack(">I4s", data[pos : pos + 8])
        body = data[pos + 8 : pos + 8 + length]
        pos += 12 + length
        if kind == b"IHDR":
            header = struct.unpack(">IIBBBBB", body)
        elif kind == b"IDAT":
            idat += body
    width, height, depth, color, _, _, interlace = header
    assert depth == 8 and color in (2, 6) and interlace == 0, f"unsupported PNG {header}"
    channels = 3 if color == 2 else 4
    stride = width * channels
    raw = zlib.decompress(idat)
    rows, prev = [], bytearray(stride)
    for y in range(height):
        base = y * (stride + 1)
        filter_type = raw[base]
        line = bytearray(raw[base + 1 : base + 1 + stride])
        for i in range(stride):
            left = line[i - channels] if i >= channels else 0
            up = prev[i]
            up_left = prev[i - channels] if i >= channels else 0
            if filter_type == 1:
                line[i] = (line[i] + left) & 255
            elif filter_type == 2:
                line[i] = (line[i] + up) & 255
            elif filter_type == 3:
                line[i] = (line[i] + (left + up) // 2) & 255
            elif filter_type == 4:
                p = left + up - up_left
                pa, pb, pc = abs(p - left), abs(p - up), abs(p - up_left)
                pred = left if pa <= pb and pa <= pc else up if pb <= pc else up_left
                line[i] = (line[i] + pred) & 255
        rows.append(line)
        prev = line
    return width, height, channels, rows


def near(pixel, target):
    return all(abs(a - b) <= TOLERANCE for a, b in zip(pixel, target))


def main():
    width, height, channels, rows = read_png(sys.argv[1])
    total = width * height
    counts = collections.Counter()
    common = collections.Counter()
    for line in rows:
        for x in range(0, width * channels, channels):
            pixel = (line[x], line[x + 1], line[x + 2])
            common[pixel] += 1
            for name, target in (("background", BACKGROUND), ("button", BUTTON), ("white", WHITE)):
                if near(pixel, target):
                    counts[name] += 1
    print(f"screenshot {width}x{height}")
    for name in ("background", "button", "white"):
        print(f"  {name:<10} {counts[name]:>9} px  {100 * counts[name] / total:6.2f}%")
    print("  most common colours:")
    for pixel, n in common.most_common(5):
        print(f"    #{pixel[0]:02x}{pixel[1]:02x}{pixel[2]:02x}  {100 * n / total:6.2f}%")
    ok = counts["background"] / total > 0.5 and counts["button"] / total > 0.0005
    print("RESULT:", "the smoke app drew its background and button" if ok else "the smoke app did NOT draw")
    sys.exit(0 if ok else 1)


main()
