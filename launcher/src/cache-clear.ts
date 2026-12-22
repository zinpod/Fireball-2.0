import { invoke } from '@tauri-apps/api/core'
import { confirmAction } from './confirm'
import { setNotice } from './feedback'
import { getLanguage, t } from './i18n'
import { state } from './state'
import { esc } from './ui'

export type CacheKind = 'loading' | 'shaders'

export function cacheAmount(bytes: number): string {
  return (bytes / 2 ** 30).toLocaleString(getLanguage(), { minimumFractionDigits: 1, maximumFractionDigits: 1 })
}

/** Shows what a cache holds and what clearing it costs, then clears it. */
export async function clearCache(kind: CacheKind): Promise<void> {
  // An unsaved folder edit leaves it open which cache is meant.
  if (state.updateInstalling || state.cacheEdit || state.cacheWrite) return
  const path = state.config.paths.cacheDir
  const bytes = await invoke<number>('cache_size', { path, kind })
  if (!bytes) {
    setNotice(t('There is nothing to clear.'))
    return
  }
  const shaders = kind === 'shaders'
  const size = t('This frees {0} GB.', cacheAmount(bytes))
  const cost = shaders
    ? t('Use this only for broken or missing graphics. Every shader must be prepared again, and the game stutters until that is done.')
    : t('The game fills this cache again as you play, so the first loads can take longer. It does not change the frame rate.')
  const label = shaders ? t('Rebuild shaders') : t('Clear loading cache')
  if (!await confirmAction(label, `<p>${esc(size)}</p><p>${esc(cost)}</p>`, label)) return
  if (state.updateInstalling || state.config.paths.cacheDir !== path) return
  await invoke<void>('clear_cache', { path, kind })
  setNotice(shaders ? t('Shader cache cleared. Prepare shaders before you play.') : t('Loading cache cleared.'))
}
