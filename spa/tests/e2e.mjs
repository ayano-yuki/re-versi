import { readFile } from 'node:fs/promises'
import { assert, loadSample, openBrowser, setJson, solve } from './browser-support.mjs'
import { checkDenseTargets } from './browser-dense.mjs'
import { checkSearchJobs } from './browser-jobs.mjs'

const { browser, page, errors } = await openBrowser()
try {
  assert.deepEqual(await page.locator('.stone-counts b').allTextContents(), ['2', '2', '60'])
  const searchMode = page.getByRole('combobox', { name: '探索方法', exact: true })
  assert.equal(await searchMode.inputValue(), 'complete')
  await page.getByRole('combobox', { name: '盤面サイズ', exact: true }).selectOption('10')
  assert.equal(await searchMode.inputValue(), 'complete')
  assert.ok(!(await searchMode.locator('option[value="complete"]').isDisabled()))
  await setJson(page, {
    N: 10,
    board: [
      'nnnnnnnnnn',
      'nnnnnnnnnn',
      'nnnnnnnnnn',
      'nnnnbnnnnn',
      'nnnnbbnnnn',
      'nnnnbwnnnn',
      'nnnnnnnnnn',
      'nnnnnnnnnn',
      'nnnnnnnnnn',
      'nnnnnnnnnn',
    ],
  })
  await solve(page, 1)
  await page.getByRole('tab', { name: 'ビジュアル入力', exact: true }).click()
  await page.getByRole('combobox', { name: '盤面サイズ', exact: true }).selectOption('8')
  console.log('PASS: standard initial board and search modes across board sizes')

  const blackBefore = await page.locator('.stone-counts b').first().innerText()
  const canvas = page.locator('canvas')
  const bounds = await canvas.boundingBox()
  await canvas.click({ position: { x: (bounds.width * 60) / 610, y: (bounds.height * 60) / 610 } })
  assert.equal(Number(await page.locator('.stone-counts b').first().innerText()), Number(blackBefore) + 1)
  await page.getByRole('button', { name: '石を消す', exact: true }).click()
  await canvas.focus()
  await canvas.press('Space')
  assert.equal(await page.locator('.stone-counts b').first().innerText(), blackBefore)
  console.log('PASS: pointer and keyboard board editing')

  await loadSample(page, 'eight')
  await solve(page, 6)
  await page.getByRole('button', { name: '次の手', exact: true }).click()
  assert.equal(await page.locator('.step-position b').innerText(), '1')
  await page.getByRole('button', { name: '最後の手', exact: true }).click()
  assert.equal(await page.locator('.step-position b').innerText(), '6')
  assert.deepEqual(await page.locator('.stone-counts b').allTextContents(), ['6', '4', '54'])
  await page.getByRole('button', { name: '前の手', exact: true }).click()
  assert.equal(await page.locator('.step-position b').innerText(), '5')
  assert.deepEqual(await page.locator('.stone-counts b').allTextContents(), ['7', '2', '55'])
  await page.getByRole('button', { name: '自動再生', exact: true }).click()
  await page.waitForFunction(() => document.querySelector('.step-position b')?.textContent === '6')
  await page.getByRole('button', { name: '自動再生', exact: true }).waitFor()
  await page.evaluate(() => scrollTo(0, 0))
  await page.screenshot({
    path: process.env.OTHELLO_SCREENSHOT ?? '/tmp/othello-studio-desktop.png',
    fullPage: true,
  })
  console.log('PASS: API search, forward/backward seeking and autoplay')

  const download = page.waitForEvent('download')
  await page.getByRole('button', { name: 'JSONを書き出す', exact: true }).click()
  const file = await download
  assert.equal(JSON.parse(await readFile(await file.path(), 'utf8')).N, 8)
  await loadSample(page, 'four')
  await solve(page, 11)
  assert.match(await page.locator('.result-summary').innerText(), /パス\s*1\s*回/)
  assert.ok(await page.locator('.step-row').filter({ hasText: 'パス' }).count())
  console.log('PASS: JSON export and forced-pass sequence')

  await checkSearchJobs(page)
  await checkDenseTargets(page)

  await loadSample(page, 'hundred')
  await solve(page, 12)
  await page.getByRole('button', { name: '最後の手', exact: true }).click()
  assert.match(await canvas.getAttribute('aria-label'), /100×100/)
  await page.getByRole('combobox', { name: '表示倍率', exact: true }).selectOption('4')
  assert.ok(
    await page.locator('.board-scroll').evaluate((element) => element.scrollWidth > element.clientWidth),
  )
  console.log('PASS: 100x100 solving, replay and zoom')

  await setJson(page, '{')
  assert.match(await page.getByRole('alert').innerText(), /JSON/)
  await setJson(page, { N: 4, board: ['nnnn', 'nwbn', 'nbwn', 'nnnn'] })
  await solve(page, 0)
  assert.ok(await page.getByRole('button', { name: '自動再生', exact: true }).isDisabled())
  await setJson(page, { N: 4, board: ['bnnn', 'nwbn', 'nbwn', 'nnnn'] })
  await page.getByRole('button', { name: '最短手順を探索', exact: true }).click()
  await page.locator('.warning-message').waitFor()
  assert.match(await page.locator('.warning-message').innerText(), /合法な手順はありません/)
  console.log('PASS: invalid JSON, zero-move and unreachable results')

  await setJson(page, { N: 100, board: Array(100).fill('b'.repeat(100)) })
  await page.getByRole('combobox', { name: '探索の上限', exact: true }).selectOption('10000')
  await page.getByRole('button', { name: '最短手順を探索', exact: true }).click()
  await page.waitForFunction(() =>
    document.querySelector('.warning-message')?.textContent?.includes('探索上限'),
  )
  console.log('PASS: real search-budget exhaustion is distinguished from impossibility')

  await loadSample(page, 'eight')
  await page.route('**/api/v1/solve', (route) => route.abort())
  await page.getByRole('button', { name: '最短手順を探索', exact: true }).click()
  await page.getByRole('alert').waitFor()
  assert.match(await page.getByRole('alert').innerText(), /APIに接続できません/)
  await page.unroute('**/api/v1/solve')
  await page.getByRole('button', { name: '最短手順を探索', exact: true }).waitFor({ state: 'visible' })
  await solve(page, 6)
  console.log('PASS: recoverable network errors')

  await page.setViewportSize({ width: 390, height: 844 })
  await page.screenshot({ path: '/tmp/othello-studio-mobile.png', fullPage: true })
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth))
  await page.setViewportSize({ width: 320, height: 720 })
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth))
  assert.deepEqual(errors, [])
  console.log('PASS: mobile layout and absence of runtime errors')
} finally {
  await browser.close()
}
