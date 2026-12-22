# fp-drivecam

Dynamic first-person driving camera mod for build `1.0.2.1`.

- Look-ahead through turns, crests, dips, and jumps, plus drift slip tracking
- Dynamic FOV from speed, acceleration, and braking
- Head movement from G-forces, gear shifts, road bumps, impacts, and landings
- Vehicle-specific behavior for cars, bikes, quads, watercraft, planes, and helicopters (cornering lean, wheelie peek, slope/wave leveling, and roll inertia)
- First-person camera offset for each vehicle class, up or down and forward or back
- In-game toggle with the camera view cycle button and live-reloaded `fp-drivecam.ini`
- Opt-in native first person and first-person FOV

## Requirements

- Build `1.0.2.1` (`SizeOfImage = 0x0B06D000`)
- A runner or DLL/ASI mod loader

## Install

Download the latest [`fp_drivecam.dll`](https://github.com/reqlay/fp-drivecam/releases/latest/download/fp_drivecam.dll) (all versions are on the [releases page](https://github.com/reqlay/fp-drivecam/releases)).

Drop `fp_drivecam.dll` into your runner's `mods/` folder, or rename it to `fp_drivecam.asi` for an ASI loader.

First launch creates `fp-drivecam.ini` next to the DLL. Updates add new settings automatically, and edits apply in game within a second.

## Toggle

While driving in first person, press the normal camera view cycle button to switch between `1/2` (vanilla first-person view) and `2/2` (drivecam, on by default). It saves your choice to `drivecam_active` in `fp-drivecam.ini`.

Drivecam pauses while you aim or look around, and tones down while your phone is out (`phone_motion_scale`).

## Opt-in features

Two features are off by default. Turn them on in `fp-drivecam.ini`.

### Native first-person view (`first_person_enabled`)

Unlocks the game's own first-person/third-person prompt, next to the camera view cycle prompt.

### First-person FOV (`fov_enabled`)

Sets the first-person field of view on foot (`fov_on_foot_deg`) and in vehicles (`fov_vehicle_deg`), in horizontal degrees at 16:9, up to 150. The game's own view is about 84 on foot and 70 in vehicles, and lower values change nothing. Aiming and zoomed views widen less the further they zoom in, and scopes keep their own view. Drivecam's speed FOV adds on top.

If your runner has its own first-person or FOV setting, use either the runner's or the mod's, not both.

## Build

```sh
cargo build --release
```

Output: `target/release/fp_drivecam.dll`.

## License

MIT. See [LICENSE](LICENSE).
