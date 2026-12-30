import { definePrototype } from '@proto.ui/core/authoring';
import { setupPressable } from './adw-pressable';

/**
 * A button of a window that draws its own title bar.
 *
 * The press reaches past the disc to the edges of the bar, so a throw into the corner of the
 * screen still hits it.
 */
export default definePrototype({
  name: 'adw-caption',
  setup: (def) => setupPressable(def, false, true),
});
