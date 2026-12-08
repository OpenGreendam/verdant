import { definePrototype } from '@proto.ui/core/authoring';

export default definePrototype({
  name: 'verdant-continuous-control',
  setup(def) {
    const props = def.props.define({
      label: { type: 'string', default: '' },
      value: { type: 'number', default: 0 },
      min: { type: 'number', default: 0 },
      max: { type: 'number', default: 1 },
      defaultValue: { type: 'number', default: 0 },
      step: { type: 'number', default: 0.01 },
      fineStep: { type: 'number', default: 0.001 },
      dragMode: { type: 'string', default: 'absolute' },
      trackPress: { type: 'string', default: 'jump' },
      doubleAction: { type: 'string', default: 'reset' },
      tapAction: { type: 'string', default: 'none' },
      keyMode: { type: 'string', default: 'scalar' },
      previewEcho: { type: 'boolean', default: false },
      disabled: { type: 'boolean', default: false },
      authority: { type: 'string', default: '' },
    });

    const phase = def.state.define<string>('phase', { initialize: () => 'idle' });
    const liveValue = def.state.define<number>('liveValue', {
      initialize: (read) => read.get(props.value),
    });
    const initialValue = def.state.define<number>('initialValue', {
      initialize: (read) => read.get(props.value),
    });
    const dragOrigin = def.state.define<number>('dragOrigin', {
      initialize: (read) => read.get(props.value),
    });
    const focused = def.state.define<boolean>('focused', { initialize: () => false });

    const active = def.derive('active', (read) => read.get(phase) !== 'idle');
    const dragging = def.derive('dragging', (read) => read.get(phase) === 'dragging');

    def.expose.state('label', props.label);
    def.expose.state('value', props.value);
    def.expose.state('min', props.min);
    def.expose.state('max', props.max);
    def.expose.state('defaultValue', props.defaultValue);
    def.expose.state('step', props.step);
    def.expose.state('fineStep', props.fineStep);
    def.expose.state('disabled', props.disabled);
    def.expose.state('authority', props.authority);
    def.expose.state('phase', phase);
    def.expose.state('liveValue', liveValue);
    def.expose.state('initialValue', initialValue);
    def.expose.state('dragOrigin', dragOrigin);
    def.expose.state('focused', focused);
    def.expose.state('active', active);
    def.expose.state('dragging', dragging);

    const started = def.expose.event<{ value: number }>('started');
    const previewed = def.expose.event<{ value: number }>('previewed');
    const committed = def.expose.event<{ value: number; initial: number }>('committed');
    const canceled = def.expose.event<{ value: number; reason: string }>('canceled');
    const activated = def.expose.event<{ value: number }>('activated');
    const editRequested = def.expose.event<{ value: number }>('editRequested');

    const begin = def.action('begin', (run, originValue: number, immediateDrag: boolean) => {
      if (run.get(props.disabled)) return;
      const startVal = run.get(props.value);
      run.set(phase, immediateDrag ? 'dragging' : 'armed');
      run.set(initialValue, startVal);
      run.set(dragOrigin, originValue);
      run.set(liveValue, originValue);
      run.emit(started, { value: startVal });
      if (immediateDrag) {
        run.emit(previewed, { value: originValue });
      }
    });

    const preview = def.action('preview', (run, nextValue: number, crossedThreshold: boolean) => {
      if (run.get(props.disabled)) return;
      const curPhase = run.get(phase);
      if (curPhase === 'idle') return;
      if (curPhase === 'armed' && !crossedThreshold) return;
      run.set(phase, 'dragging');
      run.set(liveValue, nextValue);
      run.emit(previewed, { value: nextValue });
    });

    const finish = def.action('finish', (run, finalValue: number, crossedThreshold: boolean) => {
      const curPhase = run.get(phase);
      const initial = run.get(initialValue);
      const shouldCommit = curPhase === 'dragging' || (curPhase === 'armed' && crossedThreshold);
      run.set(phase, 'idle');
      run.set(liveValue, finalValue);
      if (shouldCommit) {
        run.emit(committed, { value: finalValue, initial });
      } else if (run.get(props.tapAction) === 'edit') {
        run.emit(editRequested, { value: initial });
      } else {
        run.emit(canceled, { value: initial, reason: 'tap-cancel' });
      }
    });

    const commitDirect = def.action('commitDirect', (run, nextValue: number) => {
      if (run.get(props.disabled)) return;
      const initial = run.get(props.value);
      run.set(phase, 'idle');
      run.set(liveValue, nextValue);
      run.emit(committed, { value: nextValue, initial });
    });

    const cancel = def.action('cancel', (run, reason: string) => {
      const wasActive = run.get(phase) !== 'idle';
      const initial = run.get(initialValue);
      run.set(phase, 'idle');
      run.set(liveValue, initial);
      if (wasActive) {
        run.emit(canceled, { value: initial, reason });
      }
    });

    const syncExternalValue = def.action('syncExternalValue', (run, nextValue: number, force: boolean) => {
      if (run.get(phase) === 'idle' || force) {
        run.set(liveValue, nextValue);
      }
    });

    const requestActivate = def.action('requestActivate', (run) => {
      if (run.get(props.disabled)) return;
      run.emit(activated, { value: run.get(props.value) });
    });

    const requestEdit = def.action('requestEdit', (run) => {
      if (run.get(props.disabled)) return;
      run.emit(editRequested, { value: run.get(props.value) });
    });

    const setFocused = def.action('setFocused', (run, nextFocused: boolean) => {
      run.set(focused, nextFocused);
    });

    def.expose.action('begin', begin);
    def.expose.action('preview', preview);
    def.expose.action('finish', finish);
    def.expose.action('commitDirect', commitDirect);
    def.expose.action('cancel', cancel);
    def.expose.action('syncExternalValue', syncExternalValue);
    def.expose.action('requestActivate', requestActivate);
    def.expose.action('requestEdit', requestEdit);
    def.expose.action('setFocused', setFocused);

    return (renderer) => renderer.el('div', {}, [renderer.get(props.label)]);
  },
});
