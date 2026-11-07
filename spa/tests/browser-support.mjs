import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import { chromium } from 'playwright'

export { assert }
export const baseUrl = process.env.OTHELLO_BASE_URL ?? 'http://127.0.0.1:5173'
export async function openBrowser() {
  const browser = await chromium.launch({ headless: true })
  const page = await browser.newPage({ viewport: { width: 1440, height: 1100 } })
  const errors = []
  page.on('pageerror', (error) => errors.push(error.message))
  await page.goto(baseUrl, { waitUntil: 'domcontentloaded' })
  await page.getByRole('combobox', { name: '盤面サイズ', exact: true }).waitFor()
  await page.locator('canvas').waitFor()
  return { browser, page, errors }
}
export async function solve(page, turns) {
  await page.getByRole('button', { name: '最短手順を探索', exact: true }).click()
  await page.locator('.result-summary').waitFor({ timeout: 120_000 })
  assert.match(await page.locator('.result-summary').innerText(), new RegExp(`${turns}\\s*手`))
}
export async function setJson(page, value) {
  await page.getByRole('tab', { name: 'JSON入力', exact: true }).click()
  await page
    .getByLabel('盤面JSON', { exact: true })
    .fill(typeof value === 'string' ? value : JSON.stringify(value))
}
export async function loadSample(page, name) {
  const value = JSON.parse(await readFile(new URL(`../src/samples/${name}.json`, import.meta.url), 'utf8'))
  await setJson(page, value)
}
