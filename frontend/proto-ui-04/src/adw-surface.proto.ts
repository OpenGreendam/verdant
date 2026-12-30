import { definePrototype, tw } from '@proto.ui/core/authoring';

const VARIANTS = ['scrim', 'dialog', 'alert', 'field', 'toast'] as const;

/**
 * An area that holds other content, in the style of libadwaita.
 *
 * It has no meaning of its own: what it holds, such as a text input, names itself. `focused` and
 * `invalid` say what that content is doing.
 */
export default definePrototype({
  name: 'adw-surface',
  setup(def) {
    const props = def.props.define({
      variant: { type: 'enum', options: VARIANTS, default: 'dialog' },
      focused: { type: 'boolean', default: false },
      invalid: { type: 'boolean', default: false },
      disabled: { type: 'boolean', default: false },
    });

    const variant = (name: (typeof VARIANTS)[number], style: string) =>
      def.rule({ when: (read) => read.get(props.variant) === name, style: tw(style) });
    variant('scrim', 'size-full flex items-center justify-center bg-scrim');
    variant('dialog', 'w-full bg-popover text-foreground rounded-dialog shadow-dialog');
    variant('alert', 'w-full bg-popover text-foreground rounded-dialog shadow-dialog p-alert');
    variant('field', 'w-full h-control px-field bg-field text-foreground rounded-control text-body');
    variant('toast', 'bg-toast text-on-toast rounded-toast shadow-dialog px-toast py-toast text-body');

    def.rule({ when: (read) => read.get(props.focused), style: tw('ring-field') });
    def.rule({ when: (read) => read.get(props.invalid), style: tw('ring-invalid') });
    def.rule({ when: (read) => read.get(props.disabled), style: tw('opacity-50') });

    return (renderer) => renderer.el('div', {}, [renderer.slot()]);
  },
});
