import { backendText } from '../backend-text'
import { icons, outputSize, segmentedTitleControls } from '../controls'
import { updateFrameMetrics } from '../frameMetrics'
import { askedFrameGen, frameGenNote, frameGenOff, readFrameGenLine } from '../frame-gen'
import { graphicsPresets, matchesPreset, presetOverrides } from '../graphics-presets'
import { getLanguage, t } from '../i18n'
import {
  compactGpuName,
  displayChoice,
  el,
  formatBytes,
  formatChoiceLabel,
  formatDuration,
  frameGenerationOptions,
  getFieldDimState,
  hasDlss,
  renderResolutionSelectHtml,
  renderSegmentedHtml,
  renderUpscalerModeSelectHtml,
  replaceContent,
  runtimeNote,
  selectedRuntimes,
  settingValue,
  tx,
} from '../render'
import { playWhenDone, shadersReady } from '../preparation'
import { ShaderStats } from '../shaderStats'
import { renderProfileSelect } from '../profiles'
import { state } from '../state'
import { type LogLine, type ProcessKind } from '../types'
import { esc } from '../ui'
import { type Page, views } from '../views'
import { renderFitHint } from '../vram-fit'
import { renderNewCard } from './settings/new'
import { firstRunPlayHint, firstRunReady, firstRunSubtitle, renderFirstRunSetup, showFirstRun, updateFirstRunActions } from './first-run'
import { invoke } from '@tauri-apps/api/core'

function resetLiveMetrics(kind: ProcessKind): void {
  state.telemetry = { startedAt: Date.now(), fps: null, frameMs: null }
  if (kind === 'play') {
    state.shaderResult = undefined
    state.frameGenRun = undefined
  }
  if (kind === 'shaders') {
    state.shaderStats = new ShaderStats()
    state.shaderResult = undefined
  }
}

function ingestLogMetrics(line: LogLine): void {
  const text = line.text
  if (state.process?.active && state.process.kind === 'play') {
    updateFrameMetrics(state.telemetry, text)
    const run = readFrameGenLine(text)
    if (run && run !== state.frameGenRun) {
      state.frameGenRun = run === 'asked' ? undefined : run
      if (state.tab === 'Play') updateQuickGraphics()
    }
  }
  if (state.process?.active && state.process.kind === 'shaders' && state.shaderStats.ingest(text)) updateShaderDrawer()
}

function updateShaderDrawer(): void {
  const result = el('shader-result')
  const summary = el('shader-result-text')
  if (result && summary) {
    result.hidden = !state.shaderResult || !!state.process?.active || (state.firstRunPending && state.shaderResult.interrupted)
    if (state.shaderResult) summary.textContent = state.shaderStats.summary(state.shaderResult.interrupted, t, getLanguage())
  }
  const drawer = el('shader-drawer')
  const show = !!state.process?.active && state.process.kind === 'shaders'
  if (drawer) drawer.hidden = !show
  const limitEl = el('shader-compile-limit')
  if (limitEl) {
    const limit = show ? state.shaderStats.compileLimit : null
    const notice = !limit ? '' : limit.reason === 'commit'
      ? state.boot?.platform?.requiredChecks.includes('setup')
        ? t('Memory is low. Worker limit reduced to {0}.', limit.workers)
        : t('Windows is near its commit limit. Worker limit reduced to {0}.', limit.workers)
      : t('Available RAM is low. Worker limit reduced to {0}.', limit.workers)
    limitEl.hidden = !notice
    if (limitEl.textContent !== notice) limitEl.textContent = notice
  }
  if (!show || !state.process) return

  const msgEl = el('shader-msg')
  const pctEl = el('shader-pct')
  const track = el('shader-track')
  const fill = el('shader-fill')
  const cTrans = el('shader-c-translated')
  const cCached = el('shader-c-cached')
  const cPipes = el('shader-c-pipelines')
  const cElapsed = el('shader-c-elapsed')

  const label = el('shader-counter-label')
  if (label) label.textContent = t(state.shaderStats.label)
  const done = state.process.done ?? state.shaderStats.done
  const total = state.process.total ?? state.shaderStats.total
  const hasDeterminate = done != null && total != null && total > 0
  const pct = hasDeterminate ? Math.min(100, Math.round((Math.min(done, total) / total) * 100)) : null

  if (msgEl) {
    if (hasDeterminate) {
      msgEl.textContent = state.shaderStats.compatibility ? t('Translating shaders in compatibility mode')
        : done >= total ? t('Finishing…') : t('Preparing shaders')
    } else if (!state.process.message || /^preparing shaders$/i.test(state.process.message.trim()) || /^starting/i.test(state.process.message.trim())) {
      msgEl.textContent = state.firstRunPending ? t('Scanning game shader archives…') : t('Scanning game shader archives (~1–2 min on first pass)…')
    } else {
      msgEl.textContent = backendText(state.process.message)
    }
  }

  if (pctEl) pctEl.textContent = pct != null ? `${pct}%` : '…'
  const eta = el('shader-eta')
  if (eta) {
    const elapsed = state.telemetry.startedAt ? Date.now() - state.telemetry.startedAt : 0
    eta.textContent = hasDeterminate && done > 0 && done < total && elapsed > 0
      ? t('About {0} left', formatDuration(Math.ceil(elapsed * (total - done) / done / 1000) * 1000))
      : hasDeterminate && done >= total ? t('Finishing…') : t('Estimating…')
  }
  if (track && fill) {
    if (pct == null) track.removeAttribute('aria-valuenow')
    else track.setAttribute('aria-valuenow', String(pct))
    track.classList.toggle('indeterminate', !hasDeterminate)
    fill.style.width = pct != null ? `${pct}%` : '34%'
  }

  if (cTrans) {
    cTrans.textContent =
      done != null && total != null ? t('{0} / {1}', done.toLocaleString(getLanguage()), total.toLocaleString(getLanguage())) : done != null ? done.toLocaleString(getLanguage()) : '—'
  }
  if (cCached) cCached.textContent = state.shaderStats.cached != null ? state.shaderStats.cached.toLocaleString(getLanguage()) : '—'
  if (cPipes) cPipes.textContent = state.shaderStats.pipelines != null ? state.shaderStats.pipelines.toLocaleString(getLanguage()) : '—'
  if (cElapsed) {
    cElapsed.textContent = state.telemetry.startedAt ? formatDuration(Date.now() - state.telemetry.startedAt) : '00:00'
  }
}

function isPlaying(): boolean {
  return !!state.process?.active && state.process.kind === 'play'
}

function playHeading(): [string, string] {
  if (isPlaying()) return [t('Playing'), t('Changes here apply the next time you start the game. Press F10 in game to change settings now.')]
  if (showFirstRun()) return [t('Set up Fireball'), firstRunSubtitle()]
  if (state.process?.active && state.process.kind === 'shaders') {
    return [t('Preparing shaders'), playWhenDone()
      ? t('The game starts when preparation finishes.')
      : t('You can change settings while shaders are prepared.')]
  }
  if (state.process?.crash) {
    return [t('The game closed unexpectedly'), '']
  }
  const gpu = compactGpuName(state.hardware?.gpu)
  const vram = state.hardware?.vramBytes
  return [shadersReady() ? t('Ready to play') : t('Play'), vram ? t('{0} · {1} video memory', gpu, formatBytes(vram)) : gpu]
}

function renderFactsBarInner(): string {
  const { recommended, pending } = selectedRuntimes()
  const checked = state.runtimesChecked && !!recommended.length
  const problems = state.setupChecks.filter(check => check.status === 'bad' || check.status === 'warn').length
  const gameProblem = state.setupChecks.some(check => check.id === 'gamefiles' && check.status === 'bad')
  const preparing = state.process?.active && state.process.kind === 'shaders'
  const ready = shadersReady()
  const fact = (id: string, dot: string, label: string, action: string): string => `
    <button type="button" class="fact-item clickable" id="fact-${id}" ${action}>
      <span class="dot ${dot}"></span><span>${esc(label)}</span>
    </button>`
  return [
    fact('game', gameProblem ? 'warn' : 'ok', t('Game folder'), `data-jump-settings="game" data-focus-path="gameDir" title="${esc(state.config.paths.gameDir)}"`),
    fact('runtimes', !checked ? 'hollow' : pending.length ? 'warn' : 'ok',
      !checked ? t('Runtimes') : pending.length ? t('Runtimes · {0} pending', pending.length) : t('Runtimes verified'),
      'data-tab="Runtimes"'),
    fact('shaders', preparing ? 'live' : ready ? 'ok' : 'hollow',
      preparing ? t('Shaders · Preparing') : ready ? t('Shaders ready') : t('Shaders · Not checked'),
      preparing || ready ? 'data-tab="Logs"' : 'popovertarget="launch-menu"'),
    fact('pc', problems ? 'warn' : state.setupChecks.length ? 'ok' : 'hollow',
      state.setupChecks.length ? t('PC recommendations · {0}', problems) : t('Review PC recommendations'), 'data-tab="Setup"'),
  ].join('')
}

const lastFacts = new WeakMap<HTMLElement, string>()

function updateFactsBar(): void {
  const bar = el('play-facts')
  if (!bar) return
  bar.hidden = state.tab !== 'Play' || showFirstRun() || isPlaying()
  if (bar.hidden) return
  const html = renderFactsBarInner()
  if (lastFacts.get(bar) !== html) {
    replaceContent(bar, html)
    lastFacts.set(bar, html)
  }
}

function renderPresetRow(): { hint: string; control: string } {
  const presets = graphicsPresets()
  const current = presets.find(matchesPreset)
  const entry = current ?? presets[0]
  const buttons = presets.map(item => `
    <button type="button" class="seg-btn" role="radio" id="graphics-${item.id}" data-action="graphics-preset"
      data-profile="${item.id}" title="${esc(item.description)}" aria-checked="${item === current}"
      tabindex="${item === entry ? 0 : -1}"${state.hardwarePending ? ' disabled' : ''}>${tx(item.label)}</button>`).join('')
  return {
    hint: state.hardwarePending ? t('Detecting…') : current?.description ?? t('Custom mix'),
    control: `<div class="segmented" role="radiogroup" aria-label="${tx('Preset')}">${buttons}</div>`,
  }
}

function generatorSelect(disabled: boolean): string {
  const options = segmentedTitleControls.frame_generator.filter(option => option.value !== 'dlss' || hasDlss())
  const current = settingValue('frame_generator')
  return `<div class="select-wrap generator-select">
    <select class="select-native" id="quick-generator" aria-label="${tx('Frame generator')}" data-setting="frame_generator"${disabled ? ' disabled' : ''}>
      ${options.map(option => `<option value="${esc(option.value)}"${current === option.value ? ' selected' : ''}>${tx(option.label)}</option>`).join('')}
    </select><span class="select-chevron">${icons.chevron}</span>
  </div>`
}

function renderQuickGraphicsInner(): string {
  const up = settingValue('upscaler')
  const fg = settingValue('frame_generation')
  const gen = settingValue('frame_generator')
  const generatorDisabled = getFieldDimState('frame_generator').disabled
  const preset = renderPresetRow()
  const pins = state.config.linux?.pins
  const pinned = t('Pinned in Settings → Game & Launcher')
  const overrides = presetOverrides().length
    ? `<button type="button" class="link-btn" data-jump-settings="game" data-show-overrides>${tx('Launch overrides')}</button>` : ''
  const wantsXessFg = !generatorDisabled && gen === 'xess'
  // Launcher writes are loaded on startup. Only the in-game F10 menu
  // queues changes in the running process, even for When::Now settings.
  const row = (label: string, hint: string, control: string, note = '', tone = ''): string => `
    <div class="quick-item${tone}">
      <div class="quick-copy">
        <span class="quick-label">${esc(label)}</span>
        ${hint ? `<small class="quick-hint">${esc(hint)}</small>` : ''}
      </div>
      <div class="quick-pair">${control}</div>
      ${note}
    </div>`
  return `${renderFitHint()}<div class="quick-grid">
    ${row(t('Preset'), preset.hint, preset.control, overrides)}
    ${row(t('Console profile'), t('Series S uses less video memory. Series X shows more detail.'),
      renderSegmentedHtml('option', 'console', state.config.launch.console, [
        { value: 'series-s', label: 'Series S' }, { value: 'series-x', label: 'Series X' },
      ]))}
    ${row(t('Resolution'), '', renderResolutionSelectHtml('quick-resolution'))}
    ${row(t('Upscaler'), pins?.upscaler || pins?.upscaler_mode ? pinned : displayChoice('upscaler_mode') !== settingValue('upscaler_mode') && up !== 'off'
      ? t('DLAA is unavailable with these settings. Using Quality.') : '',
      renderSegmentedHtml('setting', 'upscaler', up, segmentedTitleControls.upscaler) +
        renderUpscalerModeSelectHtml('quick-upscaler-mode', up === 'off'),
      up === 'xess' && !wantsXessFg ? runtimeNote('xess') : '')}
    ${row(t('Frame generation'), frameGenNote() || (pins?.frame_generation ? pinned
      : askedFrameGen() ? t('Costs some real FPS.') : ''),
      renderSegmentedHtml('setting', 'frame_generation', fg, frameGenerationOptions()) + generatorSelect(generatorDisabled),
      wantsXessFg ? runtimeNote('xess') : runtimeNote('dlss'), frameGenOff() ? ' is-off-now' : '')}
    ${row(t('FPS cap'), pins?.frame_rate ? pinned : '', renderSegmentedHtml('setting', 'frame_rate', settingValue('frame_rate'), segmentedTitleControls.frame_rate))}
  </div>`
}

function updateQuickGraphics(): void {
  const host = el('quick-graphics-body')
  if (host) replaceContent(host, renderQuickGraphicsInner())
  updateHeroStatus()
  views.updateChrome()
}

// Fireball Home: the picture with the state, what will run and Play, then graphics, then help.
function renderHero(): string {
  return `<section class="fb-hero" id="fb-hero" aria-label="${tx('Home')}">
    <h2 class="fb-hero-status" id="fb-hero-status" role="status"></h2>
    <p class="fb-hero-run" id="fb-hero-run"></p>
    <div class="fb-hero-actions" id="fb-hero-actions"></div>
  </section>
  <div class="fb-hero-facts" id="fb-hero-facts"></div>`
}

/** One line on what the next start uses, with frame generation as it will really be. */
function runSummary(): string {
  if (!state.settingsLoaded || state.hardwarePending) return ''
  const { console, resolution } = state.config.launch
  const pins = state.config.linux?.pins
  const upscaler = pins?.upscaler ?? settingValue('upscaler')
  const mode = pins?.upscaler_mode ?? displayChoice('upscaler_mode')
  const name = segmentedTitleControls.upscaler.find(option => option.value === upscaler)?.label ?? upscaler
  const fg = frameGenOff() ? undefined : askedFrameGen()
  return [
    compactGpuName(state.hardware?.gpu),
    console === 'series-x' ? 'Series X' : 'Series S',
    outputSize(console, resolution).replace('x', '×'),
    upscaler === 'off' ? t(name) : `${upscaler === 'default' ? t('Upscaler') + ': ' : ''}${t(name)} ${mode === 'default' ? '' : formatChoiceLabel(mode)}`.trim(),
    `${t('Frame generation')}: ${fg ? fg.replace('x', '×') : t('Off')}`,
  ].join(' · ')
}

function updateHeroStatus(): void {
  const hero = el('fb-hero')
  const status = el('fb-hero-status')
  const run = el('fb-hero-run')
  if (!hero || !status || !run) return
  const preparing = !!state.process?.active && state.process.kind === 'shaders'
  const crashed = !state.process?.active && !!state.process?.crash
  hero.dataset.scene = isPlaying() ? 'playing' : crashed ? 'crashed' : 'home'
  const text = isPlaying() ? t('Playing') : preparing ? t('Preparing shaders')
    : crashed ? t('The game closed unexpectedly') : firstRunReady() ? t('Ready to launch') : firstRunPlayHint()
  // The live region speaks only when the text changes.
  if (status.textContent !== text) status.textContent = text
  run.textContent = showFirstRun() ? '' : runSummary()
}

// Hardware detection ends after the page is drawn, and it decides which changes to show.
function updateNewCard(): void {
  const card = el('fb-new')
  if (!card) return
  const html = renderNewCard()
  card.hidden = !html
  if (lastFacts.get(card) !== html) {
    card.innerHTML = html
    lastFacts.set(card, html)
  }
}

function renderTrouble(): string {
  return `<section class="fb-trouble" aria-labelledby="fb-trouble-title">
      <div>
        <h2 class="quick-label" id="fb-trouble-title">${tx('Something went wrong?')}</h2>
        <p class="quick-hint">${tx('Save a report and send it to us on Discord or GitHub.')}</p>
      </div>
      <div class="fb-actions">
        <button type="button" class="btn sm" data-action="save-report">${icons.download}<span>${tx('Save report')}</span></button>
        <button type="button" class="btn sm" data-tab="Logs">${icons.console}<span>${tx('View log')}</span></button>
        ${state.boot?.platform?.updateMode === 'manual' ? '' : `<button type="button" class="btn sm" data-action="previous-versions">${icons.revert}<span>${tx('Other versions')}</span></button>`}
      </div>
    </section>`
}

function renderPlay(): string {
  const setup = showFirstRun()
  // Prepare can run before the data folder is ready for Play.
  return `
    <div class="play-stack fb-home">
      ${renderHero()}
      <section id="crash-card" tabindex="-1" aria-labelledby="crash-title" hidden></section>
      ${setup ? renderFirstRunSetup() : ''}
      <div class="update-banner" id="update-banner" role="region" aria-label="${tx('Fireball update')}" hidden></div>
      <div class="callout" id="shader-result" hidden>
        <p class="callout-text" id="shader-result-text" role="status"></p>
        <button type="button" class="btn sm ghost" data-action="dismiss-shader-result">${tx('Dismiss')}</button>
      </div>
      <div class="shader-drawer" id="shader-drawer" aria-label="${tx('Shader preparation')}" hidden>
        <div class="shader-drawer-top">
          <div class="shader-drawer-title">
            <span class="shader-drawer-msg" id="shader-msg">${tx('Starting…')}</span>
          </div>
        </div>
        <p class="callout-text" id="shader-compile-limit" role="status" hidden></p>
        <dl class="shader-counters">
          <div class="shader-counter"><dt id="shader-counter-label">${tx('Processed')}</dt><dd id="shader-c-translated">—</dd></div>
          <div class="shader-counter"><dt>${tx('Cached')}</dt><dd id="shader-c-cached">—</dd></div>
          <div class="shader-counter"><dt>${tx('Pipelines')}</dt><dd id="shader-c-pipelines">—</dd></div>
          <div class="shader-counter"><dt>${tx('Elapsed')}</dt><dd id="shader-c-elapsed">00:00</dd></div>
        </dl>
      </div>

      ${setup ? '' : `<section class="fb-new-card" id="fb-new" aria-labelledby="fb-new-title"></section>`}
      ${setup ? '' : `<section class="fb-quick-card" aria-label="${tx('Quick graphics settings')}">
        <div class="section-head">
          <h2 class="section-title">${tx('Graphics')}</h2>
          <span id="settings-sync-pill" class="sync-pill" role="status" hidden></span>
          <div class="fb-quick-profile">
            <label class="quick-hint" for="play-profile">${tx('Settings profile')}</label>
            ${renderProfileSelect('play-profile')}
            <button type="button" class="link-btn" data-action="manage-profiles">${tx('Manage profiles')}</button>
          </div>
        </div>
        <div id="quick-graphics-body">${renderQuickGraphicsInner()}</div>
        <div class="fb-quick-foot">
          <p class="quick-hint">${tx('Most players change graphics in game with F10.')}</p>
          <button type="button" class="link-btn" data-jump-settings="graphics">
            <span>${tx('All settings')}</span>${icons.arrowRight}
          </button>
        </div>
      </section>`}

      ${renderTrouble()}
    </div>`
}

/** Fireball: ask whether the last run lost the card, which makes the next one a safe start. */
async function refreshSafeStart(): Promise<void> {
  let next = false
  try {
    next = await invoke<boolean>('safe_start_pending', { config: state.config })
  } catch {
    // Unknown counts as no: the game's own log still tells once it runs.
  }
  if (next === state.safeStartNext) return
  state.safeStartNext = next
  if (state.tab === 'Play') updateQuickGraphics()
}

const playPage: Page = {
  render: renderPlay, restoreFocus: true,
  update() {
    if (showFirstRun()) updateFirstRunActions()
    updateFactsBar()
    updateHeroStatus()
    updateNewCard()
    const quick = el('quick-graphics-body')
    if (quick) quick.classList.toggle('playing', isPlaying())
    if (!state.process?.active || state.process.kind !== 'shaders') updateShaderDrawer()
  },
}
export {
  ingestLogMetrics,
  playPage,
  resetLiveMetrics,
  updateFactsBar,
  playHeading,
  refreshSafeStart,
  updateQuickGraphics,
  updateShaderDrawer,
}
