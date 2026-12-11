//! Maschine MK2 button identifiers.
//!
//! The 48 buttons are bits 0..=47 of the 7-byte button field in input report
//! 0x01 (the descriptor's 56 bits include a constant status bit, masked off).
//!
//! Every discriminant below is the bit index measured on a physical MK2 with a
//! guided capture (press each labelled button, record the bit that changes).
//! All 48 bits are identified.
//!
//! NOTE (VERIFY): the button LED report (0x82) is indexed by `bit_index()` in
//! `led.rs`. Only the input side was measured; LED order may differ.

use core::convert::TryFrom;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Button {
    // Row of eight buttons above the two displays, left to right
    Display1 = 0,
    Display2 = 1,
    Display3 = 2,
    Display4 = 3,
    Display5 = 4,
    Display6 = 5,
    Display7 = 6,
    Display8 = 7,
    // Top-left section
    Step = 8,
    Control = 9,
    Browse = 10,
    Sampling = 11,
    PageLeft = 12,
    PageRight = 13,
    All = 14,
    Auto = 15,
    // Master section
    Volume = 16,
    Swing = 17,
    Tempo = 18,
    /// Arrow buttons below the big encoder.
    EncoderLeft = 19,
    EncoderRight = 20,
    Enter = 21,
    NoteRepeat = 22,
    /// Pushing the big (main) encoder.
    EncoderPush = 23,
    // Group buttons
    GroupA = 24,
    GroupB = 25,
    GroupC = 26,
    GroupD = 27,
    GroupE = 28,
    GroupF = 29,
    GroupG = 30,
    GroupH = 31,
    // Transport
    Restart = 32,
    StepLeft = 33,
    StepRight = 34,
    Grid = 35,
    Play = 36,
    Rec = 37,
    Erase = 38,
    Shift = 39,
    // Pad-mode column
    Scene = 40,
    Pattern = 41,
    PadMode = 42,
    Navigate = 43,
    Duplicate = 44,
    Select = 45,
    Solo = 46,
    Mute = 47,
}

impl Button {
    /// Bit index (0..47) of this button inside the button field.
    pub fn bit_index(self) -> usize {
        self as usize
    }

    /// Human-readable name for UI / logging.
    pub fn name(self) -> &'static str {
        use Button::*;
        match self {
            Display1 => "DISPLAY1",
            Display2 => "DISPLAY2",
            Display3 => "DISPLAY3",
            Display4 => "DISPLAY4",
            Display5 => "DISPLAY5",
            Display6 => "DISPLAY6",
            Display7 => "DISPLAY7",
            Display8 => "DISPLAY8",
            Step => "STEP",
            Control => "CONTROL",
            Browse => "BROWSE",
            Sampling => "SAMPLING",
            PageLeft => "PAGE<",
            PageRight => "PAGE>",
            All => "ALL",
            Auto => "AUTO",
            Volume => "VOLUME",
            Swing => "SWING",
            Tempo => "TEMPO",
            EncoderLeft => "ENC<",
            EncoderRight => "ENC>",
            Enter => "ENTER",
            NoteRepeat => "NOTE REPEAT",
            EncoderPush => "ENCODER PUSH",
            GroupA => "GROUP A",
            GroupB => "GROUP B",
            GroupC => "GROUP C",
            GroupD => "GROUP D",
            GroupE => "GROUP E",
            GroupF => "GROUP F",
            GroupG => "GROUP G",
            GroupH => "GROUP H",
            Restart => "RESTART",
            StepLeft => "STEP<",
            StepRight => "STEP>",
            Grid => "GRID",
            Play => "PLAY",
            Rec => "REC",
            Erase => "ERASE",
            Shift => "SHIFT",
            Scene => "SCENE",
            Pattern => "PATTERN",
            PadMode => "PAD MODE",
            Navigate => "NAVIGATE",
            Duplicate => "DUPLICATE",
            Select => "SELECT",
            Solo => "SOLO",
            Mute => "MUTE",
        }
    }
}

impl TryFrom<usize> for Button {
    type Error = ();
    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value < super::device::NUM_BUTTONS {
            // Safe: enum is repr(u8) with contiguous discriminants 0..48.
            Ok(unsafe { core::mem::transmute::<u8, Button>(value as u8) })
        } else {
            Err(())
        }
    }
}
