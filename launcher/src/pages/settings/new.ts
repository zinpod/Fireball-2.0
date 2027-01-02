import { icons } from '../../controls'
import { type Feature, featureGroups, featureOn, featureRow, featureRuns, features, featureTags } from '../../features'
import { tx } from '../../render'
import { state } from '../../state'
import { renderSwitch } from '../../ui'

function renderFeature(feature: Feature): string {
  const runs = featureRuns(feature)
  return `<div class="setting-row${runs ? '' : ' is-dimmed'}" data-row-key="${featureRow}${feature.id}">
    <div class="setting-info">
      <div class="setting-label-row">
        <label class="setting-label" for="feature-${feature.id}">${tx(feature.label)}</label>
        ${feature.needs ? `<span class="fb-tag">${tx(featureTags[feature.needs])}</span>` : ''}
        <span class="mod-dot" title="${tx('Modified from default')}"></span>
      </div>
      <p class="setting-desc">${tx(feature.description)}</p>
      ${runs ? '' : `<p class="setting-desc">${tx('Not used with your card or settings.')}</p>`}
    </div>
    <div class="setting-control-cell">
      ${renderSwitch('feature', feature.id, feature.label, runs && featureOn(feature), !runs)}
    </div>
  </div>`
}

export function renderNewSection(filtering: boolean): string {
  return (filtering ? '' : `<div class="fb-new-head">
      <h2>${tx('New in Fireball 2.0')}</h2>
      <p class="setting-desc">${tx('If something looks wrong, switch it off here and restart the game. The next start may prepare some shaders again.')}</p>
    </div>`) + featureGroups.map(group => `<div class="adv-section">
      <h3 class="adv-section-title">${tx(group.label)}</h3>
      <div class="flat-rows">${group.features.map(renderFeature).join('')}</div>
    </div>`).join('')
}

const seenKey = 'fireball.seenNew'
const release = '2.0'
let seen = false
try { seen = localStorage.getItem(seenKey) === release } catch { /* session only */ }

/** Home: the biggest changes that run on this card, until the player closes the card. */
export function renderNewCard(): string {
  if (seen || state.hardwarePending) return ''
  const shown = features.filter(feature => feature.top && featureRuns(feature)).slice(0, 4)
  return `<div class="section-head">
      <h2 class="section-title" id="fb-new-title">${tx('New in Fireball 2.0')}</h2>
      <button type="button" class="link-btn" data-jump-settings="new"><span>${tx('See everything new')}</span>${icons.arrowRight}</button>
      <button type="button" class="btn sm ghost icon-only" data-action="dismiss-new" title="${tx('Dismiss')}" aria-label="${tx('Dismiss')}">${icons.close}</button>
    </div>
    <ul class="fb-new-list">${shown.map(({ label, description }) => `<li>
      <strong>${tx(label)}</strong>
      <span>${tx(description)}</span>
    </li>`).join('')}</ul>`
}

export function dismissNewCard(): void {
  seen = true
  try { localStorage.setItem(seenKey, release) } catch { /* session only */ }
}
