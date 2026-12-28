import type { Crash } from '../api/diagnostics'
import { icons } from '../controls'
import { setNotice } from '../feedback'
import { askedFrameGen } from '../frame-gen'
import { t } from '../i18n'
import { el, settingValue, tx } from '../render'
import { state } from '../state'
import { esc } from '../ui'
import { views } from '../views'

/** Frame generation and Frame Warp come first after a crash, the upscaler only after a GPU failure. */
function offersSafeStart(crash: Crash): boolean {
  if (state.config?.linux?.pins) return false
  const gpu = crash.exitCode != null && crash.exitCode >>> 4 === 0x887A000
  return !!askedFrameGen() || settingValue('frame_warp') === 'on' || (gpu && settingValue('upscaler') !== 'default')
}

export function renderCrashCard(crash: Crash): string {
  const code = crash.exitCode == null ? '' : '0x' + crash.exitCode.toString(16).toUpperCase().padStart(8, '0')
  const details = [code, crash.faultingModule].filter(Boolean).join(' · ')
  const title = crash.confidence === 'unknown'
    ? tx('Possible cause · {0}', t(crash.likelyCause))
    : tx(crash.likelyCause)
  const safe = offersSafeStart(crash)
  return `
    <div class="crash-head">
      <h2 id="crash-title" dir="auto">${title}</h2>
      <button type="button" class="notice-close" id="dismiss-crash" aria-label="${tx('Dismiss')}">${icons.close}</button>
    </div>
    <ol>${crash.nextSteps.map(step => `<li><bdi>${tx(step)}</bdi></li>`).join('')}</ol>
    ${safe ? `<p>${tx('Safe settings turn frame generation off and set the upscaler back to Auto.')}</p>` : ''}
    <div class="console-actions">
      ${safe ? `<button type="button" class="btn sm primary" data-action="safe-start">${icons.play}<span>${tx('Start with safe settings')}</span></button>` : ''}
      <button type="button" class="btn sm${safe ? '' : ' primary'}" data-action="save-report">${icons.download}<span>${tx('Save report')}</span></button>
      <button type="button" class="btn sm" data-action="report-issue">${tx('Report issue')}</button>
      <button type="button" class="btn sm" id="view-crash-log" data-tab="Logs">${icons.console}<span>${tx('View log')}</span></button>
      ${details ? `<code dir="ltr">${esc(details)}</code>` : ''}
    </div>`
}

// IDs describe the diagnosis and can recur on a later run. An active status
// clears the previous diagnosis, including a notice the player dismissed.
let announcedCrash: string | undefined
let crashNotice: typeof state.notice

export function updateCrashCard(): void {
  const host = el('crash-card')
  const crash = state.process?.crash
  if (crashNotice && (host || !crash)) {
    if (state.notice === crashNotice) setNotice()
    crashNotice = undefined
  }
  if (!crash) announcedCrash = undefined
  if (!host) {
    if (crash && announcedCrash !== crash.id) {
      announcedCrash = crash.id
      setNotice('The game closed unexpectedly', true, [
        { label: 'View crash details', action: 'view-crash', primary: true },
      ])
      crashNotice = state.notice
      el('notice')?.scrollIntoView({ block: 'nearest' })
    }
    return
  }
  if (!crash) {
    if (host.hidden) return
    host.hidden = true
    host.replaceChildren()
    return
  }
  // Chrome also refreshes on unrelated settings and hardware changes.
  // Keep focus and selection in the card until the next run or dismissal.
  if (!host.hidden && announcedCrash === crash.id) return
  announcedCrash = crash.id
  host.innerHTML = renderCrashCard(crash)
  host.hidden = false
  el('dismiss-crash')!.onclick = () => {
    if (state.updateInstalling || !state.process) return
    state.process.crash = null
    views.updateChrome()
    el('topbar-launch')?.focus({ preventScroll: true })
  }
  // The delegated data-tab handler navigates after this local click handler.
  el('view-crash-log')!.onclick = () => {
    if (state.updateInstalling) return
    state.logFilter = 'problems'
    state.logSearch = ''
    state.autoScroll = true
  }
  host.scrollIntoView({ block: 'nearest' })
}
