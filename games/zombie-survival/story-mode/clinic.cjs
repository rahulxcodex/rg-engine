// Run against the locally served Wasm build with Playwright and Chromium.
const {chromium} = require('playwright');
const assert = require('node:assert/strict');
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM || '/usr/bin/chromium',args:['--no-sandbox']});
  try{
    const context=await browser.newContext({hasTouch:true});
    const open=async()=>{
      const page=await context.newPage();
      page.setDefaultTimeout(5000);
      page.on('pageerror',console.error);
      await page.goto(process.env.CLINIC_URL || 'http://127.0.0.1:3100/');
      await page.getByText('Knock · 20 charge').waitFor();
      return page;
    };
    const a=await open();
    await a.getByText('Activate',{exact:true}).first().tap();
    await a.getByText('~ Metal struck').waitFor();
    assert.equal((await a.locator('#street').innerText()).split('Investigating').length,3);
    await a.locator('#save').click();
    await a.getByText('Saved',{exact:true}).waitFor();
    const b=await open();
    await b.locator('#save').click();
    await b.getByText(/Another tab/).waitFor();
    await b.locator('#load').click();
    await b.getByText('Restored',{exact:true}).waitFor();
    assert.match(await b.locator('#state').innerText(),/80 available/);
    await b.keyboard.press('g'); await b.getByText(/Hush learned/).waitFor();
    await b.keyboard.press('x'); await b.getByText('Hush · 35 charge').waitFor();
    // The restored cast can still own the hands for several ticks.
    await b.locator('#state').filter({hasText:'Ready'}).waitFor();
    await b.getByText('AR-30 · 30 / 90').waitFor();
    await b.keyboard.press('f');
    await b.getByText('AR-30 · 29 / 90', {exact:true}).waitFor();
    await b.locator('#state').filter({hasText:'Ready'}).waitFor();
    await b.keyboard.press('r');
    await b.getByText(/Reloading/).waitFor();
    await b.getByText('AR-30 · 30 / 89', {exact:true}).waitFor();
    await b.keyboard.press('q');
    await b.getByText('P15 · 15 / ∞', {exact:true}).waitFor();
    await b.locator('#preview').check();
    await b.getByRole('button',{name:'Activate'}).tap();
    await b.getByText(/Preview ·/).waitFor();
    assert.match(await b.locator('#state').innerText(),/0 held/);
    console.log('Clinic checks passed');
  } finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
