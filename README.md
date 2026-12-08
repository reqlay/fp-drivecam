# fp-drivecam

First-person driving camera dynamics for build `1.0.2.1`.

- Look-ahead and drift slip tracking
- Braking, acceleration, lateral, road bump, and 360-degree impact head movement
- Motorbike and bicycle wheelie/stoppie horizon leveling
- In-game first-person camera-cycle toggle
- Live-reloaded `fp-drivecam.ini`

## Requirements

- Build `1.0.2.1` (`SizeOfImage = 0x0B06D000`)
- A runner or loader that loads `.dll` mods (or `.asi` if renamed) into the title process

## Install

Place `fp_drivecam.dll` in your runner's `mods/` directory, or rename it to `fp_drivecam.asi` for an ASI loader.

`fp-drivecam.ini` is generated beside the DLL on first launch and reloads within 0.5 s when edited.

## Toggle

While in a ground or water vehicle in first person, use the in-game camera-cycle prompt (the same control that cycles third-person camera distance) to switch between `1/2` (standard first-person) and `2/2` (DriveCam, default). Offsets fade out while aiming or free-looking; aircraft are excluded.

## Build

```sh
cargo build --release
```

Output: `target/release/fp_drivecam.dll`.
