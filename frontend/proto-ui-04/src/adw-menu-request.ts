import {
  type ContextMenuInputIntent,
  createAnatomyFamily,
  type Definition,
  type ReadContext,
} from '@proto.ui/core/authoring';

const family = createAnatomyFamily('adw-menu-request', { roles: { root: {} } });

/**
 * Tells the caller where the user asks for a context menu: by a right press, a long press, the menu
 * key or Shift+F10. Without a menu the request goes on to what is around the control.
 */
export function setupMenuRequest(def: Definition, hasMenu: (read: ReadContext) => boolean) {
  const menuAsked = def.expose.event<{ x: number; y: number }>('menuAsked');
  const noMenu = def.derive('noMenu', (read) => !hasMenu(read));
  def.anatomy.claim(family, { role: 'root' });
  def.view.contextMenuInput({
    anatomy: family,
    inputRole: 'root',
    disabled: noMenu,
    onIntent: def.action<[ContextMenuInputIntent], boolean>('askMenu', (run, intent) => {
      run.emit(menuAsked, { x: intent.x, y: intent.y });
      return true;
    }),
  });
}
