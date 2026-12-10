#!/usr/bin/env python3
"""Regenerate background.tiff and dmg-layout.DS_Store for the macOS DMG window (see README.md here).

Needs:
    pip install 'pillow>=12' ds_store==1.3.3 mac_alias==2.2.3

Runs on any OS, no Mac needed. Both outputs come from this script alone, so they carry nothing
from the machine that made them: no local paths, user or disk names, dates or volume UUIDs.

    python3 packaging/macos/dmg/generate.py
"""

import datetime
import os
import sys

from ds_store import DSStore
from mac_alias import Alias, TargetInfo, VolumeInfo
from PIL import Image, ImageCms, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))

# Keep in sync with package.sh (volume name) and README.md (layout).
VOLUME = "Studio Ultra"
WIDTH, HEIGHT = 660, 400  # window content, pt; the background's 1x size
TITLE_BAR = 32
ICON_SIZE = 128
PALETTE = 16  # colours in background.tiff
ICONS = {"Studio Ultra.app": (326, 205), "Applications": (574, 205)}
# A fixed date for the alias and the colour profile. Finder never matches it against the image
# (each build is a new volume): it finds the background by volume name and path.
FIXED_DATE = datetime.datetime(2026, 10, 8, tzinfo=datetime.timezone.utc)


LOGO_DARK, LOGO_RED = (34, 39, 42), (254, 76, 64)
INK, MUTED, PAPER, PANEL = (24, 24, 27), (113, 113, 122), (255, 255, 255), (244, 244, 245)
FONTS = os.path.join(HERE, "..", "..", "..", "assets", "fonts")


def draw_logo(d, cx, cy, size):
    """The Studio Ultra logo (assets/app-icon/studioultra.svg, 1024-unit artwork) without its tile."""
    k = size / 1024
    T = lambda x, y: (cx + (x - 512) * k, cy + (y - 512) * k)
    d.pieslice([*T(246, 410), *T(722, 886)], 180, 360, fill=LOGO_DARK)
    d.polygon([T(663, 238), T(753, 238), T(452, 786), T(361, 786)], fill=LOGO_RED)
    d.ellipse([*T(697, 396), *T(789, 488)], fill=LOGO_DARK)


def render(scale):
    """Draws the background with Pillow and the bundled Inter font, so every machine draws the
    same pixels; drawn at 4x and reduced for antialiasing."""
    ss = 4
    k = scale * ss
    im = Image.new("RGB", (WIDTH * k, HEIGHT * k), PAPER)
    d = ImageDraw.Draw(im)
    font = lambda name, pt: ImageFont.truetype(os.path.join(FONTS, name), pt * k)
    d.rectangle([0, 0, 232 * k, HEIGHT * k], fill=PANEL)
    draw_logo(d, 116 * k, 200 * k, 200 * k)
    d.rectangle([232 * k, 0, 233 * k, HEIGHT * k], fill=(212, 212, 216))
    d.text((267 * k, 44 * k), "Studio Ultra", font=font("Inter-Bold.ttf", 30), fill=INK)
    d.text((268 * k, 86 * k), "by Ryvont", font=font("Inter-Medium.ttf", 12), fill=MUTED)
    d.rectangle([267 * k, 110 * k, 297 * k, 113 * k], fill=LOGO_RED)
    # Arrow from the app icon (326, 205) to Applications (574, 205), clear of both icon boxes.
    d.rectangle([414 * k, 203 * k, 476 * k, 207 * k], fill=INK)
    d.polygon([(474 * k, 194 * k), (492 * k, 205 * k), (474 * k, 216 * k)], fill=LOGO_RED)
    d.rectangle([267 * k, 335 * k, 624 * k, 335.6 * k], fill=(212, 212, 216))
    d.text((267 * k, 350 * k), "D R A G   O N T O   A P P L I C A T I O N S   T O   I N S T A L L",
           font=font("Inter-Medium.ttf", 9), fill=MUTED)
    return im.resize((WIDTH * scale, HEIGHT * scale), Image.LANCZOS)


def quantize(im):
    # No dithering: dither noise compresses badly and the artwork has flat fills.
    return im.quantize(PALETTE, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE)


def srgb_profile():
    # LittleCMS's built-in sRGB ("No copyright, use freely"), with its creation date fixed.
    icc = bytearray(ImageCms.ImageCmsProfile(ImageCms.createProfile("sRGB")).tobytes())
    d = FIXED_DATE
    icc[24:36] = b"".join(v.to_bytes(2, "big") for v in (d.year, d.month, d.day, 0, 0, 0))
    if icc[84:100] != bytes(16):
        sys.exit("error: the sRGB profile has an ID; recompute it after fixing the date")
    return bytes(icc)


def write_tiff(out):
    """1x (72 dpi) and 2x (144 dpi) in one TIFF, as `tiffutil -cathidpicheck` writes them."""
    one, two = (quantize(render(s)) for s in (1, 2))
    two.encoderinfo = {"dpi": (144, 144)}  # the rest as the first page
    # Opaque 16-colour palette, Deflate: the artwork is three inks plus antialiasing, and a palette
    # keeps the file under ~100 KB (repository assets must stay small). As PhotoCraft's.
    one.save(
        out,
        "TIFF",
        save_all=True,
        append_images=[two],
        compression="tiff_adobe_deflate",  # brand-ok: Pillow's name for TIFF compression 8 (Deflate)
        dpi=(72, 72),
        icc_profile=srgb_profile(),
    )
    with Image.open(out) as im:
        im.seek(1)
        if im.info.get("dpi") != (144, 144):
            sys.exit("error: the 2x page isn't 144 dpi (needs Pillow 12 or later)")
        strips = []
        for page in (0, 1):
            im.seek(page)
            strips += zip(im.tag_v2[273], im.tag_v2[279])  # StripOffsets, StripByteCounts
    # TIFF keeps directories and tag data on even offsets. When a strip ends on an odd one, libtiff
    # leaves the padding byte after it uninitialised, so the file changed from run to run with
    # identical pixels. Zero it: nothing refers to that byte.
    starts = {o for o, _ in strips}
    with open(out, "r+b") as f:
        for o, n in strips:
            if (o + n) % 2 and o + n not in starts:
                f.seek(o + n)
                f.write(bytes(1))


def background_alias():
    # What Finder stores for /.background/background.tiff on the volume, minus anything about the
    # machine (dmgbuild writes the same kind of alias from a mounted image). Disk type 5 (ejectable),
    # the volume flags and the folder/file ids (25, 26) are what Finder wrote on a test image; the ids
    # are only hints, as the volume's creation date.
    volume = VolumeInfo(VOLUME, FIXED_DATE, b"H+", 5, 0x0D02, b"\0\0")
    volume.posix_path = f"/Volumes/{VOLUME}"
    target = TargetInfo(0, "background.tiff", 25, 26, FIXED_DATE, b"\0\0\0\0", b"\0\0\0\0")
    target.folder_name = ".background"
    target.cnid_path = [25]
    target.carbon_path = f"{VOLUME}:.background:\0background.tiff"
    target.posix_path = "/.background/background.tiff"
    return Alias(volume=volume, target=target).to_bytes()


def write_ds_store(out):
    if os.path.exists(out):
        os.remove(out)
    with DSStore.open(out, "w+") as d:
        d["."]["bwsp"] = {
            "ShowStatusBar": False,
            "ShowToolbar": False,
            "ShowTabView": False,
            "ContainerShowSidebar": False,
            "ShowSidebar": False,
            "WindowBounds": f"{{{{200, 528}}, {{{WIDTH}, {HEIGHT + TITLE_BAR}}}}}",
        }
        d["."]["icvp"] = {
            "viewOptionsVersion": 1,
            "backgroundType": 2,
            "backgroundImageAlias": background_alias(),
            "backgroundColorRed": 1.0,
            "backgroundColorGreen": 1.0,
            "backgroundColorBlue": 1.0,
            "gridOffsetX": 0.0,
            "gridOffsetY": 0.0,
            "gridSpacing": 100.0,
            "arrangeBy": "none",
            "showIconPreview": True,
            "showItemInfo": False,
            "labelOnBottom": True,
            "textSize": 16.0,
            "iconSize": float(ICON_SIZE),
        }
        d["."]["vSrn"] = ("long", 1)
        for name, pos in ICONS.items():
            d[name]["Iloc"] = pos


def main():
    write_tiff(os.path.join(HERE, "background.tiff"))
    write_ds_store(os.path.join(HERE, "dmg-layout.DS_Store"))


if __name__ == "__main__":
    main()
