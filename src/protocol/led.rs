//! LED state and encoding into the three Maschine MK2 output reports.

use super::color::Color;
use super::device::*;

/// Full LED state of the controller. Build it each frame, then `encode()` it
/// into the report buffers that get written to the output endpoint.
#[derive(Debug, Clone)]
pub struct LedState {
    /// Logical pad colors (index 0 = bottom-left pad).
    pub pads: [Color; NUM_PADS],
    /// Group button colors (A..H).
    pub groups: [Color; NUM_GROUPS],
    /// Monochrome button brightness, indexed by `Button::bit_index()`.
    pub buttons: [u8; NUM_BUTTONS],
}

impl Default for LedState {
    fn default() -> Self {
        LedState {
            pads: [Color::BLACK; NUM_PADS],
            groups: [Color::BLACK; NUM_GROUPS],
            buttons: [0; NUM_BUTTONS],
        }
    }
}

/// The three report buffers (report id prefixed) for one LED update.
pub struct LedReports {
    pub pads: Vec<u8>,
    pub groups: Vec<u8>,
    pub buttons: Vec<u8>,
}

impl LedState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Encode into the three output reports.
    pub fn encode(&self) -> LedReports {
        LedReports {
            pads: self.encode_pads(),
            groups: self.encode_groups(),
            buttons: self.encode_buttons(),
        }
    }

    fn encode_pads(&self) -> Vec<u8> {
        let mut buf = vec![0u8; 1 + PAD_LED_DATA_LEN];
        buf[0] = PAD_LED_REPORT_ID;
        // RGB triplets follow immediately after the report id, in report order.
        for logical in 0..NUM_PADS {
            let pos = logical_to_report_pos(logical);
            let off = 1 + pos * 3;
            let c = self.pads[logical];
            buf[off] = c.r;
            buf[off + 1] = c.g;
            buf[off + 2] = c.b;
        }
        buf
    }

    fn encode_groups(&self) -> Vec<u8> {
        let mut buf = vec![0u8; 1 + GROUP_LED_DATA_LEN];
        buf[0] = GROUP_LED_REPORT_ID;
        // Each group button has two RGB LEDs: 6 data bytes per group, A..H in
        // order. Both LEDs get the same color. (CONFIRMED on hardware, including
        // R, G, B byte order within each LED.)
        for g in 0..NUM_GROUPS {
            let c = self.groups[g];
            for led in 0..2 {
                let off = 1 + g * 6 + led * 3;
                buf[off] = c.r;
                buf[off + 1] = c.g;
                buf[off + 2] = c.b;
            }
        }
        // The transport buttons' LEDs live after the groups in this report.
        self.write_button_leds(GROUP_LED_REPORT_ID, &mut buf);
        buf
    }

    fn encode_buttons(&self) -> Vec<u8> {
        let mut buf = vec![0u8; 1 + BUTTON_LED_DATA_LEN];
        buf[0] = BUTTON_LED_REPORT_ID;
        self.write_button_leds(BUTTON_LED_REPORT_ID, &mut buf);
        buf
    }

    /// Copy the brightness of every button whose LED lives in `report_id`.
    fn write_button_leds(&self, report_id: u8, buf: &mut [u8]) {
        for (bit, &level) in self.buttons.iter().enumerate() {
            if let Some((id, byte)) = button_led_slot(bit) {
                if id == report_id {
                    buf[1 + byte] = level;
                }
            }
        }
    }
}

/// Where the monochrome LED for the button at input `bit` lives, as
/// `(report id, data byte)`. LED order differs from input order, so this was
/// measured on a physical MK2 by lighting one LED byte at a time. (CONFIRMED)
/// Group buttons (bits 24..=31) are RGB and use `LedState::groups` instead, and
/// the encoder push (bit 23) has no LED, so both return `None`.
pub fn button_led_slot(bit: usize) -> Option<(u8, usize)> {
    match bit {
        0..=7 => Some((BUTTON_LED_REPORT_ID, bit + 8)), // display buttons
        8..=15 => Some((BUTTON_LED_REPORT_ID, bit - 8)), // top-left section
        16..=22 => Some((BUTTON_LED_REPORT_ID, bit + 8)), // master section
        32..=39 => Some((GROUP_LED_REPORT_ID, bit + 16)), // transport
        40..=47 => Some((BUTTON_LED_REPORT_ID, bit - 24)), // pad-mode column
        _ => None,
    }
}
