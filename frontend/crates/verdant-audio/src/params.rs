//! Shared parameter descriptors, automation targets, and bounded note/MIDI
//! event encodings shared between in-process DSP and external plugin hosts.

use serde::{Deserialize, Serialize};

/// Fixed source, insert and export rate; hardware adaptation belongs to audio.
pub const SAMPLE_RATE: f64 = 48_000.0;

/// The always-available in-host diagnostic gain processor.
pub const BUILTIN_GAIN_ID: &str = "verdant.builtin.gain";

/// Admitted offline processing rates; live engine rate is negotiated separately.
pub const OFFLINE_SAMPLE_RATES: [u32; 5] = [44_100, 48_000, 88_200, 96_000, 192_000];

pub fn supported_sample_rate(rate: f64) -> bool {
    rate.is_finite() && OFFLINE_SAMPLE_RATES.iter().any(|r| f64::from(*r) == rate)
}

/// Shared parameter description. VST3 uses normalized values; CLAP/AU/builtin
/// use their declared plain range. This type has no device or client dependency.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParamDesc {
    pub id: String,
    pub name: String,
    pub value: f64,
    pub min: f64,
    pub max: f64,
    #[serde(default)]
    pub unit: String,
    #[serde(default)]
    pub step_count: i64,
    /// Native default reported by the host, in this parameter's own units.
    /// Absent when the plugin format or the host does not expose one.
    #[serde(default, rename = "default", skip_serializing_if = "Option::is_none")]
    pub default_value: Option<f64>,
}

/// Prepared native parameter event: `(native_id, sample_offset, native_value)`.
/// Offsets are relative to the beginning of the processing call, not device time.
/// Keep these in caller-owned storage; construction and processing never use IPC.
pub type ParamEvent = (u32, u32, f64);

/// Maximum admitted events in one native processing quantum. Overflow rejects
/// the entire call before any of its audio or events can be published.
pub const MAX_PARAM_EVENTS: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum AutomationError {
    #[error("invalid or non-finite parameter descriptor")]
    InvalidDescriptor,
    #[error("parameter value is non-finite or outside its native bounds")]
    ValueOutOfRange,
    #[error("parameter value does not select a native discrete step")]
    InvalidStep,
    #[error("parameter events exceed the processing quantum capacity")]
    EventCapacity,
    #[error("parameter event is outside the processing call")]
    InvalidOffset,
    #[error("parameter events must be ordered by sample offset")]
    UnsortedEvents,
    #[error("parameter was not admitted for native automation")]
    UnknownParameter,
    #[error("parameter event transport is unavailable")]
    TransportUnavailable,
}

/// A control-thread resolution of one writable, automatable parameter.
/// Native values are normalized for VST3, and plain for CLAP/AUv2/builtin.
/// Recompile after a parameter rescan or loading a different plugin state.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ParamTarget {
    native_id: u32,
    min: f64,
    max: f64,
    default_value: f64,
    step_count: i64,
}

impl ParamTarget {
    pub fn from_desc(native_id: u32, desc: &ParamDesc) -> Result<Self, AutomationError> {
        let target = Self {
            native_id,
            min: desc.min,
            max: desc.max,
            default_value: desc.value,
            step_count: desc.step_count,
        };
        target.validate()?;
        Ok(target)
    }

    pub fn validate(&self) -> Result<(), AutomationError> {
        if !self.min.is_finite()
            || !self.max.is_finite()
            || self.min > self.max
            || !(self.max - self.min).is_finite()
            || !self.default_value.is_finite()
            || !(self.min..=self.max).contains(&self.default_value)
            || self.step_count < 0
        {
            return Err(AutomationError::InvalidDescriptor);
        }
        self.event(0, self.default_value)?;
        Ok(())
    }

    pub fn native_id(&self) -> u32 { self.native_id }
    pub fn min(&self) -> f64 { self.min }
    pub fn max(&self) -> f64 { self.max }
    /// Current native value captured during control-side compilation.
    pub fn default_value(&self) -> f64 { self.default_value }
    pub fn step_count(&self) -> i64 { self.step_count }

    pub fn event(&self, sample_offset: u32, value: f64) -> Result<ParamEvent, AutomationError> {
        if !value.is_finite() || !(self.min..=self.max).contains(&value) {
            return Err(AutomationError::ValueOutOfRange);
        }
        if self.step_count > 0 && self.max > self.min {
            let step = (value - self.min) / (self.max - self.min) * self.step_count as f64;
            let tolerance = 8.0 * f64::EPSILON * step.abs().max(1.0);
            if (step - step.round()).abs() > tolerance {
                return Err(AutomationError::InvalidStep);
            }
        }
        Ok((self.native_id, sample_offset, value))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AutomationParam {
    /// Same persistent string id returned by `get_params`.
    pub id: String,
    pub target: ParamTarget,
}

/// Note events travel in the same per-quantum event list as parameter
/// points: the top bit of the id marks a note, bit 8 marks note-on and the
/// low seven bits are the MIDI key; the value is the velocity (0…1).
pub const NOTE_EVENT: u32 = 1 << 31;
const NOTE_ON: u32 = 1 << 8;

/// A decoded note event.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NoteEvent {
    On { key: u8, velocity: f64 },
    Off { key: u8 },
}

pub fn note_on(key: u8, offset: u32, velocity: f64) -> ParamEvent {
    (NOTE_EVENT | NOTE_ON | (key & 0x7f) as u32, offset, velocity.clamp(0.0, 1.0))
}
pub fn note_off(key: u8, offset: u32) -> ParamEvent {
    (NOTE_EVENT | (key & 0x7f) as u32, offset, 0.0)
}

/// `None` for a parameter event.
pub fn decode_note(id: u32, value: f64) -> Option<NoteEvent> {
    if id & NOTE_EVENT == 0 {
        return None;
    }
    let key = (id & 0x7f) as u8;
    Some(if id & NOTE_ON != 0 {
        NoteEvent::On { key, velocity: value }
    } else {
        NoteEvent::Off { key }
    })
}

/// Bounded channel-expression events for native instruments and effect MIDI learn.
/// The namespace is separate from notes and from stable parameter indices.
pub const MIDI_EVENT: u32 = 1 << 30;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MidiEvent {
    Control { channel: u8, controller: u8, value: f64 },
    PitchBend { channel: u8, value: f64 },
    Pressure { channel: u8, value: f64 },
    PolyPressure { channel: u8, key: u8, value: f64 },
}

pub fn midi_control(channel: u8, controller: u8, offset: u32, value: f64) -> ParamEvent {
    (MIDI_EVENT | ((channel as u32 & 15) << 16) | (controller as u32 & 127), offset, value)
}
pub fn midi_pitch_bend(channel: u8, offset: u32, value: f64) -> ParamEvent {
    (MIDI_EVENT | ((channel as u32 & 15) << 16) | 0x100, offset, value)
}
pub fn midi_pressure(channel: u8, offset: u32, value: f64) -> ParamEvent {
    (MIDI_EVENT | ((channel as u32 & 15) << 16) | 0x200, offset, value)
}
pub fn midi_poly_pressure(channel: u8, key: u8, offset: u32, value: f64) -> ParamEvent {
    (MIDI_EVENT | ((channel as u32 & 15) << 16) | 0x300 | (key as u32 & 127), offset, value)
}
pub fn note_on_channel(channel: u8, key: u8, offset: u32, velocity: f64) -> ParamEvent {
    let (mut id, o, v) = note_on(key, offset, velocity);
    id |= (channel as u32 & 15) << 16;
    (id, o, v)
}
pub fn note_off_channel(channel: u8, key: u8, offset: u32) -> ParamEvent {
    let (mut id, o, v) = note_off(key, offset);
    id |= (channel as u32 & 15) << 16;
    (id, o, v)
}
pub fn valid_note_event(id: u32, value: f64) -> bool {
    id & NOTE_EVENT != 0
        && id & !(NOTE_EVENT | NOTE_ON | 0xf0000 | 127) == 0
        && value.is_finite()
        && (0.0..=1.0).contains(&value)
}
pub fn decode_midi(id: u32, value: f64) -> Option<MidiEvent> {
    if id & MIDI_EVENT == 0 || id & !(MIDI_EVENT | 0xf0000 | 0x37f) != 0 || !value.is_finite() {
        return None;
    }
    let channel = ((id >> 16) & 15) as u8;
    match id & 0x300 {
        0 if (0.0..=1.0).contains(&value) => {
            Some(MidiEvent::Control { channel, controller: (id & 127) as u8, value })
        }
        0x100 if id & 127 == 0 && (-1.0..=1.0).contains(&value) => {
            Some(MidiEvent::PitchBend { channel, value })
        }
        0x200 if id & 127 == 0 && (0.0..=1.0).contains(&value) => {
            Some(MidiEvent::Pressure { channel, value })
        }
        0x300 if (0.0..=1.0).contains(&value) => {
            Some(MidiEvent::PolyPressure { channel, key: (id & 127) as u8, value })
        }
        _ => None,
    }
}

/// Validate the whole call, including events already accumulated in a partial
/// quantum. This bounded pass makes capacity failures atomic with respect to
/// publication. No allocation, sorting, locking or parameter IPC occurs here.
pub fn validate_event_quanta(
    events: &[ParamEvent],
    frames: usize,
    quantum: usize,
    carry_frames: usize,
    carry_events: usize,
) -> Result<(), AutomationError> {
    if quantum == 0 || carry_frames >= quantum || carry_events > MAX_PARAM_EVENTS {
        return Err(AutomationError::InvalidOffset);
    }
    let quanta = frames.saturating_add(carry_frames).div_ceil(quantum).max(1);
    if events.len() > quanta.saturating_mul(MAX_PARAM_EVENTS) {
        return Err(AutomationError::EventCapacity);
    }
    let mut bucket = 0;
    let mut count = carry_events;
    let mut previous = 0;
    for &(.., offset, value) in events {
        let offset = offset as usize;
        if offset >= frames {
            return Err(AutomationError::InvalidOffset);
        }
        if offset < previous {
            return Err(AutomationError::UnsortedEvents);
        }
        if !value.is_finite() {
            return Err(AutomationError::ValueOutOfRange);
        }
        previous = offset;
        let next = (carry_frames + offset) / quantum;
        if next != bucket {
            bucket = next;
            count = 0;
        }
        count += 1;
        if count > MAX_PARAM_EVENTS {
            return Err(AutomationError::EventCapacity);
        }
    }
    Ok(())
}
