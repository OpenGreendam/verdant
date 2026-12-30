import { definePrototype, tw } from '@proto.ui/core/authoring';

/**
 * The highlight behind the chosen one of several tabs of the same width. It is as wide as one tab
 * and slides to the tab at `index` with a spring, so the eye can follow where the choice went.
 */
export default definePrototype({
  name: 'adw-indicator',
  setup(def) {
    const props = def.props.define({ index: { type: 'number', default: 0 } });
    def.view.motion({ scale: 1, response: 0.34, damping: 0.78, slideX: props.index });
    return (renderer) =>
      renderer.el('div', { style: tw('size-full px-indicator') }, [
        renderer.el('div', { style: tw('size-full bg-flat-selected rounded-control') }),
      ]);
  },
});
