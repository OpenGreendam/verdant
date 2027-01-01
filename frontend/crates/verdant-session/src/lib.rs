//! Verdant editor session: everything interactive that is *not* project truth.

mod bindings;
pub mod gesture;
pub mod hit;
pub mod lyric;
pub mod session;
pub mod viewport;

pub use gesture::{
    ControlEffect, ControlGesturePlanner, ControlGuards, ControlPlan, GestureEvent,
    GestureInputError, GesturePhase, NoteEffect, NoteGesturePlanner, NoteGuards, NoteMachine,
    NotePlan,
};
pub use hit::{Hit, hit_test, hit_test_touch, hit_test_with};
pub use lyric::{LyricOutcome, LyricSession, LyricTarget, NEW_LYRIC, TextEditState, parse_lyric_input};
pub use session::{CancelReason, EditorSession, Effect, Gesture, GestureKind, InputEvent, Modifiers, Phase, PointerId, Preview};
pub use viewport::{MusicPoint, Rect, Snap, Viewport};
