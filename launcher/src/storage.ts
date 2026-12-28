/**
 * What the launcher keeps in the browser storage was saved under `vodka.` up to 0.9.6.
 * Copy it to the Fireball names once. The old entries stay, so going back to 0.9.6 finds them.
 * main.ts imports this file first, because other modules read the storage while they load.
 */
const names = ['graphicsPreset', 'uiScale', 'updateLater', 'dismissedVramFit']

export function moveStoredNames(storage: Pick<Storage, 'getItem' | 'setItem'>): void {
  if (storage.getItem('fireball.moved')) return
  for (const name of names) {
    const old = storage.getItem('vodka.' + name)
    if (old !== null && storage.getItem('fireball.' + name) === null) storage.setItem('fireball.' + name, old)
  }
  storage.setItem('fireball.moved', '1')
}

try { moveStoredNames(localStorage) } catch { /* session only */ }
