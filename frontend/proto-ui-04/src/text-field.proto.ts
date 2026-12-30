import {
  asAccessible,
  asFocusable,
  definePrototype,
  type KeyFacts,
  type TextEditFacts,
  tw,
} from '@proto.ui/core/authoring';

/**
 * One line of text that the user writes, in the style of libadwaita.
 *
 * `label` names the field and stands in it while it is empty. The host keeps the caret, the
 * selection, the clipboard, the undo history and the input method; the field says what a key means
 * here. A `plain` field has no box of its own, for a place that already draws one.
 *
 * The keys of a composition belong to the input method, so none of them is taken while it runs.
 */
export default definePrototype({
  name: 'verdant-text-field',
  setup(def) {
    const props = def.props.define({
      label: { type: 'string', default: '' },
      initialValue: { type: 'string', default: '' },
      plain: { type: 'boolean', default: false },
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
    // A response to a key reads states and not props. What a field is for does not change.
    const takesTab = def.state.define<boolean>('takesTab', {
      initialize: (read) => read.get(props.advanceOnTab),
    });
    const takesFind = def.state.define<boolean>('takesFind', {
      initialize: (read) => read.get(props.searchNavigation),
    });
    const takesArrows = def.state.define<boolean>('takesArrows', {
      initialize: (read) => read.get(props.searchNavigation) || read.get(props.hasNumeric),
    });
    const focus = asFocusable();

    def.expose.state('value', value);
    def.expose.state('composing', composing);
    def.expose.state('focused', focus.focused);
    def.expose.method('focusSelf', focus.focusSelf);

    const changed = def.expose.event<{ value: string; composing: boolean }>('changed');
    const compositionEnded = def.expose.event<{ value: string }>('compositionEnded');
    const submitted = def.expose.event<{ value: string }>('submitted');
    const canceled = def.expose.event<{ value: string }>('canceled');
    const advanced = def.expose.event<{ value: string; forward: boolean }>('advanced');
    const entered = def.expose.event<{ value: string }>('entered');
    const blurred = def.expose.event<{ value: string }>('blurred');
    const stepped = def.expose.event<{ value: string; up: boolean }>('stepped');
    const navigated = def.expose.event<{
      key: string;
      value: string;
      shift: boolean;
      command: boolean;
    }>('navigated');

    const onEdit = def.action<[TextEditFacts], void>('onEdit', (run, facts) => {
      const ended = run.get(composing) && !facts.composing;
      run.set(value, facts.value);
      run.set(composing, facts.composing);
      if (ended) run.emit(compositionEnded, { value: facts.value });
      if (facts.type === 'input') {
        run.emit(changed, { value: facts.value, composing: facts.composing });
      }
    });
    const control = def.native.textControl({
      lineMode: 'single',
      value,
      placeholder: props.label,
      onEdit,
    });
    def.expose.method('select', control.setSelection);

    const accessible = asAccessible();
    accessible.role('textbox');
    accessible.name(props.label);

    // The caller writes another text, which is not an edit of the user.
    def.expose.action(
      'replace',
      def.action('replace', (run, next: string) => run.set(value, next))
    );
    const submit = def.action('submit', (run) => run.emit(submitted, { value: run.get(value) }));
    const cancel = def.action('cancel', (run) => run.emit(canceled, { value: run.get(value) }));
    const advance = def.action('advance', (run, forward: boolean) =>
      run.emit(advanced, { value: run.get(value), forward })
    );
    def.expose.action('submit', submit);
    def.expose.action('cancel', cancel);
    def.expose.action('advance', advance);

    def.observe(
      focus.focused,
      def.action('focusMoved', (run) => {
        if (run.get(focus.focused)) {
          run.emit(entered, { value: run.get(value) });
          return;
        }
        run.set(composing, false);
        if (run.get(props.commitOnBlur)) run.emit(blurred, { value: run.get(value) });
      })
    );

    const onKey = def.action<[KeyFacts], void>('onKey', (run, facts) => {
      if (run.get(composing)) return;
      const command = facts.ctrlKey || facts.metaKey;
      const search = run.get(props.searchNavigation);
      const arrow = facts.key === 'ArrowUp' || facts.key === 'ArrowDown';
      const find = command && !facts.shiftKey && (facts.key === 'f' || facts.key === 'F');
      if (arrow && run.get(props.hasNumeric)) {
        run.emit(stepped, { value: run.get(value), up: facts.key === 'ArrowUp' });
        return;
      }
      if (search && (arrow || find || facts.key === 'Enter' || facts.key === 'Escape')) {
        run.emit(navigated, {
          key: find ? 'f' : facts.key,
          value: run.get(value),
          shift: facts.shiftKey,
          command,
        });
      }
      if (facts.key === 'Enter' && run.get(props.submitOnEnter)) {
        run.emit(submitted, { value: run.get(value) });
      }
      if (facts.key === 'Escape' && run.get(props.cancelOnEscape)) {
        run.emit(canceled, { value: run.get(value) });
      }
      if (facts.key === 'Tab' && run.get(props.advanceOnTab)) {
        run.emit(advanced, { value: run.get(value), forward: !facts.shiftKey });
      }
    });
    def.event.on('key.down', onKey, {
      preventDefault: (read, event) =>
        !read.get(composing) &&
        (event.key === 'Enter' ||
          event.key === 'Escape' ||
          (event.key === 'Tab' && read.get(takesTab)) ||
          ((event.key === 'ArrowUp' || event.key === 'ArrowDown') && read.get(takesArrows)) ||
          (read.get(takesFind) &&
            (event.ctrlKey || event.metaKey) &&
            !event.shiftKey &&
            (event.key === 'f' || event.key === 'F'))),
    });

    def.rule({
      when: (read) => read.get(props.plain),
      style: tw('flex items-center size-full text-foreground text-body'),
    });
    def.rule({
      when: (read) => !read.get(props.plain),
      style: tw(
        'flex items-center w-full h-control px-field bg-field text-foreground rounded-control text-body'
      ),
    });
    def.rule({
      when: (read) => !read.get(props.plain) && read.get(focus.focused),
      style: tw('ring-field'),
    });

    return (renderer) => renderer.nativeControl();
  },
});
