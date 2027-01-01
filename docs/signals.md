# Signal notes (HS-CAN4 at the factory TCU tap)

Formulas and rates for verified telemetry live in [bus-census.md](bus-census.md) and `rust/hs3-decode`. Remote lock / unlock / start / stop encoding lives in [tcu-remote.md](tcu-remote.md). This page is the **evidence and negative-result** companion: which bits are closed, which names are traps, and what is not on this tap.

DBC comments that say “see docs/signals.md” point here.

---

## Closed on `0x1B3` — do not re-hunt

Door, lamp, and lock bits were isolated with single-action labelled captures (one physical action per log). Do **not** paste HS1 `BodyInfo_3_FD1` (`0x3B3`) names onto this frame.

| Panel / lamp | Byte.bit | Field | Notes |
|---|---|---|---|
| FL ajar | B7 bit 5 | `door_ajar_fl` | labelled door capture |
| FR ajar | B7 bit 4 | `door_ajar_fr` | same |
| RL ajar | B6 bit 0 | `door_ajar_rl` | matches Ford `DrStatRl` bit 48 after on-car confirm |
| RR ajar | B6 bit 1 | `door_ajar_rr` | matches Ford `DrStatRr` bit 49 |
| Trunk | B0 bit 0 | `trunk_ajar` | labelled trunk capture |
| Hood | B7 bit 3 | `hood_ajar` | labelled hood capture |
| Front fog | B7 bit 0 | `front_fog_on` | labelled lights/fogs |
| Rear fog | B0 bit 1 | `rear_fog_on` | only latches with front fog |
| Lighting domain active | B1 bit 3 | `headlights_on` (legacy name) | Not the headlamps — use `0x147` B5 lamp mode below |
| Unlock | B0 bit 2 | `doors_locked` inverted | command **verdict** — see [tcu-remote.md](tcu-remote.md) §7 |
| Turn LEFT | B1 bit 0 latch; B1 bit 1 + B6 bit 6 flash | `turn_left` | stalk latch and bulb flash |
| Turn RIGHT | B7 bit 6 latch; B7 bit 7 + B4 bit 3 flash | `turn_right` | stalk latch and bulb flash |
| Ambient light | B5 | `ambient_light` | `00` dark / `01` dawn / `05` day |
| Courtesy flash | B1 bit 1 + B7 bit 7 (all four flash bits), no latch | `courtesy_flash` | lock/unlock confirmation flash |
| Day / night | B1 bits 7:6 | `day_night` | `1` day, `2` night |

Windows and sunroof: no bits toggle on this tap. Do not invent UI from HS-CAN4.

---

## Engine oil life — `0x104` B5 bits 6:0

| Bits | Meaning |
|---|---|
| B5 6:0 | Engine oil life remaining, % (PCM `EngOilLife_Pc_Actl`, re-packed by the gateway). Cross-checked against OBD. |
| B5 7 | Live/run flag, not part of the value |

Decoder: `decode_oil_life`.

## Exterior lamp mode — `0x147` B5 bits 7:5

| Raw | B5 | Mode |
|---|---|---|
| 0 | `00` | Off |
| 1 | `20` | Low beam |
| 2 | `40` | Parking (tentative) |
| 3 | `60` | DRL, right side off (right indicator active) |
| 4 | `80` | DRL, left side off (left indicator active) |
| 5 | `A0` | DRL |

Decoder: `decode_lamp_mode` → `LampMode`.

## Keys in the car — `0x147` B4 bits 2:1

| B4 | Keys inside |
|---|---|
| `06` | both |
| `04` | key 2 |
| `02` | key 1 |
| `00` | none |

Verified 2027-01-01 on one car with two keys: one was carried 5 m away at a time, then both.

- Only valid with the key on. Otherwise it is an old value: parked captures say `04` with nobody there.
- It changes 0.2 to 2.1 s after the driver's door has closed, and can name only one of two keys for 1.5 s. Wait 2 s before acting on a change.
- The other doors, and a key handed out through a window, were not tried.
- Bit 7 is set during a remote start.
- B0 is `22` with only key 2 inside and `21` with only key 1, but either one with both. Use B4.

Decoder: `decode_keys_in_car` → `KeysInCar`.

## Key on, or only woken — `0x1B3` B0 high nibble

| | `0x10E` B0 | `0x1B3` B0 high nibble | `0x147` countdown |
|---|---|---|---|
| Key on | `17` | `4` | 0 |
| Remote or fob lock / unlock | `17` for 4 to 6 s | `1` | 0 |
| Refused remote command | `17` for 17 s | `1` | 0 |
| Remote start running | `17` | `1` | 900 and down |
| Parked | `03`, B7 = `00` | `1` | 0 |

So `0x10E` alone cannot tell a key-on from a remote command. Checked on 13 key-ons and 28 remote or fob commands and wake-ups.

Decoders: `decode_key_on`, and `decode_ignition_with_key`, which says `STANDBY` for a car that was only woken.

## Temperatures

| Signal | Frame | Formula | Status |
|---|---|---|---|
| HV battery temperature | `0x100` B6 | raw × 0.5 − 50 °C | verified vs OBD |
| Cabin temperature | `0x108` B0 | raw × 0.5 − 57 °C | candidate |

Decoders: `decode_hv_battery_temp`, `decode_cabin_temp`.

## Window positions — `0x108` B1:B2

| Nibble | Window |
|---|---|
| B1 high | Front left (driver) |
| B1 low | Front right (passenger) |
| B2 high | Rear left |
| B2 low | Rear right |

Nibble bits 3:1 = 1 (closed) … 5 (fully open); bit 0 is a separate flag. Decoders: `decode_window_positions` → `WindowPositions`, `decode_windows` → `[Option<u8>; 4]` percent open.

## Gear selector — `0x101` B3 bits 5:4

| Raw | Gear |
|---|---|
| 0 | P |
| 1 | R |
| 2 | N |
| 3 | D |

A P→D turn of the dial passes R and N within ~0.4 s. Decoder: `decode_gear_selector` → `GearSelector`.

## Powertrain mode & ready indicator — `0x101` B0

| Field | Bit | Value | Meaning |
|---|---|---|---|
| EV mode | B0 bit 7 (`0x80`) | 1 | Electric drive mode active |
| ICE running | B0 bit 6 (`0x40`) | 1 | Internal combustion engine active |
| Ready indicator | B0 bit 3 (`0x08`) | 1 | Instrument cluster green READY lamp illuminated |

Decoders: `decode_powertrain_mode` → `PowertrainMode`, `decode_ev_mode` → `Option<bool>`, `decode_ice_active` → `Option<bool>`, `decode_ready_indicator` → `Option<bool>`.
In steady-state driving, EV and ICE modes agree 100% with `0x142` B2 (7,186 EV frames, 4,530 engine frames across all paired captures).

## Powertrain active — `0x107` B2 bit 7

| Raw | State |
|---|---|
| `0x60` (bit 7 = 0) | Powertrain inactive / off |
| `0xE0` (bit 7 = 1) | Powertrain active / HV contactors closed / car ready |

Decoder: `decode_powertrain_active` → `Option<bool>`.
Previously misattributed to gear position ("D"), which caused stationary parked frames with ignition on (`0xE0`) to report "D".

## Seat belts and passenger seat — `0x105`

| Field | Bits | 1 | 2 | 3 |
|---|---|---|---|---|
| Driver belt | B1 6:5 | buckled | unbuckled | init |
| Passenger belt | B1 4:3 | buckled | unbuckled | init |
| Passenger seat occupied | B2 7:6 | occupied | empty | init |

B1 bit 7 = valid (0 briefly after ignition on). Decoder: `decode_restraints` → `Restraints`.

### Pre-collision assist active — `0x105` B3 bit 4

| Raw | State |
|---|---|
| 0 (`0x09` driving / `0x08` parked) | Inactive / normal driving |
| 1 (`0x19`) | Pre-Collision Assist / active braking intervention active |

Decoder: `decode_pre_collision_active` → `Option<bool>`.
Forwarded by Gateway Module (GWM) from active safety / ABS arbitration. Observed 2026-11-14 during autonomous deceleration event.

### Electronic Stability Control (ESC) / Traction Control Active — `0x106` B2 bit 2

| Raw | State |
|---|---|
| 0 (`0x09`/`0x0A` driving / `0x00` parked) | Inactive / normal driving |
| 1 (`0x0E`) | ESC / Traction Control intervention active |

Decoder: `decode_esc_active` → `Option<bool>`.
Forwarded by Gateway Module (GWM). Observed 2026-11-16 during wheel slip event on wet road.

---

## Not on this tap

More TCU logs will not grow these. They live on MS-CAN, HS1, or in the cloud snapshot.

| Want | Where it actually lives |
|---|---|
| HVAC compressor / setpoint | MS-CAN |
| Sunroof | body / MS-CAN |
| Full `BodyInfo_3` | HS1 `0x3B3`; its key-on nibble is also in `0x1B3` B0, see above |

---

## Open / retracted analogs

These are documented so integrators do not publish them as physics.

| Topic | Status |
|---|---|
| `0x107` B2 as gear position | **Retracted / Reclassified.** `0xE0` appears 26,571 times in Park (stationary with ignition on). Bit 7 indicates powertrain active (`decode_powertrain_active`), not gear position. Physical gear selector dial is on `0x101` B3 bits 5:4 (`decode_gear_selector`). `decode_gear_position` is deprecated and returns `None`. |
| `0x10E` B7 as drive_alt / drive active | **Retracted.** Pulses `20 20 20 20 A0` at 2 Hz in a 4:1 cadence at 10 Hz (synchronous with B2 `05 05 05 05 95`). It is a telemetry cadence strobe (`decode_telemetry_cadence_strobe`), not a driving state. `decode_drive_alt` is deprecated and returns `None`. |
| `0x10C` B6 as motor / inverter temp | **Retracted.** Uncorrelated with OBD motor coil or cabin temperature. `decode_motor_temp` returns `None`. |
| `0x174` B3 bit 7 as low-fuel lamp | **Not the lamp.** Anti-slosh / gauge-commit strobe at low speed. Cluster lamp is unmapped on this tap. |
| `0x174` B4–B7 | Open: B6:B7 monotonic counter; tracks neither distance nor fuel. Unknown. |
| `0x141` MAP | Old B1:B2 MAP naming is suspect; B1 rolls 0–255. Do not swap names without a new labelled fit. |
| `0x110` as motor RPM / steering chart | High-rate 16-bit; do not treat raw as a dash angle. |

---

## Publishing rule

A toggling bit is not a signal name. A Ford DBC name from another bus is not evidence. Do not add a decoder field until a labelled capture or paired OBD fit supports it. Command success is `0x1B3` byte0 bit2, not sound.
