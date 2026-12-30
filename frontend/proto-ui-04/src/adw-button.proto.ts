import { definePrototype } from '@proto.ui/core/authoring';
import { setupPressable } from './adw-pressable';

/** A control that does something when it is pressed. */
export default definePrototype({
  name: 'adw-button',
  setup: (def) => setupPressable(def, false),
});
