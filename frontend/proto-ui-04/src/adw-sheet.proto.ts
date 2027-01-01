import { definePrototype, tw } from '@proto.ui/core/authoring';

const KINDS = ['bottom', 'side', 'tray', 'scrim', 'page'] as const;

/**
 * An area that comes and goes with a spring, in the style of libadwaita.
 *
 * A `bottom` sheet and a `side` drawer slide in over the page from their edge, and a `tray` rises
 * inside a page. A `scrim` dims what they cover. A `page` takes the place of another one: it comes
 * from the side that `from` gives, -1 for the left and 1 for the right, or with `vertical` -1 for
 * the top and 1 for the bottom.
 *
 * What it holds stays until it has slid out. `drag` is how far a hand has moved it towards its
 * edge, in px. While `held` it stays under the hand; then the spring goes on with that speed.
 */
export default definePrototype({
  name: 'adw-sheet',
  setup(def) {
    const props = def.props.define({
      kind: { type: 'enum', options: KINDS, default: 'bottom' },
      open: { type: 'boolean', default: false },
      drag: { type: 'number', default: 0 },
      held: { type: 'boolean', default: false },
      from: { type: 'number', default: 0 },
      vertical: { type: 'boolean', default: false },
    });
    const away = def.derive('away', (read) => (read.get(props.open) ? 0 : 1));
    const sideways = def.derive('sideways', (read) => read.get(props.kind) === 'side');
    const upright = def.derive(
      'upright',
      (read) => read.get(props.kind) === 'bottom' || read.get(props.kind) === 'tray'
    );
    const turned = def.derive('turned', (read) =>
      read.get(props.kind) === 'page' ? read.get(away) * read.get(props.from) * 36 : 0
    );
    const held = def.derive('follow', (read) => (read.get(props.held) ? 1 : 0));

    def.view.presence({ present: props.open, mode: 'transition', until: 'motion' });
    def.view.motion({
      scale: 1,
      response: def.derive('response', (read) => (read.get(props.kind) === 'page' ? 0.3 : 0.38)),
      // A page and a scrim stop where they are; a sheet may give a little.
      damping: def.derive('damping', (read) =>
        read.get(props.kind) === 'page' || read.get(props.kind) === 'scrim' ? 1 : 0.86
      ),
      slideX: def.derive('slideX', (read) => (read.get(sideways) ? read.get(away) : 0)),
      slideY: def.derive('slideY', (read) => (read.get(upright) ? read.get(away) : 0)),
      offsetX: def.derive('offsetX', (read) =>
        read.get(sideways)
          ? read.get(props.drag)
          : read.get(props.vertical)
            ? 0
            : read.get(turned)
      ),
      offsetY: def.derive('offsetY', (read) =>
        read.get(upright) ? read.get(props.drag) : read.get(props.vertical) ? read.get(turned) : 0
      ),
      followX: held,
      followY: held,
      opacity: def.derive('opacity', (read) =>
        read.get(props.open) || read.get(sideways) || read.get(upright) ? 1 : 0
      ),
    });

    const kind = (name: (typeof KINDS)[number], style: string) =>
      def.rule({ when: (read) => read.get(props.kind) === name, style: tw(style) });
    kind('bottom', 'size-full bg-surface text-foreground rounded-sheet');
    kind('side', 'size-full bg-surface text-foreground edge-left');
    kind('tray', 'size-full bg-surface text-foreground rounded-sheet');
    // One that is away casts no shade over the edge.
    def.rule({
      when: (read) => read.get(props.open) && (read.get(sideways) || read.get(upright)),
      style: tw('shadow-dialog'),
    });
    kind('scrim', 'size-full bg-scrim');
    kind('page', 'size-full');

    return (renderer) => renderer.el('div', {}, [renderer.slot()]);
  },
});
