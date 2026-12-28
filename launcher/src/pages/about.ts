import { icons } from '../controls'
import { t } from '../i18n'
import { tx } from '../render'
import { state } from '../state'
import { esc } from '../ui'

/** Help > About: versions, where to get help, and the license. */
export function renderAbout(): string {
  const manual = state.boot?.platform?.updateMode === 'manual'
  return `<div class="fb-about">
    <section class="fb-about-head">
      ${icons.brandLogo}
      <div>
        <h2 class="fb-about-title">FIREBALL</h2>
        <p class="quick-hint">${esc(t('Installed v{0}', state.boot?.appVersion ?? ''))}</p>
      </div>
      <div class="fb-actions">
        ${manual ? `<button type="button" class="btn sm primary" data-action="open-link" data-link="releases">${icons.download}<span>${tx('Open releases')}</span></button>`
          : `<button type="button" class="btn sm primary" data-action="check-update">${icons.refresh}<span>${tx('Check for updates')}</span></button>
        <button type="button" class="btn sm" data-action="previous-versions">${icons.revert}<span>${tx('Other versions')}</span></button>`}
      </div>
    </section>
    <section>
      <div class="card-head"><h2 class="card-title">${tx('Help and license')}</h2></div>
      <div class="fb-actions">
        <button type="button" class="btn sm" data-action="open-link" data-link="discord">${icons.chat}<span>${tx('Discord support')}</span></button>
        <button type="button" class="btn sm" data-action="open-link" data-link="github">${icons.github}<span>${tx('Fireball on GitHub')}</span></button>
        <button type="button" class="btn sm" data-action="save-report">${icons.download}<span>${tx('Save report')}</span></button>
        <button type="button" class="btn sm" data-action="report-issue">${tx('Report issue')}</button>
        <button type="button" class="btn sm" data-action="open-link" data-link="license">${tx('View license')}</button>
      </div>
    </section>
  </div>`
}
