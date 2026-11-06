import { readFile } from 'node:fs/promises'
import { assert, setJson, solve } from './browser-support.mjs'

export async function checkDenseTargets(page) {
  const denseTarget = JSON.parse(
    await readFile(new URL('../../api/examples/black60.json', import.meta.url), 'utf8'),
  )
  await setJson(page, denseTarget)
  await page.getByRole('combobox', { name: '探索の上限', exact: true }).selectOption('500000')
  await solve(page, 57)
  assert.match(await page.locator('.result-summary').innerText(), /パス\s*1\s*回/)
  await page.getByRole('button', { name: '最後の手', exact: true }).click()
  assert.equal(await page.locator('.step-position b').innerText(), '57')
  assert.deepEqual(await page.locator('.stone-counts b').allTextContents(), ['60', '0', '4'])
  await page.getByRole('button', { name: '最初の手', exact: true }).click()
  assert.deepEqual(await page.locator('.stone-counts b').allTextContents(), ['2', '2', '60'])
  console.log('PASS: dense 8x8 target finds and replays the shortest 57 turns within 500,000 states')

  const whiteTarget = JSON.parse(
    await readFile(new URL('../../api/examples/white64.json', import.meta.url), 'utf8'),
  )
  await setJson(page, whiteTarget)
  await solve(page, 60)
  assert.match(await page.locator('.result-summary').innerText(), /パス\s*0\s*回/)
  await page.getByRole('button', { name: '最後の手', exact: true }).click()
  assert.equal(await page.locator('.step-position b').innerText(), '60')
  assert.deepEqual(await page.locator('.stone-counts b').allTextContents(), ['0', '64', '0'])
  await page.getByRole('button', { name: '最初の手', exact: true }).click()
  assert.deepEqual(await page.locator('.stone-counts b').allTextContents(), ['2', '2', '60'])
  console.log('PASS: full white 8x8 target finds and replays 60 turns within 500,000 states')

  const quadrants = JSON.parse(
    await readFile(new URL('../../api/examples/quadrants.json', import.meta.url), 'utf8'),
  )
  await setJson(page, quadrants)
  await solve(page, 60)
  assert.match(await page.locator('.result-summary').innerText(), /パス\s*0\s*回/)
  await page.getByRole('button', { name: '最後の手', exact: true }).click()
  assert.deepEqual(await page.locator('.stone-counts b').allTextContents(), ['32', '32', '0'])
  assert.match(await page.locator('.solver-detail').innerText(), /制約競合/)
  await page.setViewportSize({ width: 320, height: 720 })
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth))
  await page.setViewportSize({ width: 1440, height: 1100 })
  console.log('PASS: mixed quadrant target, shortest 60-turn replay and explicit solver work counters')

  const islands = JSON.parse(
    await readFile(new URL('../../api/examples/white_islands.json', import.meta.url), 'utf8'),
  )
  await setJson(page, islands)
  await solve(page, 61)
  assert.match(await page.locator('.result-summary').innerText(), /パス\s*1\s*回/)
  await page.getByRole('button', { name: '最後の手', exact: true }).click()
  assert.equal(await page.locator('.step-position b').innerText(), '61')
  assert.deepEqual(await page.locator('.stone-counts b').allTextContents(), ['56', '8', '0'])
  await page.getByRole('button', { name: '最初の手', exact: true }).click()
  assert.deepEqual(await page.locator('.stone-counts b').allTextContents(), ['2', '2', '60'])
  console.log('PASS: white corner and center islands, shortest 61-turn replay with one forced pass')
}
