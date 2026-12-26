// Run alongside clinic.cjs after building and serving this directory.
const { chromium } = require("playwright");
const assert = require("node:assert/strict");

(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM || "/usr/bin/chromium",
    args: ["--no-sandbox"],
  });
  try {
    const page = await browser.newPage();
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    page.setDefaultTimeout(6000);
    await page.goto(process.env.CLINIC_URL || "http://127.0.0.1:3100/");
    const click = (name) =>
      page.getByRole("button", { name, exact: true }).click();
    const has = (selector, text) =>
      page.locator(selector).filter({ hasText: text }).waitFor();
    const toggle = (id) => page.locator("#" + id + " > summary").click();
    await click("Walk to I4");
    await click("Search I01");
    await has("#local", "Kitchen searched");
    await click("Force door");
    await click("Borrow meter");
    await has("#local", "Broken latch · Meter borrowed");
    await click("Save room");
    await has("#cue", "Saved");
    await click("Walk to J1");
    await click("Walk to J2");
    await click("Pin the loose gutter and slide the chip out of its elbow.");
    await has("#local", "Empty recess");
    await click("Restore");
    await has("#cue", "Restored");
    await has("#local", "Broken latch · Meter borrowed");
    await has("#local", "Kitchen searched");
    await toggle("bench");
    await page.click("#practice");
    await has("#balance", "12 marks and 8 facets");
    assert.equal(await page.isDisabled("#save"), true);
    const selects = page.locator("#levels select");
    for (const [i, n] of [2, 2, 1, 4, 4, 4, 0].entries())
      await selects.nth(i).selectOption(String(n));
    await click("Apply");
    await has("#balance", "0 marks and 1 facets");
    await page.selectOption("#armory", "rainline_r18");
    await click("Equip");
    await has("#fit-result", "Equipped");
    await toggle("bench");
    await click("Inspect horns");
    await has("#drill-result", "18 m");
    await click("Inspect and dismantle");
    await has("#drill-result", "extra scrap 1");
    await click("Rescue ally");
    await has("#drill-result", "queued true");
    await click("Swap weapon");
    await has("#weapon", "Rainline");
    await has("#state", "Ready");
    await toggle("bench");
    await click("Fit reader to held gun");
    await has("#fit-result", "Reader on");
    await toggle("bench");
    await click("Inspect metal");
    await has("#state", "Metal marked");
    await click("Toggle door");
    await has("#street", "Door closed");
    assert.doesNotMatch(await page.innerText("#state"), /Metal marked/);
    await click("Select Recoil");
    await has("#power", "Recoil");
    await click("Activate");
    await has("#street", "Staggered");
    await toggle("bench");
    await page.click("#practice");
    await toggle("bench");
    await has("#weapon", "AR-30");
    await has("#local", "Kitchen searched");
    await toggle("p3-games");
    for (const seq of [".-", "..-", "-.-."]) {
      for (const tap of seq) await click(tap === "." ? "Short" : "Long");
      await click("Submit");
    }
    await has("#sequence", "Cup decorated");
    await click("Toggle Gate 0");
    await click("Toggle Gate 1");
    for (let i = 0; i < 3; i++) await click("Advance one float");
    await has("#sys-games", "LOW BELL");
    await page.locator("#sl-board button").first().click();
    await has("#sys-games", /ShortLine=[1-9]/);
    await click("Armor plate");
    await has("#state", "Shield 50");
    await click("Start defense");
    for (let i = 0; i < 3; i++) {
      await click("Fire");
      await page.waitForTimeout(320);
    }
    await has("#weapon", "27 / 90");
    assert.doesNotMatch(await page.innerText("#street"), /Pursuing/);
    assert.deepEqual(errors, []);
    console.log("Atlas browser checks passed");
  } finally {
    await browser.close();
  }
})().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
