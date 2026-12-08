import { definePrototype } from '@proto.ui/core/authoring';

export default definePrototype({
  name: 'verdant-text-field',
  setup(def) {
    const props = def.props.define({
      label: { type: 'string', default: '' },
      initialValue: { type: 'string', default: '' },
      readOnly: { type: 'boolean', default: false },
      disabled: { type: 'boolean', default: false },
      submitOnEnter: { type: 'boolean', default: false },
      cancelOnEscape: { type: 'boolean', default: false },
      advanceOnTab: { type: 'boolean', default: false },
      commitOnBlur: { type: 'boolean', default: false },
      searchNavigation: { type: 'boolean', default: false },
      hasNumeric: { type: 'boolean', default: false },
    });

    const value = def.state.define<string>('value', {
      initialize: (read) => read.get(props.initialValue),
    });
    const composing = def.state.define<boolean>('composing', { initialize: () => false });
    const selStartUtf16 = def.state.define<number>('selStartUtf16', { initialize: () => 0 });
    const selEndUtf16 = def.state.define<number>('selEndUtf16', { initialize: () => 0 });
    const selectionReversed = def.state.define<boolean>('selectionReversed', {
      initialize: () => false,
    });
    const focused = def.state.define<boolean>('focused', { initialize: () => false });
    const typingCoalescing = def.state.define<boolean>('typingCoalescing', {
      initialize: () => false,
    });

    const isEmpty = def.derive('isEmpty', (read) => read.get(value) === '');
    const hasSelection = def.derive(
      'hasSelection',
      (read) => read.get(selStartUtf16) !== read.get(selEndUtf16)
    );

    def.expose.state('label', props.label);
    def.expose.state('readOnly', props.readOnly);
    def.expose.state('disabled', props.disabled);
    def.expose.state('value', value);
    def.expose.state('composing', composing);
    def.expose.state('selStartUtf16', selStartUtf16);
    def.expose.state('selEndUtf16', selEndUtf16);
    def.expose.state('selectionReversed', selectionReversed);
    def.expose.state('focused', focused);
    def.expose.state('typingCoalescing', typingCoalescing);
    def.expose.state('isEmpty', isEmpty);
    def.expose.state('hasSelection', hasSelection);

    const changed = def.expose.event<{ value: string; composing: boolean }>('changed');
    const compositionEnded = def.expose.event<{ value: string }>('compositionEnded');
    const submitted = def.expose.event<{ value: string }>('submitted');
    const canceled = def.expose.event<{ value: string }>('canceled');
    const advanced = def.expose.event<{ value: string; forward: boolean }>('advanced');
    const blurred = def.expose.event<{ value: string }>('blurred');
    const navigated = def.expose.event<{
      key: string;
      value: string;
      shift: boolean;
      command: boolean;
    }>('navigated');

    const syncValue = def.action(
      'syncValue',
      (
        run,
        nextValue: string,
        selStart: number,
        selEnd: number,
        isComposing: boolean,
        coalescing: boolean
      ) => {
        run.set(value, nextValue);
        run.set(selStartUtf16, selStart);
        run.set(selEndUtf16, selEnd);
        run.set(selectionReversed, false);
        run.set(composing, isComposing);
        run.set(typingCoalescing, coalescing);
      }
    );

    const editText = def.action(
      'editText',
      (
        run,
        nextValue: string,
        selStart: number,
        selEnd: number,
        isComposing: boolean,
        endedComposition: boolean,
        coalescing: boolean
      ) => {
        if (run.get(props.disabled) || run.get(props.readOnly)) return;
        run.set(value, nextValue);
        run.set(selStartUtf16, selStart);
        run.set(selEndUtf16, selEnd);
        run.set(selectionReversed, false);
        run.set(composing, isComposing);
        run.set(typingCoalescing, coalescing);
        if (endedComposition) {
          run.emit(compositionEnded, { value: nextValue });
        }
        run.emit(changed, { value: nextValue, composing: isComposing });
      }
    );

    const endComposition = def.action('endComposition', (run) => {
      if (!run.get(composing)) return;
      run.set(composing, false);
      run.emit(compositionEnded, { value: run.get(value) });
    });

    const setSelection = def.action(
      'setSelection',
      (run, selStart: number, selEnd: number, reversed: boolean) => {
        run.set(selStartUtf16, selStart);
        run.set(selEndUtf16, selEnd);
        run.set(selectionReversed, reversed);
      }
    );

    const setFocused = def.action('setFocused', (run, nextFocused: boolean) => {
      run.set(focused, nextFocused);
    });

    const submit = def.action('submit', (run) => {
      run.emit(submitted, { value: run.get(value) });
    });

    const cancel = def.action('cancel', (run) => {
      run.emit(canceled, { value: run.get(value) });
    });

    const advance = def.action('advance', (run, forward: boolean) => {
      run.emit(advanced, { value: run.get(value), forward });
    });

    const blur = def.action('blur', (run) => {
      run.set(focused, false);
      run.set(composing, false);
      if (run.get(props.commitOnBlur)) {
        run.emit(blurred, { value: run.get(value) });
      }
    });

    const navigate = def.action('navigate', (run, key: string, shift: boolean, command: boolean) => {
      run.emit(navigated, { key, value: run.get(value), shift, command });
    });

    def.expose.action('syncValue', syncValue);
    def.expose.action('editText', editText);
    def.expose.action('endComposition', endComposition);
    def.expose.action('setSelection', setSelection);
    def.expose.action('setFocused', setFocused);
    def.expose.action('submit', submit);
    def.expose.action('cancel', cancel);
    def.expose.action('advance', advance);
    def.expose.action('blur', blur);
    def.expose.action('navigate', navigate);

    return (renderer) => renderer.el('div', {}, [renderer.get(value)]);
  },
});
