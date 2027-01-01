// Place a saved M03 fixture at the approach to J3, then exercise the real renderer.
const {chromium}=require('playwright');
const assert=require('node:assert/strict');
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM||'/usr/bin/chromium',args:['--no-sandbox','--enable-unsafe-swiftshader']});
  try{
    const page=await browser.newPage();
    page.setDefaultTimeout(150000);
    const errors=[];
    page.on('pageerror',e=>errors.push(e.message));
    page.on('console',m=>{if(m.type()==='error') errors.push(m.text());});
    await page.route('**/room.js',async route=>{
      const response=await route.fetch();
      const body=(await response.text()).replace('const el =',`
        room.free();
        room=Clinic.start();
        const place=(x,z)=>{
          const snap=JSON.parse(new TextDecoder().decode(room.save()));
          snap.valley.travel.player={x,z,yaw:0};
          room.free();
          room=Clinic.load(new TextEncoder().encode(JSON.stringify(snap)));
        };
        const stops = await (await fetch('./opening.json')).json();
        while (JSON.parse(room.travel_state()).beat < 2) {
          const q = stops[JSON.parse(room.travel_state()).travel.opening.step];
          place(q.x,q.z);
          if (!room.opening_action(q.id,false,false)) throw Error('Fixture failed at '+q.id);
        }
        place(3230,1534);
        const el =`);
      await route.fulfill({response,body});
    });
    const requests=['J3','INF02'].map(id=>page.waitForResponse(r=>r.url().endsWith('/districts/'+id+'.glb') && r.ok()));
    await page.goto('http://127.0.0.1:3100/?story');
    await Promise.all(requests);
    await page.locator('#readout').filter({hasText:'infected'}).waitFor();
    await page.waitForFunction(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve(true)))));
    if(process.env.DISTRICT_SCREENSHOT)await page.locator('#walk-view').screenshot({path:process.env.DISTRICT_SCREENSHOT});
    assert.deepEqual(errors,[]);
    console.log('J3 and Runner loaded at M03C.');
  }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
