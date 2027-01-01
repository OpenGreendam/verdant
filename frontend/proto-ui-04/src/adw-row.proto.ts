import { definePrototype, type ReadContext, tw } from '@proto.ui/core/authoring';
import { setupMenuRequest } from './adw-menu-request';

const VARIANTS = ['list', 'table', 'menu', 'track', 'strip'] as const;

/**
 * One member of a list that the user chooses from, in the style of libadwaita.
 *
 * The list keeps the focus and the keys, so a row takes no focus of its own: `current` says that
 * the keys are on it and `selected` that it is chosen. `variant` is the list it belongs to. A
 * `track` and a `strip` hold controls, so the pointer alone does not light them.
 *
 * With `menu` a right press or a long press on the row asks the caller for its menu. The list hears
 * the menu key.
 *
 * The caller names the row and hears its press: a press in a prototype would make it a button that
 * takes the focus, and its place in the list and the keys' position have no authored form yet.
 */
export default definePrototype({
  name: 'adw-row',
  setup(def) {
    const props = def.props.define({
      variant: { type: 'enum', options: VARIANTS, default: 'list' },
      selected: { type: 'boolean', default: false },
      current: { type: 'boolean', default: false },
      disabled: { type: 'boolean', default: false },
      menu: { type: 'boolean', default: false },
    });
    setupMenuRequest(def, (read) => read.get(props.menu) && !read.get(props.disabled));

    const hovered = def.state.define<boolean>('hovered', { initialize: () => false });
    const pressed = def.state.define<boolean>('pressed', { initialize: () => false });
    const holds = (read: ReadContext) =>
      read.get(props.variant) === 'track' || read.get(props.variant) === 'strip';
    const lit = def.derive(
      'lit',
      (read) => !read.get(props.disabled) && !holds(read) && read.get(hovered)
    );
    const reached = def.derive(
      'reached',
      (read) => !read.get(props.disabled) && !holds(read) && read.get(props.current)
    );
    const held = def.derive(
      'held',
      (read) => !read.get(props.disabled) && !holds(read) && read.get(pressed)
    );

    const release = def.action('release', (run) => {
      run.set(hovered, false);
      run.set(pressed, false);
    });
    def.observe(props.disabled, release);
    def.lifecycle.onUnmounted(release);
    def.event.on('pointer.enter', def.action('enter', (run) => run.set(hovered, true)));
    def.event.on('pointer.leave', release);
    def.event.on('pointer.cancel', release);
    def.event.on('press.cancel', release);
    def.event.on('pointer.down', def.action('down', (run) => run.set(pressed, true)));
    def.event.on('pointer.up', def.action('up', (run) => run.set(pressed, false)));
    const variant = (name: (typeof VARIANTS)[number], style: string) =>
      def.rule({ when: (read) => read.get(props.variant) === name, style: tw(style) });
    variant('list', 'flex items-center w-full px-row py-row rounded-control');
    variant('table', 'flex items-center w-full h-control px-row border-row bg-surface text-body');
    variant('menu', 'flex items-center w-full h-menu-item px-menu-item rounded-control');
    variant('track', 'flex items-center size-full px-track border-row bg-surface');
    variant('strip', 'flex size-full p-strip rounded-card bg-card');
    def.rule({ when: (read) => read.get(lit), style: tw('bg-flat-hover') });
    def.rule({ when: (read) => read.get(reached), style: tw('bg-flat-current') });
    def.rule({
      when: (read) => read.get(props.selected) && read.get(props.variant) === 'list',
      style: tw('bg-flat-selected'),
    });
    def.rule({
      when: (read) =>
        read.get(props.selected) &&
        (read.get(props.variant) === 'table' || read.get(props.variant) === 'track'),
      style: tw('bg-surface-selected'),
    });
    def.rule({
      when: (read) => read.get(props.selected) && read.get(props.variant) === 'strip',
      style: tw('bg-card-selected'),
    });
    def.rule({ when: (read) => read.get(held), style: tw('bg-flat-active') });
    def.rule({ when: (read) => read.get(props.disabled), style: tw('text-disabled') });

    return (renderer) => renderer.el('div', {}, [renderer.slot()]);
  },
});
