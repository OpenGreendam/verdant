import { definePrototype } from '@proto.ui/core/authoring';

export default definePrototype({
  name: 'verdant-collection-control',
  setup(def) {
    const props = def.props.define({
      mode: { type: 'string', default: 'listbox' },
      orientation: { type: 'string', default: 'vertical' },
      label: { type: 'string', default: '' },
      propCursor: { type: 'number', default: 0 },
      count: { type: 'number', default: 0 },
      disabled: { type: 'boolean', default: false },
      hasExpanded: { type: 'boolean', default: false },
      expandedIndex: { type: 'number', default: 0 },
      authority: { type: 'string', default: '' },
    });

    const cursor = def.state.define<number>('cursor', {
      initialize: (read) => read.get(props.propCursor),
    });
    const focused = def.state.define<boolean>('focused', { initialize: () => false });
    const lastRevealed = def.state.define<number>('lastRevealed', { initialize: () => -1 });

    const isMenu = def.derive('isMenu', (read) => read.get(props.mode) === 'menu');
    const isTable = def.derive('isTable', (read) => read.get(props.mode) === 'table');
    const isHorizontal = def.derive(
      'isHorizontal',
      (read) => read.get(props.orientation) === 'horizontal'
    );
    const isEmpty = def.derive('isEmpty', (read) => read.get(props.count) === 0);

    def.expose.state('mode', props.mode);
    def.expose.state('orientation', props.orientation);
    def.expose.state('label', props.label);
    def.expose.state('count', props.count);
    def.expose.state('disabled', props.disabled);
    def.expose.state('cursor', cursor);
    def.expose.state('focused', focused);
    def.expose.state('hasExpanded', props.hasExpanded);
    def.expose.state('expandedIndex', props.expandedIndex);
    def.expose.state('lastRevealed', lastRevealed);
    def.expose.state('authority', props.authority);
    def.expose.state('isMenu', isMenu);
    def.expose.state('isTable', isTable);
    def.expose.state('isHorizontal', isHorizontal);
    def.expose.state('isEmpty', isEmpty);

    const selected = def.expose.event<{ index: number; extend: boolean }>('selected');
    const activated = def.expose.event<{ index: number; extend: boolean }>('activated');
    const selectionChanged = def.expose.event<{ index: number; selected: boolean }>(
      'selectionChanged'
    );
    const expanded = def.expose.event<{ hasIndex: boolean; index: number; cursor: number }>(
      'expanded'
    );
    const contextRequested = def.expose.event<{ index: number; keyboard: boolean }>(
      'contextRequested'
    );
    const commandRequested = def.expose.event<{ key: string; shift: boolean; command: boolean }>(
      'commandRequested'
    );
    const closed = def.expose.event<{ authority: string }>('closed');
    const revealed = def.expose.event<{ index: number }>('revealed');

    const syncCursor = def.action('syncCursor', (run, index: number) => {
      run.set(cursor, index);
    });

    const reconcile = def.action('reconcile', (run) => {
      run.set(cursor, run.get(props.propCursor));
    });

    const setFocused = def.action('setFocused', (run, nextFocused: boolean) => {
      run.set(focused, nextFocused);
    });

    const select = def.action(
      'select',
      (run, index: number, extend: boolean, authority: string, withReveal: boolean) => {
        if (run.get(props.disabled) || run.get(props.authority) !== authority) return;
        if (run.get(props.count) === 0) return;
        run.set(cursor, index);
        run.emit(selected, { index, extend });
        if (withReveal) {
          run.set(lastRevealed, index);
          run.emit(revealed, { index });
        }
      }
    );

    const choose = def.action(
      'choose',
      (run, index: number, extend: boolean, authority: string) => {
        if (run.get(props.disabled) || run.get(props.authority) !== authority) return;
        if (run.get(props.count) === 0) return;
        run.set(cursor, index);
        run.emit(selected, { index, extend });
        run.emit(activated, { index, extend });
      }
    );

    const activate = def.action(
      'activate',
      (run, index: number, extend: boolean, authority: string) => {
        if (run.get(props.disabled) || run.get(props.authority) !== authority) return;
        if (run.get(props.count) === 0) return;
        run.emit(activated, { index, extend });
      }
    );

    const chooseSelection = def.action(
      'chooseSelection',
      (run, index: number, isSelected: boolean, authority: string) => {
        if (run.get(props.disabled) || run.get(props.authority) !== authority) return;
        if (run.get(props.count) === 0) return;
        run.set(cursor, index);
        run.emit(selectionChanged, { index, selected: isSelected });
      }
    );

    const expand = def.action(
      'expand',
      (run, hasIndex: boolean, index: number, authority: string) => {
        if (run.get(props.disabled) || run.get(props.authority) !== authority) return;
        run.emit(expanded, { hasIndex, index, cursor: run.get(cursor) });
      }
    );

    const dismiss = def.action('dismiss', (run, authority: string) => {
      if (run.get(props.disabled) || run.get(props.authority) !== authority) return;
      run.emit(closed, { authority });
    });

    const contextAt = def.action(
      'contextAt',
      (run, index: number, keyboard: boolean, authority: string) => {
        if (run.get(props.disabled) || run.get(props.authority) !== authority) return;
        if (run.get(props.count) === 0) return;
        run.emit(contextRequested, { index, keyboard });
      }
    );

    const command = def.action(
      'command',
      (run, key: string, shift: boolean, isCommand: boolean, authority: string) => {
        if (run.get(props.disabled) || run.get(props.authority) !== authority) return;
        run.emit(commandRequested, { key, shift, command: isCommand });
      }
    );

    def.expose.action('syncCursor', syncCursor);
    def.expose.action('reconcile', reconcile);
    def.expose.action('setFocused', setFocused);
    def.expose.action('select', select);
    def.expose.action('choose', choose);
    def.expose.action('activate', activate);
    def.expose.action('chooseSelection', chooseSelection);
    def.expose.action('expand', expand);
    def.expose.action('dismiss', dismiss);
    def.expose.action('contextAt', contextAt);
    def.expose.action('command', command);

    return (renderer) => renderer.el('div', {}, [renderer.get(props.label)]);
  },
});
