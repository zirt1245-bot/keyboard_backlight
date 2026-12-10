# Clevo-RGB

Small tool to change your keyboard backlight color.

## What it does

- Set a solid color (red, green, blue, etc)
- Turn the backlight on or off
- Adjust brightness (Linux: 0-255 or percentages, Windows: 1-4)
- Run rainbow animation
- Run breathing (color fades in and out)
- Sync with OpenRGB via E1.31 or DDP protocols
- Stop any running effects

## Linux (Tuxedo)

Works on Tuxedo computers with the `tuxedo_keyboard` driver.

The program writes directly to `/sys/devices/platform/tuxedo_keyboard/leds/rgb:kbd_backlight/`.

## Windows

Works on Clevo laptops through WMI. You need to run the program as Administrator.

## Device

Tested on **GIGABYTE G6X9KG** only, but should work on other Clevo-based devices that support the `CLEVO_GET` interface.

## Usage

```bash
# Set color by RGB values
keyboard_backlight -c 255 100 50

# Set color by name
keyboard_backlight --color red

# Turn off
keyboard_backlight --off

# Turn on
keyboard_backlight --on

# Brightness (Linux: 0-255 or 0-100%, Windows: 1-4)
keyboard_backlight --brightness 128
keyboard_backlight --brightness 50%

# Rainbow effect
keyboard_backlight --back-rainbow

# Breathing effect
keyboard_backlight --back-breath red

# Stop effects
keyboard_backlight --stop

# Listen for E1.31
keyboard_backlight --e131

# Listen for DDP
keyboard_backlight --ddp
```

## Driver info

This tool talks to your keyboard's firmware. For Linux it uses the `tuxedo_keyboard` driver.
For Windows it uses the `CLEVO_GET` WMI interface.

The Linux driver source is available here:
https://github.com/wessel-novacustom/clevo-keyboard

## OpenRGB Integration

You can sync your keyboard backlight with OpenRGB using either the **DDP** or **E1.31** protocol.

### Option 1: DDP (Recommended)

1. Run `keyboard_backlight --ddp` in listener mode.
2. Open **OpenRGB** and go to **Settings** -> **DDP Devices** (or **Add Device** -> **DDP**).
3. Add a new device with the following parameters:
   - **IP Address:** `127.0.0.1`
   - **Port:** `4048`
   - **LED Count:** `1`
   - **Timeout (ms):** `0`
4. Click **Save** and rescan devices to start controlling your keyboard from OpenRGB.

### Option 2: E1.31

1. Run `keyboard_backlight --e131` in listener mode.
2. Open **OpenRGB** and go to **Settings** -> **E1.31 Devices**.
3. Add a new device with the following parameters:
   - **IP Address:** `127.0.0.1`
   - **Port:** `5568`
   - **Universe:** `1`
   - **Universe Size:** `510 or 512`
   - **Type:** `RGB`
4. Click **Save** and rescan devices to start controlling your keyboard from OpenRGB.

You can enable the SDK server to allow other utilities to connect.

## Build

```bash
cargo build --release
```

The binary will be in `target/release/keyboard_backlight`.
