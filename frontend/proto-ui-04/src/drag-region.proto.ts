import { type AxisSample, definePrototype, tw } from '@proto.ui/core/authoring';

/**
 * The part of a control that a pointer or a finger drags.
 *
 * It holds the contact from the press to the release, also outside its own box, and says where the
 * contact is. What a distance means belongs to the control: a knob turns it into a value, a point
 * of a graph into a place. It draws nothing itself. It lies over or under any face, or holds the
 * drawing of an editing area, which it clips; what lies on that drawing hears a press first.
 */
export default definePrototype({
  name: 'verdant-drag-region',
  setup(def) {
    const props = def.props.define({
      disabled: { type: 'boolean', default: false },
    });
    const sampled = def.expose.event<{
      phase: string;
      reason: string;
      pointerType: string;
      pressCount: number;
      x: number;
      y: number;
      distanceX: number;
      distanceY: number;
      /** Down the window at the release, in px per second. */
      velocityY: number;
      altKey: boolean;
      ctrlKey: boolean;
      metaKey: boolean;
      shiftKey: boolean;
    }>('sampled');

    const onSample = def.action<[AxisSample], void>('onSample', (run, sample) => {
      run.emit(sampled, {
        phase: sample.phase,
        reason: sample.reason,
        pointerType: sample.pointerType,
        pressCount: sample.pressCount,
        x: sample.x,
        y: sample.y,
        distanceX: sample.distanceX,
        distanceY: sample.distanceY,
        velocityY: sample.velocityY,
        altKey: sample.altKey,
        ctrlKey: sample.ctrlKey,
        metaKey: sample.metaKey,
        shiftKey: sample.shiftKey,
      });
    });

    def.view.axis({ mode: 'both', disabled: props.disabled, onSample });

    return (renderer) => renderer.el('div', { style: tw('absolute inset-0 clip') }, [renderer.slot()]);
  },
});
