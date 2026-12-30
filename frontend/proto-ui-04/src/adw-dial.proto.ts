import { definePrototype, tw } from '@proto.ui/core/authoring';

/**
 * The picture of a rotary control. The caller gives the two arcs as paths in a box of 64 by 64 and
 * the turn of the pointer, which starts at the right, as a transform. `verdant-normalized-knob` owns the
 * value and the gesture.
 */
export default definePrototype({
  name: 'adw-dial',
  setup(def) {
    const props = def.props.define({
      trough: { type: 'string', default: '' },
      fill: { type: 'string', default: '' },
      turn: { type: 'string', default: '' },
      /** The side in px: a GPUI drawing does not take a share of its box. */
      size: { type: 'number', default: 64 },
      focused: { type: 'boolean', default: false },
    });
    const edge = def.derive('edge', (read) =>
      read.get(props.focused) ? tw('absolute scale-all text-accent') : tw('hidden')
    );
    def.rule({ when: () => true, style: tw('relative size-full cursor-ns-resize') });

    return (r) =>
      r.el('div', {}, [
        r.el('div', { style: tw('absolute scale-all text-trough') }, [
          r.svg.root({ viewBox: '0 0 64 64', width: r.get(props.size), height: r.get(props.size) }, [
            r.svg.path({
              d: r.get(props.trough),
              fill: 'none',
              stroke: 'currentColor',
              strokeWidth: 3.5,
              strokeLinecap: 'round',
            }),
          ]),
        ]),
        r.el('div', { style: tw('absolute scale-all text-accent') }, [
          r.svg.root({ viewBox: '0 0 64 64', width: r.get(props.size), height: r.get(props.size) }, [
            r.svg.path({
              d: r.get(props.fill),
              fill: 'none',
              stroke: 'currentColor',
              strokeWidth: 3.5,
              strokeLinecap: 'round',
            }),
          ]),
        ]),
        r.el('div', { style: tw('absolute scale-all text-knob') }, [
          r.svg.root({ viewBox: '0 0 64 64', width: r.get(props.size), height: r.get(props.size) }, [
            r.svg.circle({ cx: 32, cy: 32, r: 22, fill: 'currentColor' }),
          ]),
        ]),
        r.el('div', { style: r.get(edge) }, [
          r.svg.root({ viewBox: '0 0 64 64', width: r.get(props.size), height: r.get(props.size) }, [
            r.svg.circle({ cx: 32, cy: 32, r: 21, fill: 'none', stroke: 'currentColor', strokeWidth: 2 }),
          ]),
        ]),
        r.el('div', { style: tw('absolute scale-all text-foreground') }, [
          r.svg.root({ viewBox: '0 0 64 64', width: r.get(props.size), height: r.get(props.size) }, [
            r.svg.circle({ cx: 49.5, cy: 32, r: 2.5, fill: 'currentColor', transform: r.get(props.turn) }),
          ]),
        ]),
      ]);
  },
});
