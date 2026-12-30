import { definePrototype, tw } from '@proto.ui/core/authoring';

const VARIANTS = [
  'scrim',
  'dialog',
  'alert',
  'field',
  'toast',
  'menu',
  'spin',
  'spin-compact',
  'spin-plain',
  'switch',
  'card',
  'well',
  'badge',
  'linked',
  'check',
  'radio',
  'window',
  'window-full',
  'key-white',
  'key-black',
  'hint',
] as const;

/**
 * An area that holds other content, in the style of libadwaita.
 *
 * It has no meaning of its own: what it holds, such as a text input, names itself. `focused` and
 * `invalid` say what that content is doing, and `current` marks
 * the switch or the check that is on, the piano key that sounds and the window in front.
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
    // The steps sit inside the box, so it keeps the same inset on every side of them.
    variant('spin', 'flex items-center w-full h-control bg-control rounded-control text-body');
    variant('spin-compact', 'flex items-center w-full h-control-compact bg-control rounded-control-compact text-body');
    variant('spin-plain', 'flex items-center w-full h-control rounded-control text-body');
    variant('switch', 'w-switch h-switch p-switch rounded-switch bg-switch');
    // Things that belong together, on the ground of a page.
    variant('card', 'w-full bg-card text-foreground rounded-card clip');
    // A quiet box in a card or a bar.
    variant('well', 'w-full bg-control rounded-control');
    variant('badge', 'px-badge py-badge bg-control text-secondary rounded-control-compact text-label');
    // The trough that joins segments into one control (AdwToggleGroup).
    variant('linked', 'flex items-center p-linked bg-control rounded-control');
    variant('check', 'flex items-center justify-center size-check bg-check rounded-control-compact');
    variant('radio', 'flex items-center justify-center size-check bg-check rounded-full');
    // A window inside the main one has the corners of a real window.
    variant('window', 'size-full bg-surface text-foreground rounded-dialog shadow-window');
    variant('window-full', 'size-full bg-surface text-foreground');
    variant('key-white', 'size-full bg-key-white text-foreground edge-key rounded-key text-label');
    variant('key-black', 'size-full bg-key-black text-secondary edge-key rounded-key text-label');
    variant('hint', 'px-hint py-hint bg-hint text-on-hint rounded-control text-body');
    def.rule({
      when: (read) => read.get(props.variant) === 'window' && read.get(props.current),
      style: tw('shadow-window-front'),
    });
    def.rule({
      when: (read) =>
        (read.get(props.variant) === 'check' || read.get(props.variant) === 'radio') &&
        read.get(props.current),
      style: tw('bg-accent'),
    });
    def.rule({
      when: (read) =>
        (read.get(props.variant) === 'key-white' || read.get(props.variant) === 'key-black') &&
        read.get(props.current),
      style: tw('bg-accent'),
    });
    def.rule({
      when: (read) => read.get(props.variant) === 'badge' && read.get(props.invalid),
      style: tw('bg-error text-accent-foreground'),
    });
    def.rule({
      when: (read) => read.get(props.variant) === 'switch' && read.get(props.current),
      style: tw('bg-accent'),
    });
    def.rule({ when: (read) => read.get(props.focused), style: tw('ring-field') });
    def.rule({
      when: (read) => read.get(props.invalid) && read.get(props.variant) !== 'badge',
      style: tw('ring-invalid'),
    });
    def.rule({ when: (read) => read.get(props.disabled), style: tw('opacity-50') });

    return (renderer) => renderer.el('div', {}, [renderer.slot()]);
  },
});
