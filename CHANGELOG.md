# Changelog

## 0.4.14 — 2027-01-01

### Added
- **Which keys are in the car (`0x147` B4 bits 2:1)**: `decode_keys_in_car` / `KeysInCar`, Python
  `key_1_in_car` / `key_2_in_car`, DBC `Key_1_In_Car` / `Key_2_In_Car`. Tested with two keys, one carried away
  at a time, then both. Only valid with the key on, and a change needs 2 s to settle; see docs/signals.md.
- **Key on (`0x1B3` B0 high nibble)**: `decode_key_on`, Python `key_on`, DBC `Key_Power`. It stays off during a
  remote lock, unlock or start.
- `decode_ignition_with_key` (Python `ignition_with_key`): `decode_ignition_state` also says `ON` for 4 to 17 s
  after a remote or key fob lock / unlock. This one says `STANDBY` then. The old function is unchanged.

### Fixed
- **`0x1B3` B0 bit 6 is not motion**: it is part of the key nibble, so `BcmStatus::vehicle_in_motion` is also true
  standing still with the key on. The field keeps its value. The DBC signal `Vehicle_In_Motion` is replaced by
  `Key_Power`.
- Python `__version__` was still 0.4.7.

## 0.4.13 — 2026-12-25

### Fixed
- **Gateway GPS (`0x15E` mux `16/76/86`) was only right at 51 °N, 5 °E**: the decoder was a straight line
  fitted there. The frame holds whole degrees and a 20-bit fraction in 1e-6 degree: latitude
  `48 + (B1 >> 5)` plus B1 low nibble:B2:B3, longitude `B4` plus B5:B6:B7 high nibble. North of 52 °N the
  old latitude was about 1.1° too high, and west of 5 °E the old longitude 1° too high. Rust
  `decode_gateway_mux`, Python `lat` / `lon` and the DBC are fixed. The frame must now be 8 bytes.
  Frames were seen at 51–52 °N, 4–5 °E only; other hemispheres and latitudes outside 48–55 °N are not decoded.
- **`0x118` B0:B2 and B3:B4 count the distance with the engine off, not on**: over 38 drives they differ by
  1.0 km on average from the kilometres at engine speed 0 and by 5.6 km from those with it running. Use the
  new `decode_hybrid_ev_km` and `decode_trip_ev_km`; `decode_trip_and_dte` returns the same numbers. Python
  `ice_km` / `trip_ice_km` are now `ev_km` / `trip_ev_km`, DBC `ICE_Distance` / `Trip_ICE_Distance` are
  `EV_Distance` / `Trip_EV_Distance`.

### Deprecated / Retracted
- `decode_hybrid_ice_km` and `decode_trip_ice_km`: same values, wrong name.

## 0.4.12 — 2026-12-22

### Fixed
- **Rear tyre pressures were swapped (`0x1B5`)**: the wheels go round the car on the bus: bytes 0:1 FL,
  2:3 FR, 4:5 RR, 6:7 RL (was read as RL, RR). Compared with the cluster's tyre page on 2026-12-22: it
  showed FL 2.6, FR 2.4, RL 2.4, RR 2.1 bar while bytes 4:5 held 2.07 and 6:7 2.40 bar.
  `decode_tire_pressures`, `decode_individual_tire_pressures` and Python `tpms_bar` still return
  [FL, FR, RL, RR], now with the rear values on the right wheels; the DBC signals are fixed too.
  Values recorded with older versions have the rear wheels exchanged.

## 0.4.11 — 2026-12-21

### Fixed
- **Tyre pressures above 2.55 bar (`0x1B5`)**: each wheel is a 16-bit big-endian value, bytes 0:1 FL,
  2:3 FR, 4:5 RL, 6:7 RR, bar = raw * 0.01. Only the low byte was read, so a wheel at 2.56 bar or more
  (`01 00` and up) decoded as 0.0x bar, failed the 0.5…5.0 gate and the last value below 2.56 bar stayed
  in use. Seen on every warm drive and after inflating: capture 2026-09-10 has FR `00 F5` (2.45 bar) then
  `01 01` (2.57 bar), and a month of telemetry froze FR at 2.55 bar and FL at its pre-inflation value
  while the cluster showed the real pressure. `decode_tire_pressures` and
  `decode_individual_tire_pressures`, Python `tpms_bar` and the DBC signals (now 16 bit) are fixed.

### Deprecated / Retracted
- **`decode_tpms_status`** is deprecated and returns `None`: bytes 0, 2, 4, 6 are the pressure high
  bytes, not a sensor status (`1` meant "2.56 bar or more", not "no signal"). Python no longer emits
  `tpms_status`.

## 0.4.10 — 2026-11-18

### Added
- **Powertrain Mode & Ready Indicator (`0x101` B0)**:
  Added `decode_powertrain_mode`, `decode_ev_mode`, `decode_ice_active`, and `decode_ready_indicator` in `hs3-decode`, exposed `ev_mode_101`, `ice_active`, and `ready_indicator` in Python `parse_frame`, and added signals to DBC. Bit 7 is EV drive mode, bit 6 is ICE running, bit 3 is the green cluster READY lamp. Agrees 100% with `0x142` in steady-state driving.
- **Powertrain Active Flag (`0x107` B2 bit 7)**:
  Added `decode_powertrain_active` in `hs3-decode` and exposed `powertrain_active` in Python `parse_frame`. `0xE0` indicates high-voltage contactors closed / vehicle operating state; `0x60` indicates parked/inactive.

### Fixed / Retracted
- **Fixed `0x107` B2 misattribution**: Previously mapped `0xE0` to gear position `"D"`. `0xE0` appears 26,571 times in Park (stationary with ignition on), causing parked cars to report Drive in telemetry. `decode_gear_position` is deprecated and returns `None`; physical rotary gear dial position is decoded via `decode_gear_selector` on `0x101` B3 bits 5:4.
- **Retracted `0x10E` B7 `drive_alt`**: B7 pulses `20 20 20 20 A0` at 2 Hz in a 4:1 cadence at 10 Hz (synchronous with B2 `05 05 05 05 95`). It is a 2 Hz telemetry cadence strobe (`decode_telemetry_cadence_strobe`), not a drive state. `decode_drive_alt` is deprecated and returns `None`.

## 0.4.9 — 2026-11-16

### Added
- **Electronic Stability Control (ESC) / Traction Control Active Flag (`0x106` B2 bit 2)**:
  Added `decode_esc_active` in `hs3-decode`, exposed `esc_active` in Python `parse_frame`,
  and added `ESC_Active` to DBC. Forwarded by Gateway Module (GWM) during wheel slip /
  traction control intervention events (toggles 0 -> 1, e.g. `0x09`/`0x0A` -> `0x0E`).

## 0.4.8 — 2026-11-14

### Added
- **Pre-Collision Assist / Active Braking Flag (`0x105` B3 bit 4)**: Added `decode_pre_collision_active`
  in `hs3-decode`, exposed `pre_collision_active` in Python `parse_frame`, and added `PreCollision_Active`
  to DBC. Forwarded by Gateway Module (GWM) during active collision mitigation / emergency deceleration events.
- **Rust ↔ Python parity test**: `rust/hs3-decode/tests/parity.rs` writes `testdata/parity/vectors.txt`
  (45 decoders × 122 deterministic payloads); `python/tests/test_parity.py` checks `parse_frame`
  against the same file, so the two implementations cannot drift apart silently.

### Fixed
- **Python plausibility gates now match Rust**: `coolant_c` (−40…140 °C), `speed_kmh` (< 260),
  `steer_deg` (±900°), `odometer_km` (50 000…2 000 000), `ice_km` (raw > 0) and `fuel_sender_pct` /
  `fuel_pct` (raw 0 and 1000 = no reading) are left out instead of reporting impossible values.
- **Python `drive_alt`** is `0x10E` B7 == `0xA0`, as Rust `decode_drive_alt`. It was B4 bit 5; that
  bit is now `drive_alt_b4`. Identical on every capture, different only on payloads the car does not send.

## 0.4.7 — 2026-11-08

### Added
- **TPMS Sensor Status & Independent Pressures (`hs3-decode`)**: Added `decode_tpms_status` (`0x1B5` bytes 0, 2, 4, 6) returning `[FL, FR, RL, RR]` sensor status (0=OK, 1=uninitialized / searching / no signal) and `decode_individual_tire_pressures` returning `[Option<f32>; 4]` in bar so single wheel sensor dropouts do not discard remaining valid readings. Also exposed `tpms_status` in Python parser.

### Fixed
- **Outside temperature** is `0x104` B4, °C = raw / 4 (`decode_outside_temp`, Python `outside_c`,
  DBC `Outside_Air_Temp`; candidate). Within ~1 °C of OBD "Outside Temperature" minute by minute
  in all four paired drives (12–23 °C); the first minute after a wake can read warm. Below 0 °C unseen.
  The DBC had this byte as `HeatSoak_Analog`.

### Deprecated
- `decode_ambient_temp` (`0x142` B0 − 64) and Python `ambient_c`: not the outside temperature. The byte
  is exactly `0x4E` (= 14 °C) whenever parked and swings 4–23 within one drive while OBD moves < 2 °C;
  the original match was a single 13 °C morning. DBC signal renamed `Unknown_B0`.

## 0.4.6 — 2026-10-08

### Changed
- **Domain Module Modularization (`hs3-decode`)**: Decomposed monolithic `lib.rs` into domain-focused submodules (`powertrain`, `body`, `cluster`, `chassis`, `gateway`, `vin`) while preserving 100% backwards compatibility by re-exporting all types and decoders from crate root.
- **Python Dispatch Table (`hs3_decode.parser`)**: Replaced the 100-branch linear `if/elif` cascade in `parse_frame` with a dictionary-driven `DISPATCH_MAP` architecture.

### Added
- **Unit Test Coverage (`hs3-decode`)**: Added comprehensive tests for all previously untested Rust decoders (`oil_life`, `gear_selector`, `lamp_mode`, `trip_and_dte`, `remote_start_timer`, `fuel_sender_pct`, `odometer_and_distances`, `vehicle_speed`).
- **Python Test Suite**: Added unit tests in `python/tests/test_parser.py` validating multi-class signal decoding.

## 0.4.5 — 2026-09-26

### Changed
- `0x174` B1:B2 is **not the fuel tank level** (retracts the 0.1 "Fuel Tank Level %" claim). It sits on
  the `1000` sentinel most of the time and only bursts 70–99 % values that jump around within one drive,
  while the cluster's distance to empty fell from 1027 to 198 km across the same captures. The old
  r = 0.9998 came from a near-full tank. Use `decode_dte` (`0x118`) for fuel.
- DBC `Fuel_Level` renamed `Fuel_Sender_Pct` with the warning in its comment.

### Added
- `decode_fuel_sender_pct` (same bytes, honest name); Python key `fuel_sender_pct`.

### Deprecated
- `decode_fuel_level` and Python `fuel_pct`; removal in 0.5.

## 0.4.4 — 2026-09-24

### Added
- `decode_window_positions` / `WindowPositions`: named front-left (driver), front-right, rear-left,
  rear-right window positions on `0x108` B1:B2. Order verified with a labelled test; no longer a candidate.
- Python keys `window_fl_open_pct`, `window_fr_open_pct`, `window_rl_open_pct`, `window_rr_open_pct`.

### Changed
- DBC `Window_1`..`Window_4` renamed `Window_FL`, `Window_FR`, `Window_RL`, `Window_RR`.
- `decode_windows` docs: array order is `[FL, FR, RL, RR]`.

### Deprecated
- Python `window_1_open_pct` … `window_4_open_pct`; removal in 0.5.

## 0.4.3 — 2026-09-23

### Added
- `decode_hv_battery_temp`: traction battery temperature on `0x100` B6, °C = raw × 0.5 − 50
  (r = 0.9975 vs OBD). DBC `HV_Battery_Temp` replaces `Token_SlowCount`; Python `hv_battery_temp_c`.
- `decode_cabin_temp` (**candidate**): cabin temperature on `0x108` B0, °C ≈ raw × 0.5 − 57.
  DBC `Cabin_Temp` replaces `Hybrid_SOC`; Python `cabin_temp_c`.
- `decode_windows` (**candidate**): four window positions on `0x108` B1:B2, 0–100 % open in 25 % steps.
  Physical window per nibble not confirmed. DBC `Window_1`..`Window_4`; Python `window_N_open_pct`.

### Deprecated
- Python `hybrid_soc_pct` on `0x108` (it is not SOC); removal in 0.5.

## 0.4.2 — 2026-09-23

### Added
- `decode_gear_selector` / `GearSelector`: P/R/N/D on `0x101` B3 bits 5:4. DBC `Gear_Selector`, Python `gear_selector`.
- `decode_restraints` / `Restraints`: driver belt, passenger belt and passenger seat occupied on `0x105`
  (B1 bits 6:5, B1 bits 4:3, B2 bits 7:6; 1 = yes, 2 = no, 3 = init). DBC `Driver_Belt`, `Passenger_Belt`,
  `Passenger_Occupied`, `Restraints_Valid`; Python `driver_belt_buckled`, `passenger_belt_buckled`,
  `passenger_seat_occupied`.

### Changed
- `docs/signals.md`: removed stale "not on this tap" rows for gears and oil life.

## 0.4.1 — 2026-09-23

### Added
- `decode_oil_life`: engine oil life remaining % on `0x104` B5 bits 6:0 (the PCM's `EngOilLife_Pc_Actl`,
  re-packed by the gateway). Matches OBD `Oil Life (%)`; DBC `Engine_Oil_Life`, Python `oil_life_pct`.
- `decode_lamp_mode` / `LampMode`: exterior lamp mode on `0x147` B5 bits 7:5 (off, low beam,
  parking (tentative), DRL, DRL with left/right side off while indicating). DBC `Lamp_Mode` with value table.
- Python parser: `lamp_mode` key on `0x147`.

### Changed
- `BcmStatus::headlights_on` (`0x1B3` B1 bit 3) documented as **not** the headlamps; behaviour unchanged.

## 0.4.0 — 2026-09-22

### Added
- DBC & Byte Map: `0x15E` multiplexer `0x30` GNSS DOP precision signals (`Gnss_PDOP`, `Gnss_HDOP`, `Gnss_VDOP` with scale 0.1) and raw distance pulse counter (`Gnss_Distance_Raw`).
- Master Census: documented Gateway GNSS DOP in `docs/bus-census.md`.

### Changed
- DBC: fixed multiplexing declarations on message `0x15E` (`Mux_Index M`, `m1` for clock, `m22` for GPS, `m48` for GNSS DOP).
- Python parser `0x112`: new keys `ctr_112_init`, `ctr_112_b5`, `ctr_112_b7`. The old
  `tcu_motion`, `tcu_motion_analog`, `tcu_tick` keys are kept as deprecated aliases (removal in 0.5).
  The frame is a vehicle counter block; the B4 flag latches ~2-3 min into a drive and is not motion.
- DBC: `TCU_Presence` → `Ambient_Light` (`0x1B3` B5), `TCU_Motion` → `Ctr_112_Init`,
  `TCU_Motion_Analog` → `Ctr_112_B5`; `0x112` transmitter no longer claimed to be the TCU.
- Byte map `0x15E` mux `0x01`: B1 = hour, B4 = day of month, B5 = month (were "clock companion" /
  "clock mux const"), matching `GatewayMux::Clock`.

### Notes
- `0x1B3` frames with B1 bits[7:6] = 0 (`day_night` = None) are the BCM wake/sleep boundary frame;
  B5 reads `00` there. Consumers should not treat that as "dark".

## 0.3.0 — 2026-09-20

### Added
- `BcmStatus::courtesy_flash`: lock/unlock confirmation flash (flasher bulbs active without stalk latch), gated on `!hazards_active`.

### Fixed
- Replaced misclassified `tcu_ack` with `courtesy_flash` on `0x1B3`.

## 0.2.0 — 2026-09-20

### Breaking
- Renamed `BcmStatus::tcu_presence` to `ambient_light` on `0x1B3` B5 (`0x00` dark, `0x01` dawn/dusk, `0x05` daylight).
- Removed `BcmStatus::tcu_ack`.
- `GatewayMux::Clock` now carries `hour`, `minute`, `second`, `day`, `month` (UTC).
- `BcmStatus::turn_signal` now returns `"OFF"`, `"LEFT"`, `"RIGHT"`, or `"HAZARD"` instead of `"OFF"` / `"ON"`.

### Added
- `BcmStatus::turn_left_active`, `turn_right_active`, and `hazards_active` directional signals on `0x1B3`.
- `BcmStatus::day_night` from `0x1B3` B1 bits[7:6] (`"DAY"` / `"NIGHT"`).
- `decode_motor_coil_temp()` for `0x141` B2 (`raw - 40` °C).
