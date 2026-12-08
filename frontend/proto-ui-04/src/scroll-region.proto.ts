import { definePrototype } from '@proto.ui/core/authoring';

export default definePrototype({
  name: 'verdant-scroll-region',
  setup(def) {
    const props = def.props.define({
      label: { type: 'string', default: '' },
      axis: { type: 'string', default: 'vertical' },
      tabStop: { type: 'boolean', default: true },
    });

    const offsetX = def.state.define<number>('offsetX', { initialize: () => 0 });
    const offsetY = def.state.define<number>('offsetY', { initialize: () => 0 });
    const viewportRatio = def.state.define<number>('viewportRatio', { initialize: () => 1 });
    const atStart = def.state.define<boolean>('atStart', { initialize: () => true });
    const atEnd = def.state.define<boolean>('atEnd', { initialize: () => true });
    const hasReveal = def.state.define<boolean>('hasReveal', { initialize: () => false });
    const revealIndex = def.state.define<number>('revealIndex', { initialize: () => 0 });
    const revealAuthority = def.state.define<string>('revealAuthority', { initialize: () => '' });
    const focused = def.state.define<boolean>('focused', { initialize: () => false });

    const allowX = def.derive('allowX', (read) => read.get(props.axis) !== 'vertical');
    const allowY = def.derive('allowY', (read) => read.get(props.axis) !== 'horizontal');

    def.expose.state('label', props.label);
    def.expose.state('axis', props.axis);
    def.expose.state('tabStop', props.tabStop);
    def.expose.state('offsetX', offsetX);
    def.expose.state('offsetY', offsetY);
    def.expose.state('viewportRatio', viewportRatio);
    def.expose.state('atStart', atStart);
    def.expose.state('atEnd', atEnd);
    def.expose.state('hasReveal', hasReveal);
    def.expose.state('revealIndex', revealIndex);
    def.expose.state('revealAuthority', revealAuthority);
    def.expose.state('focused', focused);
    def.expose.state('allowX', allowX);
    def.expose.state('allowY', allowY);

    const scrolled = def.expose.event<{ offsetX: number; offsetY: number }>('scrolled');
    const revealRequested = def.expose.event<{ index: number; authority: string }>(
      'revealRequested'
    );

    const syncMetrics = def.action(
      'syncMetrics',
      (run, x: number, y: number, ratio: number, start: boolean, end: boolean) => {
        run.set(offsetX, x);
        run.set(offsetY, y);
        run.set(viewportRatio, ratio);
        run.set(atStart, start);
        run.set(atEnd, end);
      }
    );

    const applyOffset = def.action('applyOffset', (run, x: number, y: number) => {
      run.set(offsetX, x);
      run.set(offsetY, y);
      run.emit(scrolled, { offsetX: x, offsetY: y });
    });

    const requestReveal = def.action('requestReveal', (run, index: number, authority: string) => {
      if (
        run.get(hasReveal) &&
        run.get(revealIndex) === index &&
        run.get(revealAuthority) === authority
      ) {
        return;
      }
      run.set(hasReveal, true);
      run.set(revealIndex, index);
      run.set(revealAuthority, authority);
      run.emit(revealRequested, { index, authority });
    });

    const clearReveal = def.action('clearReveal', (run) => {
      if (!run.get(hasReveal)) return;
      run.set(hasReveal, false);
      run.set(revealIndex, 0);
      run.set(revealAuthority, '');
    });

    const setFocused = def.action('setFocused', (run, nextFocused: boolean) => {
      run.set(focused, nextFocused);
    });

    def.expose.action('syncMetrics', syncMetrics);
    def.expose.action('applyOffset', applyOffset);
    def.expose.action('requestReveal', requestReveal);
    def.expose.action('clearReveal', clearReveal);
    def.expose.action('setFocused', setFocused);

    return (renderer) => renderer.el('div', {}, [renderer.get(props.label)]);
  },
});
