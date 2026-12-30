import { definePrototype, tw } from '@proto.ui/core/authoring';

/** A dot in a colour that comes from the project, such as that of a track or a band. */
export default definePrototype({
  name: 'adw-dot',
  setup(def) {
    const props = def.props.define({
      color: { type: 'string', default: 'currentColor' },
      /** The side in px: a GPUI drawing does not take a share of its box. */
      size: { type: 'number', default: 10 },
    });
    def.rule({ when: () => true, style: tw('flex items-center justify-center') });

    return (r) =>
      r.el('div', {}, [
        r.svg.root({ viewBox: '0 0 10 10', width: r.get(props.size), height: r.get(props.size) }, [
          r.svg.circle({ cx: 5, cy: 5, r: 5, fill: r.get(props.color) }),
        ]),
      ]);
  },
});
