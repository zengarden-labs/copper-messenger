#!/usr/bin/env python3
"""Make Copper's icons from the v3 logo (drawn in Copper's Draw, user 2026-12-01).

The drawing is 10 by 10 cells: a white square cut by a dark spiral, with a 4 by 4 dot in
it. The white stays white, the dark goes (transparent), the dot takes the status colour
(the icons here: verdigris, online; the tray changes it). The square's four outer corners
are rounded, and the canvas is a cell wider on each side: 12 by 12.

Writes assets/copper-logo-v3.png, assets/icon/copper.svg and copper-<size>.png, and the
Android drawables that show the logo (android/overlay/copper/res/drawable*/) and the
launcher PNGs Android falls back to (mipmap-*dpi/, replacing Jami's), and the Flutter
app's icons for Android and iOS (mobile/). The tray draws
the same shapes (tray.rs).

Needs `rsvg-convert`. Run: python3 -I scripts/icon.py
"""

import subprocess
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
OUT = REPO / "assets" / "icon"
DRAWABLE = REPO / "android" / "overlay" / "copper" / "res"
MARK = "#ffffff"
# Verdigris, the green of the Copper theme, on every device (user, 2026-12-29).
DOT = "#4fc3aa"
MOBILE = REPO / "mobile" / "android" / "app" / "src" / "main" / "res"
IOS_ICON = REPO / "mobile" / "ios" / "Runner" / "Assets.xcassets" / "AppIcon.appiconset" / "Icon-1024.png"
SIZES = [32, 48, 64, 128, 256, 512]
N = 12  # cells across the canvas
PAD = 1  # empty cells round the square
R = 1.5  # the square's corner radius, in cells

# The two white pieces in cells of the 10 by 10 drawing: (x, y) points, or ("arc", x, y)
# for a quarter circle of radius R ending at (x, y).
PIECES = [
    # Top left: the top band and the left arm, down to the spiral's base.
    [(R, 0), (7, 0), (7, 2), (2, 2), (2, 7), (0, 7), (0, R), ("arc", R, 0)],
    # The rest: the right column and the bottom band, round three corners.
    [(8, 0), (10 - R, 0), ("arc", 10, R), (10, 10 - R), ("arc", 10 - R, 10), (R, 10), ("arc", 0, 10 - R), (0, 8), (8, 8)],
]
DOT_RECT = (3, 3, 7, 7)  # x0, y0, x1, y1


def outline_d(piece, u):
    """An SVG/Android path for a piece, `u` pixels a cell."""
    out = []
    for i, p in enumerate(piece):
        if p[0] == "arc":
            out.append(f"A{R * u:.2f},{R * u:.2f} 0 0 1 {(p[1] + PAD) * u:.2f},{(p[2] + PAD) * u:.2f}")
        else:
            out.append(f"{'M' if i == 0 else 'L'}{(p[0] + PAD) * u:.2f},{(p[1] + PAD) * u:.2f}")
    return "".join(out) + "Z"


def dot_rect(u):
    x0, y0, x1, y1 = DOT_RECT
    return ((x0 + PAD) * u, (y0 + PAD) * u, (x1 - x0) * u, (y1 - y0) * u)


def svg(size, dot=DOT):
    u = size / N
    d = dot_rect(u)
    pieces = "\n  ".join(f'<path d="{outline_d(p, u)}" fill="{MARK}"/>' for p in PIECES)
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {size} {size}" width="{size}" height="{size}">
  <!-- Copper: the logo drawn in Copper (white, the dot in the status colour), on transparent. Made by scripts/icon.py. -->
  {pieces}
  <rect x="{d[0]:.2f}" y="{d[1]:.2f}" width="{d[2]:.2f}" height="{d[3]:.2f}" fill="{dot}"/>
</svg>
"""


def path(rects):
    return "".join(f"M{x:.2f},{y:.2f}h{w:.2f}v{h:.2f}h{-w:.2f}z" for x, y, w, h in rects)


def paths(indent, size=512, dot=DOT):
    """The pieces and the dot as Android vector paths on a `size` grid."""
    u = size / N
    sp = " " * indent
    out = "".join(f'{sp}<path android:fillColor="#FFFFFFFF"\n{sp}    android:pathData="{outline_d(p, u)}" />\n' for p in PIECES)
    return out + f'{sp}<path android:fillColor="{dot.upper()}"\n{sp}    android:pathData="{path([dot_rect(u)])}" />\n'


def mono(indent, size=512):
    """The logo in one colour (white), dot included: notification and themed icons."""
    u = size / N
    sp = " " * indent
    d = "".join(outline_d(p, u) for p in PIECES) + path([dot_rect(u)])
    return f'{sp}<path android:fillColor="#FFFFFFFF"\n{sp}    android:pathData="{d}" />\n'


LEGACY = {"mdpi": 48, "hdpi": 72, "xhdpi": 96, "xxhdpi": 144, "xxxhdpi": 192}


def legacy_svg(size):
    """The launcher icon without the adaptive layers: the logo on a black rounded
    square, at the 72/108 the adaptive icon shows it."""
    inner = size * 72 / 108
    off = (size - inner) / 2
    k = inner / 512
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {size} {size}" width="{size}" height="{size}">
  <rect width="{size}" height="{size}" rx="{size * 0.22:.2f}" fill="#000000"/>
  <g transform="translate({off:.2f},{off:.2f}) scale({k:.5f})">{svg(512, DOT).split(">", 1)[1].rsplit("</svg>", 1)[0]}</g>
</svg>
"""


def android():
    for d, size in LEGACY.items():
        out = DRAWABLE / f"mipmap-{d}" / "ic_launcher.png"
        out.parent.mkdir(parents=True, exist_ok=True)
        subprocess.run(["rsvg-convert", "-w", str(size), "-h", str(size), "-o", str(out)], input=legacy_svg(size).encode(), check=True)
    logo = f"""<?xml version="1.0" encoding="utf-8"?>
<!-- copper: the logo (scripts/icon.py), white shapes and the verdigris dot. -->
<vector xmlns:android="http://schemas.android.com/apk/res/android"
    android:width="100dp" android:height="100dp"
    android:viewportWidth="512" android:viewportHeight="512">
{paths(4)}</vector>
"""
    for f in ["drawable/jami_full_logo.xml", "drawable/ic_jami_full_logo.xml", "drawable-night/jami_full_logo.xml"]:
        (DRAWABLE / f).write_text(logo)
    (DRAWABLE / "drawable/ic_launcher_foreground.xml").write_text(f"""<?xml version="1.0" encoding="utf-8"?>
<!-- copper: the logo (assets/icon/copper.svg), the 512 grid mapped onto the 72 dp an adaptive
     icon shows of its 108. Made by scripts/icon.py. -->
<vector xmlns:android="http://schemas.android.com/apk/res/android"
    android:width="108dp" android:height="108dp"
    android:viewportWidth="108" android:viewportHeight="108">
    <group android:translateX="18" android:translateY="18"
        android:scaleX="0.140625" android:scaleY="0.140625">
{paths(8)}    </group>
</vector>
""")
    (DRAWABLE / "drawable/ic_ring_logo_white.xml").write_text(f"""<?xml version="1.0" encoding="utf-8"?>
<!-- copper: the notification icon, the logo in white (android/build.sh removes Jami's PNGs
     of it, which phones took over a drawable-anydpi vector). Made by scripts/icon.py. -->
<vector xmlns:android="http://schemas.android.com/apk/res/android"
    android:width="24dp" android:height="24dp"
    android:viewportWidth="512" android:viewportHeight="512">
{mono(4)}</vector>
""")
    (DRAWABLE / "drawable/copper_mark_mono.xml").write_text(f"""<?xml version="1.0" encoding="utf-8"?>
<!-- copper: the logo in one colour, for themed launcher icons (same placement as the
     launcher foreground). Made by scripts/icon.py. -->
<vector xmlns:android="http://schemas.android.com/apk/res/android"
    android:width="108dp" android:height="108dp"
    android:viewportWidth="108" android:viewportHeight="108">
    <group android:translateX="18" android:translateY="18"
        android:scaleX="0.140625" android:scaleY="0.140625">
{mono(8)}    </group>
</vector>
""")
    (DRAWABLE / "drawable/ic_jami.xml").write_text(f"""<?xml version="1.0" encoding="utf-8"?>
<!-- copper: Jami's logo slot shows copper's icon (assets/icon/copper.svg). Made by scripts/icon.py. -->
<vector xmlns:android="http://schemas.android.com/apk/res/android"
    android:width="116dp" android:height="116dp"
    android:viewportWidth="512" android:viewportHeight="512">
{paths(4)}</vector>
""")


def png(text, size, out):
    out.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(["rsvg-convert", "-w", str(size), "-h", str(size), "-o", str(out)], input=text.encode(), check=True)


def flutter():
    """The Flutter app: the launcher PNGs, the adaptive icon's foreground (the logo on the
    72 of 108 it shows) and the iPhone's icon, on black (iOS takes no transparency)."""
    def placed(size, share, ground):
        inner = size * share
        off = (size - inner) / 2
        logo = svg(512).split(">", 1)[1].rsplit("</svg>", 1)[0]
        return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {size} {size}" width="{size}" height="{size}">'
                f'{ground}<g transform="translate({off:.2f},{off:.2f}) scale({inner / 512:.5f})">{logo}</g></svg>')

    for d, size in LEGACY.items():
        png(legacy_svg(size), size, MOBILE / f"mipmap-{d}" / "ic_launcher.png")
        full = size * 108 // 48
        png(placed(full, 72 / 108, ""), full, MOBILE / f"drawable-{d}" / "ic_launcher_foreground.png")
    png(placed(1024, 0.72, '<rect width="1024" height="1024" fill="#000000"/>'), 1024, IOS_ICON)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "copper.svg").write_text(svg(512))
    for size in SIZES:
        out = OUT / f"copper-{size}.png"
        subprocess.run(["rsvg-convert", "-w", str(size), "-h", str(size), "-o", str(out)], input=svg(size).encode(), check=True)
    android()
    flutter()
    subprocess.run(["rsvg-convert", "-w", "1024", "-h", "1024", "-o", str(REPO / "assets" / "copper-logo-v3.png")], input=svg(1024).encode(), check=True)


if __name__ == "__main__":
    main()
