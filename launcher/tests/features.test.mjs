import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { runInNewContext } from 'node:vm'
import { launcherScript, modules } from './launcher-source.mjs'

const source = modules.find(file => file.fileName === 'features.ts').getFullText()
  .replace(/^import .*$/gm, '').replace(/^export /gm, '')
const rust = readFileSync(new URL('../src-tauri/src/features.rs', import.meta.url), 'utf8')
const environment = readFileSync(new URL('../src-tauri/src/process/environment.rs', import.meta.url), 'utf8')

function fixture(gpu, { lowEnd = 'auto', rtx = false } = {}) {
  const app = { config: { launch: { lowEnd } }, hardware: { gpu }, hasDlss: () => rtx }
  runInNewContext(launcherScript(source + '\nObject.assign(state, { features })'), app)
  return app
}

test('every change has the same id and default in the page and in the launcher core', () => {
  const core = [...rust.split('#[cfg(test)]')[0].matchAll(/\(\s*"(\w+)",\s*&\[([^\]]+)\],\s*(true|false)/g)]
    .map(([, id, names, on]) => [id, on === 'true', names])
  const { features } = fixture('')
  assert.deepEqual(core.map(([id, on]) => id + on).sort(), [...features].map(f => f.id + !f.off).sort())
  for (const [id, , names] of core) assert.match(names, /"LARP_[A-Z_]+"/, id)
})

test('low-end cards are recognised as the launcher core does', () => {
  const lists = environment.split('fn auto_turns_low_end_on_only')[1].split('#[test]')[0]
  const [low, full] = [...lists.matchAll(/for card in \[([^\]]+)\]/g)]
    .map(([, list]) => [...list.matchAll(/"([^"]+)"/g)].map(m => m[1]))
  assert.ok(low.length && full.length)
  for (const card of low) assert.equal(fixture(card).lowEndActive(), true, card)
  for (const card of full) assert.equal(fixture(card).lowEndActive(), false, card)
  assert.equal(fixture(undefined).lowEndActive(), false)
  assert.equal(fixture('NVIDIA GeForce RTX 4090', { lowEnd: 'on' }).lowEndActive(), true)
  assert.equal(fixture('NVIDIA GeForce GTX 1660 SUPER', { lowEnd: 'off' }).lowEndActive(), false)
})

test('only what differs from the default is saved', () => {
  const app = fixture('NVIDIA GeForce GTX 1660 SUPER')
  const of = id => app.features.find(f => f.id === id)
  assert.equal(app.featureOn(of('noRays')), true)
  assert.equal(app.featureOn(of('streetLamps')), false)
  app.setFeature('noRays', false)
  app.setFeature('streetLamps', true)
  assert.deepEqual({ ...app.config.features }, { noRays: false, streetLamps: true })
  assert.ok(app.featureChanged('noRays') && app.featureChanged('streetLamps') && !app.featureChanged('people'))
  app.setFeature('noRays', true)
  app.setFeature('streetLamps', false)
  app.setFeature('unknown', true)
  assert.deepEqual({ ...app.config.features }, {})
})

test('a change is offered only where it runs, and Home has at least three for every card', () => {
  const runs = (app, id) => app.featureRuns(app.features.find(f => f.id === id))
  const gtx = fixture('NVIDIA GeForce GTX 1660 SUPER')
  const rtx = fixture('NVIDIA GeForce RTX 3060', { rtx: true })
  const radeon = fixture('AMD Radeon RX 6700 XT')
  assert.deepEqual([gtx, rtx, radeon].map(app => runs(app, 'surround')), [true, false, false])
  assert.deepEqual([gtx, rtx, radeon].map(app => runs(app, 'untracedRays')), [false, true, true])
  assert.deepEqual([gtx, rtx, radeon].map(app => runs(app, 'clearCoat')), [false, true, false])
  for (const app of [gtx, rtx, radeon]) {
    assert.ok(app.features.filter(f => f.top && app.featureRuns(f)).length >= 3)
  }
})
