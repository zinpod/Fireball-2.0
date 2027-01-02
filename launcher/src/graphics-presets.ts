import { advancedEngineFields, graphicsTabFields, postfxFields, upscalingTabFields, worldFields } from './controls'
import { lowEndActive } from './features'
import { t } from './i18n'
import { flushSettingWrites, saveConfig } from './persistence'
import { formatChoiceLabel, hasDlss, settingValue } from './render'
import { state } from './state'
import { type LaunchOptions, type Values } from './types'
import { views } from './views'

type GraphicsPreset = {
  id?: string
  launch: Partial<LaunchOptions>
  settings: Values
}

// For cards without full ray tracing or with about 6 GB. The extra settings are the title's own:
// one vehicle at a time in high detail, and smaller shadows for lamps.
const lowEndProfile = {
  id: 'low-end', label: 'Low-end', console: 'series-s', mode: 'performance', texture: '1 level down', draw: '70%', density: '50%', blur: 'off',
  extra: { vehicle_hd_count: '1', local_shadow_quality: 'low' } as Values,
}
const profiles = [
  { id: 'performance', label: 'Performance', console: 'series-s', mode: 'performance', texture: 'distance only', draw: '80%', density: '65%', blur: 'off' },
  { id: 'balanced', label: 'Balanced', console: 'series-s', mode: 'quality', texture: 'full', draw: '100%', density: '100%', blur: 'default' },
  { id: 'quality', label: 'Quality', console: 'series-x', mode: 'native', texture: 'full', draw: '125%', density: '100%', blur: 'default' },
]

function presetOverrides(): [string, string][] {
  const pins = state.config.linux?.pins
  if (!pins) return []
  return (['upscaler', 'upscaler_mode', 'frame_generation'] as const)
    .flatMap(key => pins[key] ? [[key, pins[key]]] : [])
}

function upscalingPreset(nvidia: boolean, mode: string, frameGeneration = '2x'): GraphicsPreset {
  const provider = nvidia ? 'dlss' : 'fsr'
  const settings: Values = {
    // Without DLSS, Auto: AMD's generator, or our own where that is not installed.
    upscaler: provider, upscaler_mode: mode, frame_generator: nvidia ? provider : 'default', frame_generation: frameGeneration,
  }
  // Compute the writable subset once. Matching, preview and apply must agree.
  for (const [key] of presetOverrides()) delete settings[key]
  if (nvidia) settings.reflex = 'on'
  return { launch: nvidia ? { useMfgUnlocker: true } : {}, settings }
}

// Fireball: the presets leave frame generation off. It costs real frames, and most known crashes
// had it on, so it is turned on by itself in its own row.
function graphicsPresets() {
  const nvidia = hasDlss()
  return (lowEndFits() ? [lowEndProfile, ...profiles] : profiles).map(profile => {
    const extra = 'extra' in profile ? profile.extra as Values : {}
    const { launch, settings } = upscalingPreset(nvidia, profile.mode, 'off')
    launch.console = profile.console
    Object.assign(settings, {
      texture_detail: profile.texture, draw_scale: profile.draw, crowd_density: profile.density,
      traffic_density: profile.density, motion_blur: profile.blur, depth_of_field: profile.blur, ...extra,
    })
    const mode = profile.mode === 'native' && !nvidia ? t('Native') : formatChoiceLabel(profile.mode)
    const description = [
      profile.console === 'series-s' ? 'Series S' : 'Series X',
      ...(presetOverrides().length
        ? [upscalingPresetLabel(nvidia, profile.mode, 'off')]
        : [`${nvidia ? 'DLSS' : 'FSR'} ${mode}`, ...(nvidia ? [t('Reflex and MFG-Unlocker on')] : [])]),
      t('Textures {0}', formatChoiceLabel(profile.texture)),
      t('Draw distance {0}', profile.draw), t('Crowds and traffic {0}', profile.density),
      t('Motion blur and depth of field {0}', formatChoiceLabel(profile.blur)),
      ...Object.entries(extra).map(([key, value]) =>
        t('{0}: {1}', t(state.definitions.get(key)?.label ?? key), formatChoiceLabel(value))),
    ].join(' · ')
    return { id: profile.id, label: profile.label, description, launch, settings }
  })
}

/** Cards the Low-end preset is for. A nominal 8 GB card reports slightly less. */
function lowEndFits(): boolean {
  const vram = state.hardware?.vramBytes
  return lowEndActive() || (!!vram && vram < 7.5 * 2 ** 30)
}

const extraKey = 'fireball.lowEndPreset'

/** Leaving the Low-end preset puts back its extra settings, unless the player changed them since. */
function trackExtra(id: string, settings: Values): void {
  const { extra } = lowEndProfile
  try {
    if (id === lowEndProfile.id) localStorage.setItem(extraKey, 'on')
    else if (localStorage.getItem(extraKey)) {
      for (const [key, value] of Object.entries(extra)) if (settingValue(key) === value) settings[key] = 'default'
      localStorage.removeItem(extraKey)
    }
  } catch { /* session only */ }
}

// Preserve the player's output size, FPS cap and other independent choices.
// Track them alongside the preset so changing any graphics row also clears it.
function graphicsSnapshot(): string {
  return JSON.stringify([...graphicsTabFields, ...postfxFields, ...upscalingTabFields, ...worldFields, ...advancedEngineFields]
    .map(key => key in state.config.launch ? state.config.launch[key as keyof LaunchOptions] : settingValue(key)))
}

const snapshotKey = 'fireball.graphicsPreset'
let snapshot: string | null = null
function matchesPreset({ launch, settings }: GraphicsPreset): boolean {
  if (state.hardwarePending) return false
  if (!snapshot) {
    try { snapshot = localStorage.getItem(snapshotKey) } catch { /* session only */ }
  }
  return (!snapshot || snapshot === graphicsSnapshot()) &&
    Object.entries(launch).every(([key, value]) => state.config.launch[key as keyof LaunchOptions] === value) &&
    Object.entries(settings).every(([key, value]) => settingValue(key) === value)
}

function applyPreset({ launch, settings }: GraphicsPreset, label?: string): void {
  if (Object.keys(launch).length) {
    Object.assign(state.config.launch, launch)
    void saveConfig().catch(() => undefined) // saveConfig reports the error.
  }
  for (const [key, value] of Object.entries(settings)) {
    state.pendingSettingWrites[key] = value
    if (value === 'default') delete state.values[key]
    else state.values[key] = value
  }
  void flushSettingWrites(label)
}

function applyGraphicsPreset(id: string): void {
  const preset = graphicsPresets().find(item => item.id === id)
  if (!preset || state.hardwarePending) return
  trackExtra(id, preset.settings)
  applyPreset(preset, presetOverrides().length ? preset.description : t(preset.label))
  snapshot = graphicsSnapshot()
  try { localStorage.setItem(snapshotKey, snapshot) } catch { /* session only */ }
  views.refreshSettingsViewPreservingFocus()
}

function upscalingPresetLabel(nvidia: boolean, mode = 'quality', frameGeneration = '2x'): string {
  const overrides = presetOverrides()
  if (overrides.length) {
    const { settings } = upscalingPreset(nvidia, mode, frameGeneration)
    const applied = ['upscaler', 'upscaler_mode', 'frame_generator', 'frame_generation']
      .filter(key => key in settings)
      .map(key => t('{0}: {1}', t(state.definitions.get(key)?.label ?? key), formatChoiceLabel(settings[key])))
    if (nvidia) applied.push(t('Reflex and MFG-Unlocker on'))
    const excluded = overrides.map(([key, value]) =>
      t('{0}: {1}', t(state.definitions.get(key)?.label ?? key), formatChoiceLabel(value)))
    return [...applied, t('Unchanged by preset · {0}', excluded.join(', '))].join(' · ')
  }
  return nvidia ? t('DLSS Quality + DLSS FG 2× + Reflex + MFG-Unlocker') : t('FSR Quality + FG 2×')
}

/** Fireball: the settings "Start with safe settings" changes after a GPU failure: frame
 * generation off, Frame Warp off and the upscaler back to its default. Only those that differ. */
function safeSettings(): Values {
  const settings: Values = {}
  if (settingValue('frame_generation') !== 'off') settings.frame_generation = 'off'
  if (settingValue('frame_warp') === 'on') settings.frame_warp = 'off'
  if (settingValue('upscaler') !== 'default') settings.upscaler = 'default'
  return settings
}

/** Writes [safeSettings] and waits until they are saved, so the next start uses them. */
async function applySafeSettings(): Promise<void> {
  if (state.config.linux?.pins) return
  for (const [key, value] of Object.entries(safeSettings())) {
    state.pendingSettingWrites[key] = value
    if (value === 'default') delete state.values[key]
    else state.values[key] = value
  }
  await flushSettingWrites(t('Safe settings: frame generation off'))
  views.refreshSettingsViewPreservingFocus()
}

/** Fireball: the RTX 20/30 frame generation note's button switches frame generation to FSR. */
async function useFsrFrameGeneration(): Promise<void> {
  if (state.config.linux?.pins) return
  state.pendingSettingWrites.frame_generator = 'fsr'
  state.values.frame_generator = 'fsr'
  await flushSettingWrites(t('Frame generation: FSR'))
  views.refreshSettingsViewPreservingFocus()
}

// The Settings shortcut changes only upscaling and frame generation.
function applyBestPreset(): void {
  if (state.hardwarePending) return
  const nvidia = hasDlss()
  applyPreset(upscalingPreset(nvidia, 'quality'), upscalingPresetLabel(nvidia))
  views.refreshSettingsViewPreservingFocus()
}

export { applyBestPreset, applyGraphicsPreset, applyPreset, applySafeSettings, safeSettings, useFsrFrameGeneration, graphicsPresets, lowEndFits, matchesPreset, presetOverrides, upscalingPresetLabel }
