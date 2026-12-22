# OLED Mockup for SolidCraft

![OLED Mockup overview](images/workshop-card.png)

Project an interactive, pixel-accurate 128×64 OLED display onto any face of your 3D CAD model — flat or curved — directly in the 3D viewport and in the Render workspace. Built on SolidCraft's `screen@0.1` and `shaders@0.2` capabilities in clean-room Rust/WebAssembly + WGSL.

**Requires SolidCraft 0.68.0 or newer.** If the install fails, update SolidCraft first.

## Install

1. **SolidCraft Workshop:** Open [OLED Mockup on SolidCraft Workshop](https://workshop.solidcraft.io/plugin/hainlein/oled-mockup) and click **Open in SolidCraft**.
2. **Or Install from URL:** In SolidCraft choose **Preferences › Plugins › Install from URL…** and enter:
   ```text
   Hainlein4711/solidcraft-oled-mockup
   ```

The plugin requests no folder access, no command groups, and no network permissions.

## Usage

1. Select a display face on your enclosure or reference part (for example a `0.96"` or `1.3"` OLED module from Reference Parts, or the OLED window on a Smart Home / Sim Rig plate).
2. Choose **Plugins › OLED Mockup › OLED Mockup on Face** (or **OLED Mockup on Face with Bitmap or JSON layout…** to load your own `.xbm`, `.bmp`, or `.json` file).
3. While the screen has focus:
   - `ArrowLeft` / `ArrowRight` (or click): switch between **Smart Home Node**, **Klipper Printer Status**, **Sim Rig Telemetry**, **Rotary Encoder Menu**, and your loaded file.
   - `ArrowUp` / `ArrowDown` + `Enter`: navigate and toggle items in the **Rotary Encoder Menu**.
   - `Space` / `R`: pause or reset.
4. Tune **Brightness**, **Pixel matrix gap**, **OLED glow**, and **Color mode** (White / Ice Blue / Dual-Color 16px Yellow + 48px Cyan / Amber) live via the sliders on the plugin's card in **Preferences › Plugins**.

## Custom JSON layout format

```json
{
  "title": "NODE 04  21.8C",
  "lines": ["HUMIDITY  46%", "POWER    142W"],
  "bars": [{"label": "LOAD", "value": 0.65}]
}
```

## In SolidCraft

![OLED Mockup in SolidCraft](images/in-app.png)

## Previews

| Smart Home Node (Dual-Color) | Klipper Printer Status (Ice Blue) | Sim Rig Telemetry (Dual-Color) |
|---|---|---|
| ![Smart Home Node scene](images/scene-smarthome.png) | ![Klipper Printer Status scene](images/scene-klipper.png) | ![Sim Rig Telemetry scene](images/scene-simrig.png) |

| Rotary Encoder Menu (Amber) | 0.96" OLED Reference Module | Button-Box OLED Window |
|---|---|---|
| ![Rotary Encoder Menu scene](images/scene-menu.png) | ![0.96 inch OLED reference module](images/oled-module-3d.png) | ![Button-box faceplate with OLED window](images/oled-buttonbox-3d.png) |

## Build & Test

```sh
./build.sh
```

`build.sh` runs the unit tests, builds the `screen-plugin` component, checks the package with `solidcraft-cli plugin check`, and packs `oled-mockup.zip`.

## Works well with

- **[Reference Parts](https://workshop.solidcraft.io/plugin/hainlein/reference-parts)** — True-size `0.96"` and `1.3"` OLED modules ready to project live mockups onto.
- **[Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures)** — Build screw or snap-fit electronics enclosures around your display.
- **[Smart Home Mounts](https://workshop.solidcraft.io/plugin/hainlein/smarthome-mounts)** — EU 60 mm wall switch plates with `0.96"` and `1.3"` OLED cutouts.
- **[Sim Rig](https://workshop.solidcraft.io/plugin/hainlein/sim-rig)** — Button-box faceplates with built-in `0.96"` and `1.3"` OLED status windows.

## Feedback

Leave a comment on the [SolidCraft Workshop page](https://workshop.solidcraft.io/plugin/hainlein/oled-mockup) or open an issue on [GitHub Issues](https://github.com/Hainlein4711/solidcraft-oled-mockup/issues). Every comment is read and answered.

## Support

[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B.svg?logo=ko-fi&logoColor=white)](https://ko-fi.com/hainlein) [![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-support-FFDD00.svg?logo=buy-me-a-coffee&logoColor=black)](https://www.buymeacoffee.com/spookyger0)

OLED Mockup is free and open-source (`MIT OR Apache-2.0`).

## Licence

MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).
