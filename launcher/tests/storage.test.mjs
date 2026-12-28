import assert from 'node:assert/strict'
import test from 'node:test'
import { moveStoredNames } from '../src/storage.ts'

test('stored choices move to the Fireball names once and the old ones stay', () => {
  const entries = new Map([['vodka.uiScale', '125'], ['vodka.updateLater', '0.9.5'], ['fireball.updateLater', '0.9.6']])
  const storage = { getItem: key => entries.get(key) ?? null, setItem: (key, value) => { entries.set(key, value) } }
  moveStoredNames(storage)
  assert.equal(entries.get('fireball.uiScale'), '125')
  assert.equal(entries.get('fireball.updateLater'), '0.9.6')
  assert.equal(entries.get('vodka.uiScale'), '125')
  // A choice removed later must not come back from the old name.
  entries.delete('fireball.uiScale')
  moveStoredNames(storage)
  assert.equal(entries.has('fireball.uiScale'), false)
})
