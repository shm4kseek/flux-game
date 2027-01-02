// Run from the repository root with Playwright and Chrome installed. Uses a fresh offline browser context.
const fs=require('node:fs'),assert=require('node:assert/strict'),{chromium}=require('playwright');
(async()=>{
 const b=await chromium.launch({executablePath:process.env.ProgramFiles+'/Google/Chrome/Application/chrome.exe',headless:true,args:['--disable-background-networking','--no-first-run']});
 try{
 const p=await b.newPage({viewport:{width:592,height:746}}),errors=[];
 p.on('pageerror',e=>errors.push(String(e)));
 await p.route('**/*',route=>{
 const u=new URL(route.request().url()),n=u.pathname.slice(1);
 const assets={'inter.ttf':'fonts/Inter-Regular.ttf','bold.ttf':'fonts/Inter-SemiBold.ttf','russo.ttf':'fonts/RussoOne-Regular.ttf','tide.png':'assets/tide.png','index.html':'ui/index.html','style.css':'ui/style.css','app.js':'ui/app.js'};
 return u.hostname==='flux.localhost'&&Object.hasOwn(assets,n)?route.fulfill({path:assets[n]}):route.abort()
 });
 await p.addInitScript(()=>{window.sent=[];window.ipc={postMessage:s=>window.sent.push(JSON.parse(s))}});
 await p.goto('https://flux.localhost/index.html');
 const config=JSON.parse(fs.readFileSync('src/config.rs','utf8').match(/let mut c = json!\((\{[\s\S]*?\})\);/)[1]);
 let count=0;
 for(const locale of ['ru','en'])for(const Compact of [false,true]){
 const strings=JSON.parse(fs.readFileSync('locales/'+locale+'.json'));
 await p.setViewportSize({width:Compact?520:592,height:Compact?620:746});
 await p.evaluate(m=>{if(c.Name)closePanel();receive(m);$('toast').hidden=true;receive({zapCheck:{state:'found',folder:'C:/zapret'}});receive({status:{http:true,socks:true,zap:false,dependency:'stopped',routing:{state:'off'},happ:{tun:true,proxy:true,interface:'happ-xray'}}})},{locale,languages:['Русский','English'],strings,config:{...config,Compact,Language:locale==='ru'?1:2},mac:false,mode:'normal',preview:false,hasClient:true});
 for(const k of ['home','split','tunnels','games','network','vpn','look','system','chat','browser','help','zap']){
 await p.evaluate(k=>{closePanel();if(k==='split'){$('routes').querySelector('.shortcut').click();if(page!==k)throw Error('wrong link');receive({inspect:{interface:'happ-xray',tun:true,proxy:true,split:{state:'setup'},clients:{chatgpt:{local:8,tcp:1},codex:{local:6,tcp:3}}}})}else if(k!=='home')show(k)},k);
 await p.waitForTimeout(65);
 const rim=await p.evaluate(()=>{const box=$('rim').querySelector('rect').getBoundingClientRect();return [box.left,box.top,innerWidth-box.right,innerHeight-box.bottom]});
 assert.deepEqual(rim,[.5,.5,.5,.5]);
 const info=await p.evaluate(()=>({txt:document.body.innerText,clip:[...document.querySelectorAll('button,h1,h2,h3,.line,header,nav,#form')].filter(e=>e.clientWidth&&e.scrollWidth>e.clientWidth+3).map(e=>e.innerText.slice(0,40))}));
 if(info.clip.length)errors.push([locale,Compact,k,info.clip]);if(/(split|ui|native|dependency)\.\w+/.test(info.txt))errors.push(k+' key');
 if(locale==='en'&&/[а-яё]/i.test(info.txt.replaceAll('Русский','')))errors.push(k+' RU');

 count++
 }
 await p.evaluate(()=>{
 const ok=(v,m)=>{if(!v)throw Error(m)};
 closePanel();show('tunnels');ok($('enableEngine').disabled,'conflict');
 closePanel();show('split');receive({inspect:{clientRunning:true,split:{state:'pending',canUndo:true,changes:3}}});
 ok($('applyList').disabled&&$('undoList').disabled,'cannot write while Happ is running');
 receive({status:{dependency:'stopped',routing:{state:'off'},happ:{tun:false,proxy:false}}});
 receive({inspect:{clientRunning:false,split:{state:'format'}}});ok($('applyList').hidden,'unknown format');
 receive({inspect:{clientRunning:false,split:{state:'pending',changes:2}}});ok(!$('applyList').disabled&&!$('applyList').hidden,'staged');
 const old=c.DirectApps;
 editDirect(['codex']);ok(!$('error').hidden&&!dirty(),'protect');
 receive({picked:'Direct',path:'C:\\Apps\\Fancy.exe'});ok(dirty()&&draft.DirectApps.includes('Fancy.exe')&&$('applyList').hidden,'new');
 receive({processes:['a','b']});let d=document.querySelector('dialog[open]');d.querySelector('select').value='b';d.querySelector('button:last-child').click();ok(draft.DirectApps.includes('b.exe'),'process');
 editDirect(['FANCY']);ok(appNames(draft).length===appNames(c).length+2,'dedup');
 $('apply').click();const msg=sent.filter(s=>s.cmd==='save').at(-1);ok(msg.patch.DirectApps.includes('b.exe')&&c.DirectApps===old,'save');
 receive({saved:true});receive({config:{...c,...msg.patch},locale,languages,strings,mac:false,mode:'normal',preview:false,hasClient:true});
 ok(page==='split'&&!dirty(),'return');
 closePanel();receive({zapCheck:{state:'missing'}});ok(!$('zapOffer').hidden,'offer after install');
 receive({zapCheck:{state:'found',folder:'C:/zapret'}});ok($('zapOffer').hidden,'do not install twice');
 show('zap');ok($('zapDetection').textContent.includes('C:/zapret'),'detected folder');
 closePanel();c.Profile='C:/zapret/general.bat';receive({zapCheck:{state:'changed'}});ok(!$('zapToggle').dataset.run,'changed profile');
 receive({zapCheck:{state:'ready',folder:'C:/zapret'}});ok($('zapToggle').dataset.run==='zap','ready');
 const style=id=>{
  const css=getComputedStyle($(id));
  return [css.background,css.border,css.color,css.width,css.height,css.boxShadow].join('|')
 };
 ok(style('connect')===style('zapToggle'),'service button styles');
 receive({trayPage:'vpn'});ok(page==='vpn','tray nav');
 closePanel();
 ok(!sent.some(s=>['run','routing','splitApply','splitExport'].includes(s.cmd)),'no network actions');
 })
 }
 await p.evaluate(()=>{
  show('look');
  const swatches=document.querySelectorAll('.palette button');
  if(swatches.length!==8)throw Error('missing themes');
  swatches.forEach((button,i)=>{
   button.click();
   if(draft.Theme!==i||draft.Accent!==palette[i][0]||button.getAttribute('aria-pressed')!=='true')throw Error('theme '+i)
  });
  closePanel();
  appearance({...c,Animate:true,CursorGlass:45});
  $('services').dispatchEvent(new PointerEvent('pointermove',{bubbles:true,clientX:80,clientY:100}))
 });
 await p.waitForFunction(()=>!frame&&focusGlass?.classList.contains('lit'),null,{timeout:2500});
 await p.evaluate(()=>{
  appearance({...c,Animate:false});
  if(frame||focusGlass||!document.body.classList.contains('simple'))throw Error('simple mode')
 });
 console.log(count,'layouts',errors);assert.deepEqual(errors,[]);
 }finally{await b.close()}
})().catch(e=>{console.error(e);process.exit(1)})
