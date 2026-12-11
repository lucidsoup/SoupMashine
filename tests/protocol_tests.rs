use soupmashine::protocol::device::{self, NUM_PADS};
use soupmashine::protocol::{Button, Color, Framebuffer, InputEvent, InputParser, LedState};

#[test]
fn pad_report_decodes_press_with_velocity() {
    let mut parser = InputParser::new();
    // Pad at report position 0 (physical pad 13 => logical 12), pressure 800.
    let pos: u16 = 0;
    let pressure: u16 = 800;
    let low = (pressure & 0xFF) as u8;
    let high = ((pos << 4) | ((pressure >> 8) & 0x0F)) as u8;
    let report = [device::INPUT_REPORT_PADS, low, high];

    let events = parser.parse(&report);
    assert_eq!(events.len(), 1);
    match events[0] {
        InputEvent::PadPressed { pad, velocity } => {
            assert_eq!(pad as usize, device::report_pos_to_logical(0));
            assert!((velocity - 800.0 / 1024.0).abs() < 1e-4);
        }
        other => panic!("expected PadPressed, got {other:?}"),
    }
}

#[test]
fn pad_below_threshold_is_not_a_press() {
    let mut parser = InputParser::new();
    let pressure: u16 = 10; // below PAD_THRESHOLD (200)
    let report = [
        device::INPUT_REPORT_PADS,
        (pressure & 0xFF) as u8,
        ((pressure >> 8) & 0x0F) as u8,
    ];
    let events = parser.parse(&report);
    assert!(events
        .iter()
        .all(|e| !matches!(e, InputEvent::PadPressed { .. })));
}

#[test]
fn button_report_decodes_edges() {
    let mut parser = InputParser::new();
    let idx = Button::Play.bit_index();
    let mut report = [0u8; device::INPUT_REPORT_BUTTONS_LEN];
    report[0] = device::INPUT_REPORT_BUTTONS;
    report[1 + idx / 8] = 1 << (idx % 8);

    let events = parser.parse(&report);
    assert!(events.contains(&InputEvent::Button {
        button: Button::Play,
        pressed: true,
    }));

    // Releasing it (all zero) yields the release edge.
    let mut release = [0u8; device::INPUT_REPORT_BUTTONS_LEN];
    release[0] = device::INPUT_REPORT_BUTTONS;
    let events = parser.parse(&release);
    assert!(events.contains(&InputEvent::Button {
        button: Button::Play,
        pressed: false,
    }));
}

/// Builds a full 25-byte report 0x01 with the given main encoder nibble and
/// display encoder values, laid out per the MK2's HID report descriptor.
fn button_report(main: u8, encoders: [u16; 8]) -> [u8; device::INPUT_REPORT_BUTTONS_LEN] {
    let mut report = [0u8; device::INPUT_REPORT_BUTTONS_LEN];
    report[0] = device::INPUT_REPORT_BUTTONS;
    report[device::MAIN_ENCODER_OFFSET] = main;
    for (i, value) in encoders.iter().enumerate() {
        let off = device::ENCODER_OFFSET + i * 2;
        report[off..off + 2].copy_from_slice(&value.to_le_bytes());
    }
    report
}

#[test]
fn input_report_layout_matches_hid_descriptor() {
    // 1 id + 7 button bytes + 1 encoder-nibble byte + 8 x u16 = 25.
    assert_eq!(device::INPUT_REPORT_BUTTONS_LEN, 25);
    assert_eq!(device::MAIN_ENCODER_OFFSET, 8);
    assert_eq!(device::ENCODER_OFFSET, 9);
    assert_eq!(device::INPUT_REPORT_PADS_LEN, 65);
    assert_eq!(device::DISPLAY_REPORT_LEN, 9 + device::DISPLAY_CHUNK_BYTES);
}

#[test]
fn main_encoder_delta_wraps() {
    let mut parser = InputParser::new();
    // Prime state.
    parser.parse(&button_report(0x0F, [0; 8]));
    // Wrap from 0x0F to 0x00 should read as +1.
    let events = parser.parse(&button_report(0x00, [0; 8]));
    assert!(events.contains(&InputEvent::Encoder { index: 0, delta: 1 }));
}

#[test]
fn display_encoder_wraps_at_1000() {
    let step = device::ENCODER_COUNTS_PER_STEP as u16;
    let mut parser = InputParser::new();
    let mut values = [500u16; 8];
    values[2] = 1000 - step / 2;
    parser.parse(&button_report(0, values));

    // Crossing 999 -> 0 by one step's worth of counts is +1, not about -1000.
    values[2] = step / 2;
    let events = parser.parse(&button_report(0, values));
    assert_eq!(events, vec![InputEvent::Encoder { index: 3, delta: 1 }]);

    // Back across the wrap by two steps' worth is -2.
    values[2] = 1000 - step - step / 2;
    let events = parser.parse(&button_report(0, values));
    assert_eq!(
        events,
        vec![InputEvent::Encoder {
            index: 3,
            delta: -2
        }]
    );
}

#[test]
fn display_encoder_accumulates_partial_steps() {
    let step = device::ENCODER_COUNTS_PER_STEP as u16;
    let mut parser = InputParser::new();
    let mut values = [0u16; 8];
    parser.parse(&button_report(0, values));

    // Less than a step emits nothing...
    values[0] = step - 1;
    assert!(parser.parse(&button_report(0, values)).is_empty());
    // ...but the remainder is kept, so one more count completes the step.
    values[0] = step;
    assert_eq!(
        parser.parse(&button_report(0, values)),
        vec![InputEvent::Encoder { index: 1, delta: 1 }]
    );

    // A large jump in one report (the hardware sends 80+ counts) is several steps.
    values[0] = step + 8 * step;
    assert_eq!(
        parser.parse(&button_report(0, values)),
        vec![InputEvent::Encoder { index: 1, delta: 8 }]
    );
}

#[test]
fn status_bit_48_is_not_a_button() {
    // The hardware holds bit 48 high from the very first report. It must not
    // produce a phantom press, and must not disturb the encoders.
    let mut parser = InputParser::new();
    let mut report = button_report(0, [0; 8]);
    report[7] = 0x01;
    assert!(parser.parse(&report).is_empty());
    assert!(parser.parse(&report).is_empty());
}

#[test]
fn pad_led_report_has_correct_layout() {
    let mut leds = LedState::new();
    let logical = 12usize;
    leds.pads[logical] = Color::RED;
    let reports = leds.encode();

    assert_eq!(reports.pads[0], device::PAD_LED_REPORT_ID);
    assert_eq!(reports.pads.len(), 1 + device::PAD_LED_DATA_LEN);

    let pos = device::logical_to_report_pos(logical);
    let off = 1 + pos * 3;
    assert_eq!(reports.pads[off], 255);
    assert_eq!(reports.pads[off + 1], 0);
    assert_eq!(reports.pads[off + 2], 0);
}

#[test]
fn pad_logical_mapping_is_a_bijection() {
    let mut seen = [false; NUM_PADS];
    for pos in 0..NUM_PADS {
        let logical = device::report_pos_to_logical(pos);
        assert!(!seen[logical], "logical pad {logical} mapped twice");
        seen[logical] = true;
        assert_eq!(device::logical_to_report_pos(logical), pos);
    }
    assert!(seen.iter().all(|&s| s));
}

#[test]
fn display_encodes_eight_chunks() {
    let mut fb = Framebuffer::new();
    fb.set_pixel(0, 0, true);
    fb.set_pixel(5, 9, true); // page 1

    let chunks = fb.encode_chunks(1);
    assert_eq!(chunks.len(), device::DISPLAY_CHUNKS);
    for chunk in &chunks {
        assert_eq!(chunk.len(), 9 + device::DISPLAY_CHUNK_BYTES);
        assert_eq!(chunk[0], 0xE0 | 1);
    }
    // Pixel (0,0) -> page 0, column 0, bit 0.
    assert_eq!(chunks[0][9] & 1, 1);
    // Pixel (5,9) -> page 1, column 5, bit 1.
    assert_eq!(chunks[1][9 + 5] & (1 << 1), 1 << 1);
}

#[test]
fn framebuffer_text_sets_pixels() {
    let mut fb = Framebuffer::new();
    fb.draw_text("A1", 0, 0, 1);
    // The glyph 'A' has a set pixel somewhere in its top-left 5x7 box.
    let any = (0..7).any(|y| (0..5).any(|x| fb.get_pixel(x, y)));
    assert!(any, "expected text rendering to set some pixels");
}

#[test]
fn button_bits_match_hardware_capture() {
    // Bit positions measured on a physical MK2 with a guided capture.
    assert_eq!(Button::Display1.bit_index(), 0);
    assert_eq!(Button::Control.bit_index(), 9);
    assert_eq!(Button::Enter.bit_index(), 21);
    assert_eq!(Button::GroupA.bit_index(), 24);
    assert_eq!(Button::Play.bit_index(), 36);
    assert_eq!(Button::Shift.bit_index(), 39);
    assert_eq!(Button::Mute.bit_index(), 47);
    for bit in 0..device::NUM_BUTTONS {
        let button = Button::try_from(bit).expect("every bit 0..48 is a button");
        assert_eq!(button.bit_index(), bit);
    }
}

#[test]
fn button_leds_land_in_measured_slots() {
    let mut leds = LedState::new();
    leds.buttons[Button::Play.bit_index()] = 127; // transport -> report 0x81
    leds.buttons[Button::Display1.bit_index()] = 100; // display row -> 0x82 byte 8
    leds.buttons[Button::Mute.bit_index()] = 90; // pad-mode column -> 0x82 byte 23
    leds.buttons[Button::EncoderPush.bit_index()] = 127; // no LED: must go nowhere
    let reports = leds.encode();

    assert_eq!(reports.groups[1 + 52], 127);
    assert_eq!(reports.buttons[1 + 8], 100);
    assert_eq!(reports.buttons[1 + 23], 90);
    // Only those three bytes are lit across both reports.
    let lit = reports.groups[1..]
        .iter()
        .chain(&reports.buttons[1..])
        .filter(|&&b| b != 0)
        .count();
    assert_eq!(lit, 3);
}

#[test]
fn group_color_fills_both_leds() {
    let mut leds = LedState::new();
    leds.groups[2] = Color::RED; // group C
    let reports = leds.encode();
    let base = 1 + 2 * 6;
    assert_eq!(&reports.groups[base..base + 6], &[255, 0, 0, 255, 0, 0]);
    assert!(reports.groups[1..base].iter().all(|&b| b == 0));
}
