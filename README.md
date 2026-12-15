# fp-drivecam

Dynamic first-person driving camera mod for build `1.0.2.1`.

- Look-ahead and drift slip tracking
- Dynamic FOV from speed, acceleration, and braking
- Head movement from G-forces, gear shifts, road bumps, impacts, and landings
- Vehicle-specific behavior for cars, bikes, quads, watercraft, planes, and helicopters (cornering lean, wheelie peek, slope/wave leveling, and roll inertia)
- In-game toggle with the camera view cycle button and live-reloaded `fp-drivecam.ini`

## Requirements

- Build `1.0.2.1` (`SizeOfImage = 0x0B06D000`)
- A runner or DLL/ASI mod loader

## Install

Download the latest [`fp_drivecam.dll`](https://github.com/reqlay/fp-drivecam/releases/latest/download/fp_drivecam.dll) (all versions are on the [releases page](https://github.com/reqlay/fp-drivecam/releases)).

Drop `fp_drivecam.dll` into your runner's `mods/` folder, or rename it to `fp_drivecam.asi` for an ASI loader.

First launch creates `fp-drivecam.ini` next to the DLL. Updates add new settings automatically, and edits apply in game within 0.5 s.

## Toggle

While driving in first person, press the normal camera view cycle button to switch between `1/2` (vanilla first person) and `2/2` (drivecam, on by default). It saves your choice to `drivecam_active` in `fp-drivecam.ini`.

Drivecam pauses while you aim or look around, and tones down while your phone is out (`phone_motion_scale`). Use `aircraft_enabled` in `fp-drivecam.ini` to turn planes and helicopters on or off separately.

## Build

```sh
cargo build --release
```

Output: `target/release/fp_drivecam.dll`.

## License

MIT. See [LICENSE](LICENSE).
