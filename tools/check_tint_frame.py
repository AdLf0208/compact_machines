#!/usr/bin/env python3
"""The parsed pixel assertion beside the machine-tint e2e screenshots.

Reads a PNG the way `ctl screenshot` writes it (8-bit RGB/RGBA, non-interlaced;
stdlib only: zlib + struct) and counts machine-tinted pixels:

  red     the red dye's #B3312C family: the red channel clearly dominant
  yellow  the normal template's #FBF236 family: red and green high, blue low

Usage: check_tint_frame.py IMAGE red|no-red|item-red|item-no-red
  red       the world band: exit 0 only when both families are present (the
            dyed machine's frame is red and the undyed one keeps the
            template's yellow)
  no-red    the world band: exit 0 only when no red pixel is present (the
            SELFTEST inversion)
  item-red  the hotbar band: exit 0 only when both families are present (the
            red-dyed machine item's icon is red and the normal one's yellow)
  item-no-red
            the hotbar band: the SELFTEST inversion of item-red
"""
import struct
import sys
import zlib


def read_png(path):
    """(width, height, channels, rows) of an 8-bit RGB/RGBA non-interlaced PNG."""
    with open(path, "rb") as file:
        data = file.read()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise SystemExit(f"{path}: not a PNG")
    pos, idat, width, height, kind = 8, b"", 0, 0, 0
    while pos < len(data):
        (length,) = struct.unpack(">I", data[pos:pos + 4])
        chunk_type = data[pos + 4:pos + 8]
        chunk = data[pos + 8:pos + 8 + length]
        if chunk_type == b"IHDR":
            width, height, depth, kind, _, _, interlace = struct.unpack(
                ">IIBBBBB", chunk
            )
            if depth != 8 or kind not in (2, 6) or interlace:
                raise SystemExit(
                    f"{path}: unsupported PNG ({depth}-bit, type {kind}, interlace {interlace})"
                )
        elif chunk_type == b"IDAT":
            idat += chunk
        elif chunk_type == b"IEND":
            break
        pos += 12 + length
    raw = zlib.decompress(idat)
    channels = 4 if kind == 6 else 3
    stride = width * channels
    rows, previous, i = [], bytearray(stride), 0
    for _ in range(height):
        filter_type = raw[i]
        i += 1
        line = bytearray(raw[i:i + stride])
        i += stride
        if filter_type == 1:
            for x in range(channels, stride):
                line[x] = (line[x] + line[x - channels]) & 255
        elif filter_type == 2:
            for x in range(stride):
                line[x] = (line[x] + previous[x]) & 255
        elif filter_type == 3:
            for x in range(stride):
                left = line[x - channels] if x >= channels else 0
                line[x] = (line[x] + ((left + previous[x]) >> 1)) & 255
        elif filter_type == 4:
            for x in range(stride):
                left = line[x - channels] if x >= channels else 0
                up = previous[x]
                upleft = previous[x - channels] if x >= channels else 0
                p = left + up - upleft
                pa, pb, pc = abs(p - left), abs(p - up), abs(p - upleft)
                pred = left if pa <= pb and pa <= pc else (up if pb <= pc else upleft)
                line[x] = (line[x] + pred) & 255
        elif filter_type != 0:
            raise SystemExit(f"{path}: unknown filter {filter_type}")
        rows.append(line)
        previous = line
    return width, height, channels, rows


def main():
    modes = ("red", "no-red", "item-red", "item-no-red")
    if len(sys.argv) != 3 or sys.argv[2] not in modes:
        raise SystemExit("usage: check_tint_frame.py IMAGE " + "|".join(modes))
    mode = sys.argv[2]
    width, height, channels, rows = read_png(sys.argv[1])
    if mode.startswith("item-"):
        # The machine items are hotbar icons: read the bottom band only. The
        # hearts of a survival HUD sit above it, the hand is empty in this
        # phase, and the two icons are the only coloured things in it.
        top, bottom = height - 80, height
        least = 20
    else:
        # The HUD (hotbar, hearts, chat) is the bottom third; the top edge is sky.
        top, bottom = height // 12, height * 7 // 10
        least = 200
    red = yellow = 0
    for y in range(top, bottom):
        row = rows[y]
        for x in range(width):
            r, g, b = row[x * channels:x * channels + 3]
            if channels == 4 and row[x * channels + 3] < 128:
                continue
            if r >= 40 and r > 2 * g and r > 2 * b:
                red += 1
            elif (
                g >= 60
                and r <= 2 * g
                and r >= g // 2
                and r > 2 * b
                and g > 2 * b
            ):
                yellow += 1
    print(f"tint frame {width}x{height}: red={red} yellow={yellow}")
    if mode in ("red", "item-red"):
        # Both items are in frame: the red-dyed one and the one keeping its
        # template colour. A handful of stray pixels never counts.
        if red < least or yellow < least:
            print("FAIL: the dyed and the undyed machine frames were not both tinted")
            return 1
        print("the dyed machine's frame is red and the undyed one's is yellow")
        return 0
    if red:
        print(f"FAIL: the dyed machine's frame is still tinted red ({red} pixels)")
        return 1
    print("no red machine pixels")
    return 0


if __name__ == "__main__":
    sys.exit(main())
