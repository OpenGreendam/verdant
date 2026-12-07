//! Compile-time-exhaustive gesture state machines for piano-roll notes and
//! continuous controls. Pure std Rust with zero GPUI or JSON dependencies.

use std::fmt;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GesturePhase {
    #[default]
    Idle,
    Armed,
    Dragging,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GestureEvent {
    Down,
    Move,
    Up,
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteMachine {
    Move,
    Duplicate,
    Resize,
    Marquee,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NoteGuards {
    pub hit_background: bool,
    pub hit_selected_note: bool,
    pub hit_unselected_note: bool,
    pub hit_note_body: bool,
    pub hit_resize_handle: bool,
    pub toggle_modifier: bool,
    pub extend_modifier: bool,
    pub duplicate_modifier: bool,
    pub pointer_threshold_crossed: bool,
    pub base_revision_matches: bool,
    pub base_revision_matches_and_delta_nonzero: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteEffect {
    SelectOnly,
    Toggle,
    Extend,
    SelectIfUnselected,
    BeginMove,
    BeginDuplicate,
    BeginResize,
    BeginMarquee,
    UpdateMove,
    UpdateResize,
    UpdateMarquee,
    CommitMove,
    CommitDuplicate,
    CommitResize,
    CommitMarquee,
    ClickSelection,
    Conflict,
    Clear,
    Capture,
    Release,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotePlan {
    pub next_phase: GesturePhase,
    pub consumed: bool,
    pub effects: Vec<NoteEffect>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ControlGuards {
    pub hit_control: bool,
    pub threshold_crossed: bool,
    pub reset_modifier: bool,
    pub double_click: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlEffect {
    Select,
    Reset,
    Begin,
    Preview,
    Commit,
    Discard,
    Capture,
    Release,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ControlPlan {
    pub next_phase: GesturePhase,
    pub consumed: bool,
    pub effects: Vec<ControlEffect>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GestureInputError(pub String);

impl fmt::Display for GestureInputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for GestureInputError {}

/// Exhaustive state machine planner for piano-roll note interactions
/// (move, duplicate, resize, marquee).
pub struct NoteGesturePlanner;

impl NoteGesturePlanner {
    pub fn plan(
        machine: NoteMachine,
        phase: GesturePhase,
        event: GestureEvent,
        guards: &NoteGuards,
    ) -> NotePlan {
        let handled = |next_phase: GesturePhase, effects: Vec<NoteEffect>| NotePlan {
            next_phase,
            consumed: true,
            effects,
        };
        let finish = |effect: NoteEffect| {
            handled(
                GesturePhase::Idle,
                vec![effect, NoteEffect::Clear, NoteEffect::Release],
            )
        };

        match (phase, event) {
            (GesturePhase::Idle, GestureEvent::Down) => match machine {
                NoteMachine::Marquee if guards.hit_background => {
                    handled(GesturePhase::Armed, vec![NoteEffect::BeginMarquee, NoteEffect::Capture])
                }
                NoteMachine::Resize if guards.hit_resize_handle => handled(
                    GesturePhase::Armed,
                    vec![
                        NoteEffect::SelectIfUnselected,
                        NoteEffect::BeginResize,
                        NoteEffect::Capture,
                    ],
                ),
                NoteMachine::Move if !guards.duplicate_modifier => {
                    if guards.hit_selected_note && guards.toggle_modifier {
                        handled(GesturePhase::Idle, vec![NoteEffect::Toggle])
                    } else if guards.hit_note_body && guards.toggle_modifier {
                        handled(
                            GesturePhase::Armed,
                            vec![NoteEffect::Toggle, NoteEffect::BeginMove, NoteEffect::Capture],
                        )
                    } else if guards.hit_note_body && guards.extend_modifier {
                        handled(
                            GesturePhase::Armed,
                            vec![NoteEffect::Extend, NoteEffect::BeginMove, NoteEffect::Capture],
                        )
                    } else if guards.hit_selected_note {
                        handled(
                            GesturePhase::Armed,
                            vec![NoteEffect::BeginMove, NoteEffect::Capture],
                        )
                    } else if guards.hit_unselected_note {
                        handled(
                            GesturePhase::Armed,
                            vec![
                                NoteEffect::SelectOnly,
                                NoteEffect::BeginMove,
                                NoteEffect::Capture,
                            ],
                        )
                    } else {
                        NotePlan { next_phase: phase, consumed: false, effects: Vec::new() }
                    }
                }
                NoteMachine::Duplicate if guards.duplicate_modifier => {
                    // Duplicate prioritizes unselected hits; Move prioritizes selected hits.
                    if guards.hit_unselected_note && guards.toggle_modifier {
                        handled(
                            GesturePhase::Armed,
                            vec![
                                NoteEffect::Toggle,
                                NoteEffect::BeginDuplicate,
                                NoteEffect::Capture,
                            ],
                        )
                    } else if guards.hit_selected_note && guards.toggle_modifier {
                        handled(GesturePhase::Idle, vec![NoteEffect::Toggle])
                    } else if guards.hit_note_body && guards.extend_modifier {
                        handled(
                            GesturePhase::Armed,
                            vec![
                                NoteEffect::Extend,
                                NoteEffect::BeginDuplicate,
                                NoteEffect::Capture,
                            ],
                        )
                    } else if guards.hit_unselected_note {
                        handled(
                            GesturePhase::Armed,
                            vec![
                                NoteEffect::SelectOnly,
                                NoteEffect::BeginDuplicate,
                                NoteEffect::Capture,
                            ],
                        )
                    } else if guards.hit_selected_note {
                        handled(
                            GesturePhase::Armed,
                            vec![NoteEffect::BeginDuplicate, NoteEffect::Capture],
                        )
                    } else {
                        NotePlan { next_phase: phase, consumed: false, effects: Vec::new() }
                    }
                }
                _ => NotePlan { next_phase: phase, consumed: false, effects: Vec::new() },
            },
            (GesturePhase::Dragging, GestureEvent::Move) => handled(
                GesturePhase::Dragging,
                vec![match machine {
                    NoteMachine::Marquee => NoteEffect::UpdateMarquee,
                    NoteMachine::Resize => NoteEffect::UpdateResize,
                    NoteMachine::Move | NoteMachine::Duplicate => NoteEffect::UpdateMove,
                }],
            ),
            (GesturePhase::Armed, GestureEvent::Move) if guards.pointer_threshold_crossed => {
                handled(
                    GesturePhase::Dragging,
                    vec![match machine {
                        NoteMachine::Marquee => NoteEffect::UpdateMarquee,
                        NoteMachine::Resize => NoteEffect::UpdateResize,
                        NoteMachine::Move | NoteMachine::Duplicate => NoteEffect::UpdateMove,
                    }],
                )
            }
            (GesturePhase::Dragging, GestureEvent::Up) => match machine {
                NoteMachine::Marquee if guards.base_revision_matches => {
                    finish(NoteEffect::CommitMarquee)
                }
                NoteMachine::Move if guards.base_revision_matches_and_delta_nonzero => {
                    finish(NoteEffect::CommitMove)
                }
                NoteMachine::Resize if guards.base_revision_matches_and_delta_nonzero => {
                    finish(NoteEffect::CommitResize)
                }
                NoteMachine::Duplicate if guards.base_revision_matches_and_delta_nonzero => {
                    finish(NoteEffect::CommitDuplicate)
                }
                _ => finish(NoteEffect::Conflict),
            },
            (GesturePhase::Armed, GestureEvent::Up) if machine != NoteMachine::Resize => {
                finish(NoteEffect::ClickSelection)
            }
            (GesturePhase::Armed, GestureEvent::Up)
            | (GesturePhase::Armed | GesturePhase::Dragging, GestureEvent::Cancel) => {
                handled(GesturePhase::Idle, vec![NoteEffect::Clear, NoteEffect::Release])
            }
            (GesturePhase::Idle, GestureEvent::Move | GestureEvent::Up | GestureEvent::Cancel) => {
                NotePlan { next_phase: GesturePhase::Idle, consumed: false, effects: Vec::new() }
            }
            (GesturePhase::Armed, GestureEvent::Move | GestureEvent::Down)
            | (GesturePhase::Dragging, GestureEvent::Down) => NotePlan {
                next_phase: phase,
                consumed: true,
                effects: Vec::new(),
            },
        }
    }
}

/// Exhaustive state machine planner for continuous controls (knobs, faders,
/// scrollbars, curve handles).
pub struct ControlGesturePlanner;

impl ControlGesturePlanner {
    pub fn plan(
        phase: GesturePhase,
        event: GestureEvent,
        guards: ControlGuards,
    ) -> ControlPlan {
        match (phase, event) {
            (GesturePhase::Idle, GestureEvent::Down) => {
                if !guards.hit_control {
                    ControlPlan {
                        next_phase: GesturePhase::Idle,
                        consumed: false,
                        effects: Vec::new(),
                    }
                } else if guards.double_click || guards.reset_modifier {
                    ControlPlan {
                        next_phase: GesturePhase::Idle,
                        consumed: true,
                        effects: vec![ControlEffect::Select, ControlEffect::Reset],
                    }
                } else {
                    ControlPlan {
                        next_phase: GesturePhase::Armed,
                        consumed: true,
                        effects: vec![
                            ControlEffect::Select,
                            ControlEffect::Begin,
                            ControlEffect::Capture,
                        ],
                    }
                }
            }
            (GesturePhase::Armed, GestureEvent::Move) => {
                if !guards.threshold_crossed {
                    ControlPlan {
                        next_phase: GesturePhase::Armed,
                        consumed: true,
                        effects: Vec::new(),
                    }
                } else {
                    ControlPlan {
                        next_phase: GesturePhase::Dragging,
                        consumed: true,
                        effects: vec![ControlEffect::Preview],
                    }
                }
            }
            (GesturePhase::Dragging, GestureEvent::Move) => ControlPlan {
                next_phase: GesturePhase::Dragging,
                consumed: true,
                effects: vec![ControlEffect::Preview],
            },
            (GesturePhase::Dragging, GestureEvent::Up) => ControlPlan {
                next_phase: GesturePhase::Idle,
                consumed: true,
                effects: vec![ControlEffect::Commit, ControlEffect::Release],
            },
            (GesturePhase::Armed, GestureEvent::Up)
            | (GesturePhase::Armed | GesturePhase::Dragging, GestureEvent::Cancel) => ControlPlan {
                next_phase: GesturePhase::Idle,
                consumed: true,
                effects: vec![ControlEffect::Discard, ControlEffect::Release],
            },
            (GesturePhase::Idle, GestureEvent::Move | GestureEvent::Up | GestureEvent::Cancel)
            | (GesturePhase::Armed | GesturePhase::Dragging, GestureEvent::Down) => ControlPlan {
                next_phase: phase,
                consumed: false,
                effects: Vec::new(),
            },
        }
    }

    /// Maps a drag delta over `travel` pixels into `[0.0, 1.0]`; `fine` divides
    /// the drag rate by ten.
    pub fn drag_normalized(
        start: f64,
        delta: f64,
        travel: f64,
        fine: bool,
    ) -> Result<f64, GestureInputError> {
        if !start.is_finite() || !delta.is_finite() || !travel.is_finite() {
            return Err(GestureInputError(
                "drag_normalized requires finite input coordinates".into(),
            ));
        }
        let span = if travel > 1.0 { travel } else { 1.0 };
        let rate = if fine { 0.1 } else { 1.0 };
        Ok((start + (delta / span) * rate).clamp(0.0, 1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_planner_transitions_and_finite_drag_mapping() {
        let miss = ControlGesturePlanner::plan(
            GesturePhase::Idle,
            GestureEvent::Down,
            ControlGuards::default(),
        );
        assert!(!miss.consumed && miss.effects.is_empty());

        let down = ControlGesturePlanner::plan(
            GesturePhase::Idle,
            GestureEvent::Down,
            ControlGuards { hit_control: true, ..Default::default() },
        );
        assert!(down.consumed);
        assert_eq!(down.next_phase, GesturePhase::Armed);
        assert_eq!(
            down.effects,
            [ControlEffect::Select, ControlEffect::Begin, ControlEffect::Capture]
        );

        let reset = ControlGesturePlanner::plan(
            GesturePhase::Idle,
            GestureEvent::Down,
            ControlGuards {
                hit_control: true,
                reset_modifier: true,
                ..Default::default()
            },
        );
        assert_eq!(reset.next_phase, GesturePhase::Idle);
        assert_eq!(reset.effects, [ControlEffect::Select, ControlEffect::Reset]);

        let below = ControlGesturePlanner::plan(
            GesturePhase::Armed,
            GestureEvent::Move,
            ControlGuards { threshold_crossed: false, ..Default::default() },
        );
        assert_eq!(below.next_phase, GesturePhase::Armed);
        assert!(below.consumed && below.effects.is_empty());

        let drag = ControlGesturePlanner::plan(
            GesturePhase::Armed,
            GestureEvent::Move,
            ControlGuards { threshold_crossed: true, ..Default::default() },
        );
        assert_eq!(drag.next_phase, GesturePhase::Dragging);
        assert_eq!(drag.effects, [ControlEffect::Preview]);

        let commit = ControlGesturePlanner::plan(
            GesturePhase::Dragging,
            GestureEvent::Up,
            ControlGuards::default(),
        );
        assert_eq!(commit.next_phase, GesturePhase::Idle);
        assert_eq!(commit.effects, [ControlEffect::Commit, ControlEffect::Release]);

        let discard = ControlGesturePlanner::plan(
            GesturePhase::Armed,
            GestureEvent::Up,
            ControlGuards::default(),
        );
        assert_eq!(discard.next_phase, GesturePhase::Idle);
        assert_eq!(discard.effects, [ControlEffect::Discard, ControlEffect::Release]);

        let cancel = ControlGesturePlanner::plan(
            GesturePhase::Dragging,
            GestureEvent::Cancel,
            ControlGuards::default(),
        );
        assert_eq!(cancel.next_phase, GesturePhase::Idle);
        assert_eq!(cancel.effects, [ControlEffect::Discard, ControlEffect::Release]);

        assert!(ControlGesturePlanner::drag_normalized(f64::NAN, 0.0, 100.0, false).is_err());
        assert!(
            ControlGesturePlanner::drag_normalized(0.5, f64::INFINITY, 100.0, false).is_err()
        );
        assert_eq!(
            ControlGesturePlanner::drag_normalized(0.5, 100.0, 100.0, false).unwrap(),
            1.0
        );
        assert!(
            (ControlGesturePlanner::drag_normalized(0.5, 100.0, 100.0, true).unwrap() - 0.6).abs()
                < 1e-9
        );
    }

    #[test]
    fn note_planner_preserves_phase_ownership_and_terminal_cleanup() {
        for phase in [GesturePhase::Idle, GesturePhase::Armed, GesturePhase::Dragging] {
            for event in [
                GestureEvent::Down,
                GestureEvent::Move,
                GestureEvent::Up,
                GestureEvent::Cancel,
            ] {
                for machine in [
                    NoteMachine::Move,
                    NoteMachine::Duplicate,
                    NoteMachine::Resize,
                    NoteMachine::Marquee,
                ] {
                    let plan = NoteGesturePlanner::plan(machine, phase, event, &NoteGuards::default());
                    if phase != GesturePhase::Idle && matches!(event, GestureEvent::Up | GestureEvent::Cancel) {
                        assert_eq!(plan.next_phase, GesturePhase::Idle);
                        assert!(plan.consumed);
                        assert_eq!(plan.effects.last(), Some(&NoteEffect::Release));
                        assert_eq!(plan.effects[plan.effects.len() - 2], NoteEffect::Clear);
                    }
                    if !plan.consumed {
                        assert_eq!(plan.next_phase, phase);
                        assert!(plan.effects.is_empty());
                    }
                }
            }
        }
    }
}
