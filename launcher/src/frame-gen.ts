import { t } from './i18n'
import { settingValue } from './render'
import { state } from './state'
import { type FrameGenRun } from './types'

export function readFrameGenLine(line: string): FrameGenRun | 'asked' | undefined {
  if (!line.includes('frame generation')) return
  if (line.includes('off for this run (a safe start')) return 'safe'
  if (line.includes('the safe start is over')) return 'asked'
  if (line.includes('frame generation is off for the rest of the run')) return 'stopped'
  if (/frame generation: on, \d+ generated/.test(line)) return 'on'
}

/** The multiplier the player asked for, or undefined where none is. */
export function askedFrameGen(): string | undefined {
  const value = state.config?.linux?.pins?.frame_generation ?? settingValue('frame_generation')
  return value === 'off' || value === 'default' ? undefined : value
}

/**
 * After a run that lost the graphics card the game starts once without frame generation
 * (a safe start) while the setting still reads 2x. XeSS is set up at the start and has none.
 */
export function frameGenOff(): 'next' | 'safe' | 'stopped' | undefined {
  if (!askedFrameGen()) return
  if (state.process?.active && state.process.kind === 'play') {
    return state.frameGenRun === 'safe' || state.frameGenRun === 'stopped' ? state.frameGenRun : undefined
  }
  return state.safeStartNext && settingValue('frame_generator') !== 'xess' ? 'next' : undefined
}

export function frameGenNote(): string {
  switch (frameGenOff()) {
    case 'next': return t('The last run lost the graphics card, so the next start has frame generation off.')
    case 'safe': return t('The last run lost the graphics card, so frame generation is off in this run. Turn it back on in game with F10.')
    case 'stopped': return t('Frame generation stopped. It stays off until you restart the game.')
    default: return ''
  }
}
