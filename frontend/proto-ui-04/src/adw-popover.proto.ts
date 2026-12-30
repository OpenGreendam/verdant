import { definePrototype, tw } from '@proto.ui/core/authoring';

/**
 * The popover of a menu, beside the thing that opened it.
 *
 * A menu at the pointer (`point`) stands under it and points at it with an arrow, as GtkPopover
 * does. Where it is too tall for either side of the pointer it floats without the arrow (`free`).
 * One that belongs to a control hangs from it (`control`), and a submenu opens beside its row
 * (`row`). It turns to the other side of its anchor, or moves along it, to stay in the window. The
 * anchor is in the coordinates of the window.
 */
export default definePrototype({
  name: 'adw-popover',
  setup(def) {
    const props = def.props.define({
      anchor: { type: 'enum', options: ['point', 'free', 'control', 'row'], default: 'point' },
      x: { type: 'number', default: 0 },
      y: { type: 'number', default: 0 },
      width: { type: 'number', default: 0 },
      height: { type: 'number', default: 0 },
    });

    const points = def.derive('points', (read) => read.get(props.anchor) === 'point');
    const centered = def.derive(
      'centered',
      (read) => read.get(points) || read.get(props.anchor) === 'free'
    );

    def.view.positioning({
      placement: def.derive('side', (read) =>
        read.get(props.anchor) === 'row' ? 'right' : 'bottom'
      ),
      align: def.derive('align', (read) => (read.get(centered) ? 'center' : 'start')),
      x: props.x,
      y: props.y,
      anchorWidth: props.width,
      anchorHeight: props.height,
      sideOffset: def.derive('sideOffset', (read) => (read.get(points) ? 10 : 0)),
      collisionPadding: 4,
      arrowWidth: def.derive('arrowWidth', (read) => (read.get(points) ? 20 : 0)),
      arrowHeight: 10,
      arrowPadding: 6,
    });

    return (renderer) =>
      renderer.el(
        'div',
        {
          style: tw(
            'absolute bg-popover text-foreground edge-all rounded-dialog shadow-dialog text-body'
          ),
        },
        [renderer.slot()]
      );
  },
});
