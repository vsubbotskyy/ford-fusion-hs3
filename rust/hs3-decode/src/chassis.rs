use crate::math::round_f32;

/// 0x101 Byte 4 Bit 7 (Driver Brake Pedal Switch: true = pressed, false = released)
pub fn decode_brake_pressed(data: &[u8]) -> Option<bool> {
    if data.len() < 5 { return None; }
    Some((data[4] & 0x80) != 0)
}

/// 0x106 Bytes 0-1 (Driver Brake Pedal Demand / Travel: 10-bit Big-Endian, 0 to 1023)
/// - Byte 0 Bits 1:0 = High bits 9:8
/// - Byte 1 = Low bits 7:0
/// - When uninitialized / sleeping: Byte 0 is 0x9F and Byte 1 is 0xFF (ignored)
///
/// Scaled as percentage (0.0% to 100.0%): raw / 10.23
pub fn decode_brake_pedal_pct(data: &[u8]) -> Option<f32> {
    if data.len() < 2 { return None; }
    let b0 = data[0];
    let b1 = data[1];
    if b0 == 0x9F && b1 == 0xFF {
        return None;
    }
    let raw = (((b0 & 0x03) as u16) << 8) | (b1 as u16);
    let pct = ((raw as f32) / 10.23).min(100.0);
    Some(round_f32(pct * 10.0) / 10.0)
}

/// 0x106 Byte 2 Bit 2: Electronic Stability Control (ESC) / Traction Control active intervention flag.
/// Toggles 0 -> 1 (0x09/0x0A -> 0x0E) during wheel slip / traction control intervention (observed 2026-11-16).
pub fn decode_esc_active(data: &[u8]) -> Option<bool> {
    if data.len() < 3 {
        return None;
    }
    Some((data[2] & 0x04) != 0)
}

/// 0x106 Bytes 4-5 (longitudinal acceleration, Ford 10-bit)
/// raw = ((B4 & 0x03) << 8) | B5; m/s² = raw * 0.035 - 17.9
/// Live frames have B4 bits7-2 = 0x3E (B4=F9/FA/FB). B4=0x03 is sleep/sentinel companion.
pub fn decode_longitudinal_accel(data: &[u8]) -> Option<f32> {
    if data.len() < 6 { return None; }
    let b4 = data[4];
    if (b4 >> 2) != 0x3E {
        return None;
    }
    let raw = (((b4 & 0x03) as u16) << 8) | (data[5] as u16);
    if raw >= 1020 {
        return None;
    }
    let ms2 = (raw as f32) * 0.035 - 17.9;
    Some(round_f32(ms2 * 100.0) / 100.0)
}

/// 0x106 Bytes 6-7 (12-bit analog). B6 high nibble D=live / 0=sleep (B6=0x0F iff B4=0x03).
/// raw = ((B6 & 0x0F) << 8) | B7. 0xFFE is the rest/uninit sentinel.
pub fn decode_106_raw12(data: &[u8]) -> Option<u16> {
    if data.len() < 8 { return None; }
    if data[6] == 0x0F {
        return None;
    }
    let raw = (((data[6] & 0x0F) as u16) << 8) | (data[7] as u16);
    if raw == 0xFFE {
        return None;
    }
    Some(raw)
}

/// 0x175 Bytes 3-4 (Steering Wheel Angle: (raw - 8192) * 0.1 deg)
pub fn decode_steering_angle(data: &[u8]) -> Option<f32> {
    if data.len() < 5 { return None; }
    let raw16 = ((data[3] as u16) << 8) | (data[4] as u16);
    let angle = ((raw16 as f32) - 8192.0) * 0.1;
    if (-900.0..=900.0).contains(&angle) {
        Some(angle)
    } else {
        None
    }
}

/// 0x1B5 tyre pressure of one wheel from its 16-bit big-endian pair, in bar (raw * 0.01).
/// `None` outside 0.5..5.0 bar (sensor not learnt or no reading).
fn tire_bar(hi: u8, lo: u8) -> Option<f32> {
    let p = f32::from(u16::from_be_bytes([hi, lo])) * 0.01;
    if (0.5..5.0).contains(&p) { Some(p) } else { None }
}

/// 0x1B5 tyre pressures, 16-bit big-endian, bar = raw * 0.01. On the bus the wheels go round the
/// car: bytes 0:1 FL, 2:3 FR, 4:5 RR, 6:7 RL.
/// `None` unless all four are in 0.5..5.0 bar.
/// Returns: [FL, FR, RL, RR]
pub fn decode_tire_pressures(data: &[u8]) -> Option<[f32; 4]> {
    let [fl, fr, rl, rr] = decode_individual_tire_pressures(data)?;
    Some([fl?, fr?, rl?, rr?])
}

/// Deprecated: 0x1B5 bytes 0, 2, 4, 6 are not a sensor status. They are the high bytes of the
/// 16-bit pressures (`01` = 2.56 bar and up), see `decode_individual_tire_pressures`. Returns `None`.
#[deprecated(since = "0.4.11", note = "0x1B5 bytes 0, 2, 4, 6 are the pressure high bytes; use decode_individual_tire_pressures")]
pub fn decode_tpms_status(_data: &[u8]) -> Option<[u8; 4]> {
    None
}

/// 0x1B5 tyre pressures per wheel, 16-bit big-endian, bar = raw * 0.01. On the bus the wheels go
/// round the car: bytes 0:1 FL, 2:3 FR, 4:5 RR, 6:7 RL.
/// `None` for a wheel outside 0.5..5.0 bar so one missing sensor does not drop the others.
/// Returns: [FL, FR, RL, RR]
pub fn decode_individual_tire_pressures(data: &[u8]) -> Option<[Option<f32>; 4]> {
    if data.len() < 8 { return None; }
    Some([
        tire_bar(data[0], data[1]),
        tire_bar(data[2], data[3]),
        tire_bar(data[6], data[7]),
        tire_bar(data[4], data[5]),
    ])
}


