import { hasDlss } from './render'
import { state } from './state'

/** Rows in Settings are keyed by setting name, so a change's row gets a prefix. */
export const featureRow = 'feature-'

/** What a change needs: low-end mode, a card that traces rays, or an RTX card. */
type Needs = 'lowEnd' | 'rays' | 'rtx'

export interface Feature {
  id: string
  label: string
  description: string
  needs?: Needs
  /** Starts switched off. */
  off?: boolean
  /** Shown on Home. */
  top?: boolean
}

export const featureTags: Record<Needs, string> = {
  lowEnd: 'Low-end mode', rays: 'Ray tracing cards', rtx: 'RTX cards',
}

/**
 * The changes of 2.0, as "New in 2.0" in Settings shows them. Each id has its variables in
 * src-tauri/src/features.rs. Home shows the first ones that run on the player's card.
 */
export const featureGroups: { label: string; features: Feature[] }[] = [
  {
    label: 'Light and reflections',
    features: [
      { id: 'surround', label: 'Cars reflect their surroundings', description: 'Paint, glass and chrome pick up the street, sky and buildings around you, even off screen. Rooms get light from the right side.', needs: 'lowEnd', top: true },
      { id: 'walls', label: 'Less light through walls', description: 'Reflections show less light from behind walls. Works only with “Cars reflect their surroundings” on.', needs: 'lowEnd' },
      { id: 'nightCars', label: 'Cars at night', description: 'Tries to keep cars from turning into dark shapes between street lamps. You may not notice it. Works only with “Cars reflect their surroundings” on.', needs: 'lowEnd' },
      { id: 'clearCoat', label: 'Cleaner car paint', description: 'With Ray Reconstruction on, car paint and wet surfaces look cleaner.', needs: 'rtx', top: true },
      { id: 'reflectionNoise', label: 'Less grain in reflections', description: 'Roads, floors and worn surfaces show less speckle, most of all when you upscale.', top: true },
      { id: 'jitterSteps', label: 'Smoother reflection edges', description: 'Reflections in windows, wet roads and water get cleaner edges.' },
      { id: 'untracedRays', label: 'Fewer stray specks', description: 'Traced reflections stop picking up old colors from earlier frames.', needs: 'rays' },
      { id: 'shopLight', label: 'Steadier light in shops', description: 'The light around shop shelves flickers less.', needs: 'rays' },
    ],
  },
  {
    label: 'Characters',
    features: [
      { id: 'people', label: 'People show up complete', description: 'Clothes, tattoos and skin details get ready first, so fewer people appear with parts missing.', top: true },
      { id: 'skinTiles', label: 'Smoother skin', description: 'Skin next to clothes shows fewer hard steps in the light.' },
      { id: 'hairWidths', label: 'Steadier hair', description: 'Hair no longer borrows the thickness of someone else’s for a moment.' },
    ],
  },
  {
    label: 'Performance',
    features: [
      { id: 'noRays', label: 'No wasted ray tracing', description: 'The game skips ray tracing work your card never got anything from.', needs: 'lowEnd' },
      { id: 'shorterShaders', label: 'Shorter shaders', description: 'Lamp light at night, sun shadows and indirect light take less work on the card. On AMD and Intel cards, only lamp light does.' },
    ],
  },
  {
    label: 'Stability',
    features: [
      { id: 'crashGuards', label: 'Crash guards', description: 'Catches known crashes in the game itself, such as when objects break apart.', top: true },
      { id: 'textureRoom', label: 'Longer sessions', description: 'More room for textures, so the game does not run out and stop.' },
      { id: 'steadyObjects', label: 'Fewer blinking objects', description: 'Small things near you vanish less often, and old light clears when you change graphics settings.' },
    ],
  },
  {
    label: 'Experimental, off by default',
    features: [
      { id: 'streetLamps', label: 'Far street lamps', description: 'At night, street lamps light the road much farther ahead. Can cost FPS.', off: true },
      { id: 'sunShadowFar', label: 'Far sun shadows', description: 'Sun shadows reach about four times as far. Can cost FPS.', needs: 'lowEnd', off: true },
      { id: 'halfPairs', label: 'Packed geometry data', description: 'Objects take less room on the card while they are drawn. Switch it off if anything flickers or crashes.', needs: 'rtx', off: true },
    ],
  },
]

export const features: Feature[] = featureGroups.flatMap(group => group.features)

/** The same cards as `low_end_card` in src-tauri/src/process/environment.rs. */
export function lowEndCard(name: string): boolean {
  const gpu = name.toLowerCase()
  if (gpu.includes('rtx')) return false
  if (/geforce gtx|vega|radeon vii/.test(gpu)) return true
  const model = /rx (\d*)/.exec(gpu)?.[1] ?? ''
  return model.length === 3 || (model.length === 4 && model.startsWith('5'))
}

export function lowEndActive(): boolean {
  const setting = state.config.launch.lowEnd
  return setting === 'on' || (setting !== 'off' && lowEndCard(state.hardware?.gpu ?? ''))
}

/** Whether the change runs on this card with the current settings. */
export function featureRuns({ needs }: Feature): boolean {
  switch (needs) {
    case 'lowEnd': return lowEndActive()
    case 'rays': return !lowEndActive()
    case 'rtx': return hasDlss()
    default: return true
  }
}

export function featureOn(feature: Feature): boolean {
  return state.config.features?.[feature.id] ?? !feature.off
}

export function featureChanged(id: string): boolean {
  const feature = features.find(item => item.id === id)
  return !!feature && featureOn(feature) === !!feature.off
}

/** Keeps only what differs from the default, so a later version can still change a default. */
export function setFeature(id: string, on: boolean): void {
  const feature = features.find(item => item.id === id)
  if (!feature) return
  const next = { ...state.config.features }
  if (on === !feature.off) delete next[id]
  else next[id] = on
  state.config.features = next
}
