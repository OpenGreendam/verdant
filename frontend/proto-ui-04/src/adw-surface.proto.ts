import { definePrototype, tw } from '@proto.ui/core/authoring';

const VARIANTS = [
  'scrim',
  'dialog',
  'alert',
  'field',
  'toast',
  'menu',
  'menu-item',
  'spin',
  'spin-compact',
  'spin-plain',
  'switch',
] as const;

/**
 * An area that holds other content, in the style of libadwaita.
 *
 * It has no meaning of its own: what it holds, such as a text input, names itself. `focused` and
 * `invalid` say what that content is doing, and `current` marks the row the keys act on
 * or the switch that is on.
 */
export default definePrototype({
  name: 'adw-surface',
  setup(def) {
    const props = def.props.define({
      variant: { type: 'enum', options: VARIANTS, default: 'dialog' },
      focused: { type: 'boolean', default: false },
      invalid: { type: 'boolean', default: false },
      current: { type: 'boolean', default: false },
      disabled: { type: 'boolean', default: false },
    });

    const variant = (name: (typeof VARIANTS)[number], style: string) =>
      def.rule({ when: (read) => read.get(props.variant) === name, style: tw(style) });
    variant('scrim', 'size-full flex items-center justify-center bg-scrim');
    variant('dialog', 'w-full bg-popover text-foreground rounded-dialog shadow-dialog');
    variant('alert', 'w-full bg-popover text-foreground rounded-dialog shadow-dialog p-alert');
    variant('field', 'w-full h-control px-field bg-field text-foreground rounded-control text-body');
    variant('toast', 'bg-toast text-on-toast rounded-toast shadow-dialog px-toast py-toast text-body');
    variant('menu', 'size-full bg-popover text-foreground rounded-dialog shadow-popover text-body');
    variant('menu-item', 'flex items-center w-full h-menu-item px-menu-item rounded-control');
    // The steps sit inside the box, so it keeps the same inset on every side of them.
    variant('spin', 'flex items-center w-full h-control bg-control rounded-control text-body');
    variant('spin-compact', 'flex items-center w-full h-control-compact bg-control rounded-control-compact text-body');
    variant('spin-plain', 'flex items-center w-full h-control rounded-control text-body');
    variant('switch', 'w-switch h-switch p-switch rounded-switch bg-switch');
    def.rule({
      when: (read) => read.get(props.variant) === 'menu-item' && read.get(props.current),
      style: tw('bg-flat-hover'),
    });
    def.rule({
      when: (read) => read.get(props.variant) === 'switch' && read.get(props.current),
      style: tw('bg-accent'),
    });
    def.rule({ when: (read) => read.get(props.focused), style: tw('ring-field') });
    def.rule({ when: (read) => read.get(props.invalid), style: tw('ring-invalid') });
    def.rule({ when: (read) => read.get(props.disabled), style: tw('opacity-50') });

    return (renderer) => renderer.el('div', {}, [renderer.slot()]);
  },
});
