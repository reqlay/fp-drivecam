# fp-drivecam

First-person driving camera dynamics for build `1.0.2.1`.

- Look-ahead and drift slip tracking
- Speed and acceleration FOV for land and water vehicles
- Head movement under braking, acceleration and gear shifts, with suspension rebound when braking to a stop
- Cornering roll, camber leveling on side slopes, road bumps, impacts from any direction, and jump and wave landings
- Bike horizon leveling, cornering lean, and chassis-scaled motorbike wheelie side-peek
- Quad inward cornering lean and unstrapped suspension head movement
- Watercraft wave horizon leveling, turn look-ahead, and carve lean
- Aircraft (planes and helicopters) G-load seat compression, 3D roll inertia, turn look-ahead, and horizon stabilization
- In-game first-person camera-cycle toggle
- Live-reloaded `fp-drivecam.ini`

## Requirements

- Build `1.0.2.1` (`SizeOfImage = 0x0B06D000`)
- A runner or DLL/ASI mod loader

## Install

Download the latest [`fp_drivecam.dll`](https://github.com/reqlay/fp-drivecam/releases/latest/download/fp_drivecam.dll) (all versions are on the [releases page](https://github.com/reqlay/fp-drivecam/releases)).

Place `fp_drivecam.dll` in your runner's `mods/` directory, or rename it to `fp_drivecam.asi` for an ASI loader.

`fp-drivecam.ini` is created beside the DLL on first launch. Updates add new keys to it automatically, and edits take effect within 0.5 s.

## Toggle

While in a vehicle in first person, use the in-game camera-cycle prompt (the same control that cycles third-person camera distance) to switch between `1/2` (standard first person) and `2/2` (DriveCam, the default). The choice is saved to `drivecam_active` in `fp-drivecam.ini`.

Camera movement fades out while you aim or free-look. `aircraft_enabled` in `fp-drivecam.ini` turns DriveCam on or off for planes and helicopters separately. DriveCam does not apply to blimps.

## Build

```sh
cargo build --release
```

Output: `target/release/fp_drivecam.dll`.

## License

MIT. See [LICENSE](LICENSE).
