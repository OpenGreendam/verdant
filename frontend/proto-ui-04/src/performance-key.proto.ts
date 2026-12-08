import { definePrototype } from '@proto.ui/core/authoring';

export default definePrototype({
  name: 'verdant-performance-key',
  setup(def) {
    const props = def.props.define({
      scope: { type: 'string', default: '' },
      note: { type: 'number', default: 60 },
      label: { type: 'string', default: '' },
      disabled: { type: 'boolean', default: false },
      momentary: { type: 'boolean', default: false },
      authority: { type: 'string', default: '' },
    });

    const direct = def.state.define<boolean>('direct', { initialize: () => false });
    const touchActive = def.state.define<boolean>('touchActive', { initialize: () => false });
    const typing = def.state.define<boolean>('typing', { initialize: () => false });
    const latched = def.state.define<boolean>('latched', { initialize: () => false });
    const pressed = def.state.define<boolean>('pressed', { initialize: () => false });
    const deliveryGen = def.state.define<number>('deliveryGen', { initialize: () => 0 });

    const effectivePressed = def.derive(
      'effectivePressed',
      (read) =>
        !read.get(props.disabled) &&
        (read.get(direct) || read.get(touchActive) || read.get(typing) || read.get(latched))
    );

    def.expose.state('scope', props.scope);
    def.expose.state('note', props.note);
    def.expose.state('label', props.label);
    def.expose.state('disabled', props.disabled);
    def.expose.state('momentary', props.momentary);
    def.expose.state('authority', props.authority);
    def.expose.state('direct', direct);
    def.expose.state('touchActive', touchActive);
    def.expose.state('typing', typing);
    def.expose.state('latched', latched);
    def.expose.state('pressed', pressed);
    def.expose.state('effectivePressed', effectivePressed);
    def.expose.state('deliveryGen', deliveryGen);

    const pressedChanged = def.expose.event<{ pressed: boolean; generation: number }>(
      'pressedChanged'
    );
    const momentaryTriggered = def.expose.event<{ note: number }>('momentaryTriggered');

    const syncPressed = def.action('syncPressed', (run) => {
      const next =
        !run.get(props.disabled) &&
        (run.get(direct) || run.get(touchActive) || run.get(typing) || run.get(latched));
      if (next !== run.get(pressed)) {
        const gen = run.get(deliveryGen) + 1;
        run.set(pressed, next);
        run.set(deliveryGen, gen);
        run.emit(pressedChanged, { pressed: next, generation: gen });
      }
    });

    const setDirect = def.action('setDirect', (run, down: boolean) => {
      if (down && run.get(props.disabled)) return;
      run.set(direct, down);
      const next =
        !run.get(props.disabled) &&
        (down || run.get(touchActive) || run.get(typing) || run.get(latched));
      if (next !== run.get(pressed)) {
        const gen = run.get(deliveryGen) + 1;
        run.set(pressed, next);
        run.set(deliveryGen, gen);
        run.emit(pressedChanged, { pressed: next, generation: gen });
      }
      if (down && run.get(props.momentary)) {
        run.emit(momentaryTriggered, { note: run.get(props.note) });
      }
    });

    const setTouch = def.action('setTouch', (run, active: boolean) => {
      if (active && run.get(props.disabled)) return;
      run.set(touchActive, active);
      const next =
        !run.get(props.disabled) &&
        (run.get(direct) || active || run.get(typing) || run.get(latched));
      if (next !== run.get(pressed)) {
        const gen = run.get(deliveryGen) + 1;
        run.set(pressed, next);
        run.set(deliveryGen, gen);
        run.emit(pressedChanged, { pressed: next, generation: gen });
      }
    });

    const setTyping = def.action('setTyping', (run, down: boolean) => {
      if (run.get(props.disabled)) return;
      const repeated = run.get(typing);
      run.set(typing, down);
      const next =
        !run.get(props.disabled) &&
        (run.get(direct) || run.get(touchActive) || down || run.get(latched));
      if (next !== run.get(pressed)) {
        const gen = run.get(deliveryGen) + 1;
        run.set(pressed, next);
        run.set(deliveryGen, gen);
        run.emit(pressedChanged, { pressed: next, generation: gen });
      }
      if (down && run.get(props.momentary) && !repeated) {
        run.emit(momentaryTriggered, { note: run.get(props.note) });
      }
    });

    const activateToggle = def.action('activateToggle', (run) => {
      if (run.get(props.disabled)) return;
      if (run.get(props.momentary)) {
        run.emit(momentaryTriggered, { note: run.get(props.note) });
        return;
      }
      const nextLatched = !run.get(latched);
      run.set(latched, nextLatched);
      const next =
        !run.get(props.disabled) &&
        (run.get(direct) || run.get(touchActive) || run.get(typing) || nextLatched);
      if (next !== run.get(pressed)) {
        const gen = run.get(deliveryGen) + 1;
        run.set(pressed, next);
        run.set(deliveryGen, gen);
        run.emit(pressedChanged, { pressed: next, generation: gen });
      }
    });

    const cancel = def.action('cancel', (run) => {
      run.set(direct, false);
      run.set(touchActive, false);
      run.set(typing, false);
      run.set(latched, false);
      if (run.get(pressed)) {
        const gen = run.get(deliveryGen) + 1;
        run.set(pressed, false);
        run.set(deliveryGen, gen);
        run.emit(pressedChanged, { pressed: false, generation: gen });
      }
    });

    def.expose.action('syncPressed', syncPressed);
    def.expose.action('setDirect', setDirect);
    def.expose.action('setTouch', setTouch);
    def.expose.action('setTyping', setTyping);
    def.expose.action('activateToggle', activateToggle);
    def.expose.action('cancel', cancel);
    def.event.on('press.commit', activateToggle);

    return (renderer) => renderer.el('button', {}, [renderer.get(props.label)]);
  },
});
