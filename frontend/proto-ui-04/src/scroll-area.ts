import { asAccessible, asFocusable, definePrototype, tw } from '@proto.ui/core/authoring';

/**
 * A viewport over content that is larger than itself. It hears the wheel, the finger and the scroll
 * keys, and the content brings the paint.
 *
 * A press inside gives it the focus, so the keys follow the hand. It is no stop of its own for Tab.
 */
export const scrollArea = (mode: 'vertical' | 'horizontal' | 'both') =>
  definePrototype({
    name: `verdant-scroll-${mode}`,
    setup(def) {
      const props = def.props.define({
        label: { type: 'string', default: '' },
      });
      if (mode === 'both') def.view.scroll({ mode });
      else def.view.scroll({ mode });
      asFocusable().configure({ disabled: false, participates: false });
      const accessible = asAccessible();
      accessible.role('group');
      accessible.name(props.label);
      return (r) => r.el('div', { style: tw('relative') }, [r.slot()]);
    },
  });
