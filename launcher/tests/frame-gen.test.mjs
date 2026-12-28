import assert from 'node:assert/strict'
import { createContext, Script } from 'node:vm'
import test from 'node:test'
import ts from 'typescript'
import { launcherScript, modules } from './launcher-source.mjs'

const functions = (file, ...names) => modules.find(module => module.fileName === file).statements
  .filter(node => ts.isFunctionDeclaration(node) && (!names.length || names.includes(node.name.text)))
  .map(node => node.getText().replace(/^export /, '')).join('\n')

function fixture(values = {}, extra = {}) {
  const state = {
    settingValue: key => values[key] ?? 'default', t: text => text, tx: text => text, esc: String,
    icons: { play: '', close: '', download: '', console: '' }, config: {}, process: undefined, ...extra,
  }
  const source = functions('frame-gen.ts') + '\n' + functions('pages/crash-card.ts', 'offersSafeStart', 'renderCrashCard')
  new Script(launcherScript(source)).runInContext(createContext(state))
  return state
}

test('the core log says what frame generation really does', () => {
  const s = fixture()
  // Texts from crates/larp-gpu and crates/larp-hle, as launcher.log shows them.
  assert.equal(s.readFrameGenLine('frame generation: off for this run (a safe start after the graphics card was lost)'), 'safe')
  assert.equal(s.readFrameGenLine('frame generation: chosen in the menu, the safe start is over'), 'asked')
  assert.equal(s.readFrameGenLine('FSR frame generation: on, 1 generated frame per rendered one'), 'on')
  assert.equal(s.readFrameGenLine('FSR frame generation is off for the rest of the run: 8 generations failed in a row'), 'stopped')
  assert.equal(s.readFrameGenLine('frame pacing: on'), undefined)
})

test('Home says when the chosen frame generation is not running', () => {
  const values = { frame_generation: '2x', frame_generator: 'fsr' }
  const s = fixture(values, { safeStartNext: true })
  assert.equal(s.frameGenOff(), 'next')
  values.frame_generator = 'xess'
  assert.equal(s.frameGenOff(), undefined)
  s.process = { active: true, kind: 'play' }
  for (const [run, off] of [['safe', 'safe'], ['stopped', 'stopped'], ['on', undefined], [undefined, undefined]]) {
    s.frameGenRun = run
    assert.equal(s.frameGenOff(), off)
    assert.equal(s.frameGenNote() !== '', !!off)
  }
  s.frameGenRun = 'safe'
  values.frame_generation = 'off'
  assert.equal(s.frameGenOff(), undefined)
  assert.equal(s.frameGenNote(), '')
})

test('the crash card offers a safe start only where it changes something', () => {
  const crash = { likelyCause: 'Cause', confidence: 'likely', nextSteps: [], exitCode: 0xC0000409 }
  const offered = (values, more = {}, extra) => /data-action="safe-start"/.test(fixture(values, extra).renderCrashCard({ ...crash, ...more }))
  assert.equal(offered({ frame_generation: '2x' }), true)
  assert.equal(offered({ frame_warp: 'on' }), true)
  assert.equal(offered({ frame_generation: 'off', upscaler: 'fsr' }), false)
  assert.equal(offered({ frame_generation: 'off', upscaler: 'fsr' }, { exitCode: 0x887A0006 }), true)
  assert.equal(offered({ frame_generation: 'off' }), false)
  assert.equal(offered({ frame_generation: '2x' }, {}, { config: { linux: { pins: {} } } }), false)
})
