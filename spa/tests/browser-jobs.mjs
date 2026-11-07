import { readFile } from 'node:fs/promises'
import { assert, setJson, solve } from './browser-support.mjs'

export async function checkSearchJobs(page) {
  const target = JSON.parse(
    await readFile(new URL('../../api/examples/quadrants.json', import.meta.url), 'utf8'),
  )
  let submitted = 0
  const count = (request) => {
    if (request.method() === 'POST' && request.url().endsWith('/api/v1/searches')) submitted++
  }
  page.on('request', count)
  await setJson(page, target)
  await page.getByRole('combobox', { name: '探索方法', exact: true }).selectOption('complete')
  const accepted = page.waitForResponse(
    (r) => r.request().method() === 'POST' && r.url().endsWith('/api/v1/searches'),
  )
  await page.getByRole('button', { name: '最短手順を探索', exact: true }).click()
  const first = await (await accepted).json()
  await page.locator('.search-progress').waitFor()
  await page.getByRole('button', { name: '探索をキャンセル', exact: true }).click()
  await page.getByRole('status').filter({ hasText: '探索をキャンセルしました。' }).waitFor()
  assert.equal(first.status === 'queued' || first.status === 'running', true)
  console.log('PASS: cancellable complete search with live progress')

  const next = page.waitForResponse(
    (r) => r.request().method() === 'POST' && r.url().endsWith('/api/v1/searches'),
  )
  await page.getByRole('button', { name: '最短手順を探索', exact: true }).click()
  const second = await (await next).json()
  await page.locator('.search-progress').waitFor()
  await page.setViewportSize({ width: 320, height: 720 })
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth))
  await page.setViewportSize({ width: 1440, height: 1100 })
  await page.reload({ waitUntil: 'domcontentloaded' })
  await page.locator('.search-progress').waitFor()
  assert.deepEqual(await page.locator('.stone-counts b').allTextContents(), ['32', '32', '0'])
  await page.locator('.result-summary').waitFor({ timeout: 120_000 })
  assert.match(await page.locator('.result-summary').innerText(), /60\s*手/)
  assert.equal(submitted, 2, 'reload must reattach without resubmitting or restarting the solver')
  const saved = await page.evaluate(() => sessionStorage.getItem('othello.pending-search.v1'))
  assert.equal(saved, null)
  assert.notEqual(first.id, second.id)
  await page.getByRole('button', { name: '最後の手', exact: true }).click()
  assert.deepEqual(await page.locator('.stone-counts b').allTextContents(), ['32', '32', '0'])
  console.log('PASS: reload resumes the same background search and replays its proven shortest plan')

  const cached = page.waitForResponse(
    (r) => r.request().method() === 'POST' && r.url().endsWith('/api/v1/searches'),
  )
  await solve(page, 60)
  const hit = await (await cached).json()
  assert.equal(hit.result.stats.cache_hit, true)
  assert.match(await page.locator('.solver-detail').filter({ hasText: '計算済み' }).innerText(), /計算済み/)
  console.log('PASS: proved results are reused without recalculation')
  page.off('request', count)
}
