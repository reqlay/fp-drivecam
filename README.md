# fp-drivecam

First-person driving camera dynamics for build `1.0.2.1`.

- Look-ahead and drift slip tracking
- Speed and acceleration FOV for land and water vehicles
- Braking, acceleration, gear-shift, brake-to-stop suspension rebound, cornering roll, side-slope camber leveling, road bump, 360-degree impact, and jump/wave-landing head movement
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

Place `fp_drivecam.dll` in your runner's `mods/` directory, or rename it to `fp_drivecam.asi` for an ASI loader.

`fp-drivecam.ini` is generated beside the DLL on first launch, automatically adds new keys on update, and reloads within 0.5 s when edited.

## Toggle

While in a vehicle in first person, use the in-game camera-cycle prompt (the same control that cycles third-person camera distance) to switch between `1/2` (standard first person) and `2/2` (DriveCam, default); the choice is saved to `drivecam_active` in `fp-drivecam.ini`. Camera movement fades out while aiming or free-looking; planes and helicopters can be toggled separately via `aircraft_enabled` in `fp-drivecam.ini`, and blimps are excluded.

## Build

```sh
cargo build --release
```

Output: `target/release/fp_drivecam.dll`.

## License

MIT. See [LICENSE](LICENSE).
