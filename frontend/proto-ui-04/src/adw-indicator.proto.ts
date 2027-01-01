import { definePrototype, tw } from '@proto.ui/core/authoring';

/**
 * The highlight behind the chosen one of several tabs of the same width. It is as wide as one tab
 * and slides to the tab at `index` with a spring, so the eye can follow where the choice went.
 * Where the tabs stand above each other, `vertical` makes it slide down instead.
 */
export default definePrototype({
  name: 'adw-indicator',
  setup(def) {
    const props = def.props.define({
      index: { type: 'number', default: 0 },
      vertical: { type: 'boolean', default: false },
    });
    def.view.motion({
      scale: 1,
      response: 0.34,
      damping: 0.78,
      slideX: def.derive('slideX', (read) => (read.get(props.vertical) ? 0 : read.get(props.index))),
      slideY: def.derive('slideY', (read) => (read.get(props.vertical) ? read.get(props.index) : 0)),
    });
    return (renderer) =>
      renderer.el('div', { style: tw('size-full px-indicator') }, [
        renderer.el('div', { style: tw('size-full bg-flat-selected rounded-control') }),
      ]);
  },
});
