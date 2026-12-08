# Studio Ultra app icon

**Creature:** an owl with ear tufts, in a frontal head-and-shoulders portrait. It is the template the
other Crafting App icons follow.

## Palette

Exactly three colours:

| Colour | Hex | Used for |
|---|---|---|
| Ink | `#0b0b0c` | line work and the figure's contour |
| Paper | `#efe9dc` | the figure (the owl) |
| Studio Ultra violet (app colour) | `#8b5cf6` | the full-bleed field behind the figure |

## Geometry and style

- A 512-unit viewBox tile, rounded square `rx=112`, with the app colour full bleed (no frame or border).
- An engraving-style portrait in the owl-template framing: the top of the head near y 80–100, the
  eyes at about 40 % of the height, and the shoulders running off the bottom edge.
- macOS renders (`studioultra.icns`, `studioultra-macos-512.png`) put the tile in Apple's grid (824 of
  1024 px, transparent margin). Windows, Linux and the web use the full-bleed tile.

## Provenance

The owner drew it in Ryvont as a 2880 px engraving-style image, vectorised with potrace, which keys
the drawing to the three-colour palette and traces the ink. Licence: [LICENSE.txt](LICENSE.txt) (MIT OR Apache-2.0).

## Files

| File | What |
|---|---|
| `studioultra.svg` | canonical artwork, traced at 2048 px (about 1 MB) |
| `studioultra-small.svg` | lighter trace at 1024 px (about 450 KB), for when size matters |
| `studioultra-1024.png` | 1024 px render |
| `studioultra-macos-512.png` | runtime Dock icon on macOS (embedded by `apps/studioultra/src/main.rs`) |
| `studioultra.icns` | macOS bundle icon (`CFBundleIconFile`) |
| `studioultra.ico` | Windows icon, 16–256 px (embedded in `studioultra.exe` by `apps/studioultra/build.rs`) |
| `hicolor/<size>/apps/com.ryvont.studioultra.png`, `hicolor/scalable/…svg` | Linux icon theme, used by `packaging/linux/com.ryvont.studioultra.desktop` |

The web app's `apps/studioultra-web/web/favicon.png` (128 px) comes from the same artwork.

## How the icon reaches each OS

- **macOS:** the window icon set at startup (`ViewportBuilder::with_icon`) is the Dock and app-switcher
  icon when the app runs unbundled. A future `.app` bundle points `CFBundleIconFile` at `studioultra.icns`.
- **Windows:** `build.rs` embeds `studioultra.ico` as the exe's resource icon (Explorer, Start menu,
  pinned taskbar), and the runtime icon covers the window, taskbar and Alt-Tab.
- **Linux:** the runtime icon plus `with_app_id("com.ryvont.studioultra")`, which Wayland matches to
  the `.desktop` file. Install the `hicolor/` tree under `/usr/share/icons/hicolor/` and the desktop
  file under `/usr/share/applications/`.

## Regenerate

`packaging/icons.sh` (needs `resvg`; `iconutil` on macOS for the `.icns`; the `.ico` is packed by
`cargo xtask ico`). To change the artwork, replace `studioultra.svg` and `studioultra-small.svg`, then run the script. Every derived file needs its `.attribution` sidecar
and a row in `ATTRIBUTION.md`.

## Nightly channel

The nightly derivatives keep the foreground artwork, alpha and macOS padding unchanged. Only the
background contribution changes, from the Studio Ultra violet (`#8b5cf6`) to the deeper Nightly field
(`#3c2a63`). There is no letter badge or crescent; the app and the Launcher also say the channel in
text.

| File | What |
|---|---|
| `studioultra-nightly.png` | 256 px native icon: the Linux tar member and the runtime icon on Windows/Linux |
| `studioultra-nightly.ico` | Windows icon, 16–256 px, embedded in `studioultra.exe` by `build.rs` for the nightly channel only |
| `studioultra-nightly-1024.png` | 1024 px master for the `.icns` slots |
| `studioultra-nightly.icns` | macOS bundle icon (`CFBundleIconFile`) of `Studio Ultra Nightly.app` |
| `studioultra-nightly-macos-512.png` | Runtime Dock icon on macOS |

Input/output hashes and the palette recipe are recorded in
[`nightly-provenance.json`](nightly-provenance.json). Stable source files are not recoloured:
`packaging/macos/nightly.sh`, `packaging/linux/nightly.sh` and `packaging/windows/nightly.ps1`
select these files, and nothing in the stable package does.
