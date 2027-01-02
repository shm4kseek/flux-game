'use strict';
let languages=[],locale='en',strings={};
const tr=key=>strings[key]??key;
function localize(m){
 if(strings===m.strings||locale===m.locale&&strings['ui.settings'])return;
 locale=m.locale;languages=m.languages;strings=m.strings;labels();
 document.documentElement.lang=locale;
 for(const el of document.querySelectorAll('[data-t]'))el.textContent=tr(el.dataset.t);
 for(const el of document.querySelectorAll('[data-aria]'))el.setAttribute('aria-label',tr(el.dataset.aria));
 $('toast').hidden=true
}
const $=id=>document.getElementById(id), post=(cmd,extras={})=>window.ipc.postMessage(JSON.stringify({cmd,...extras}));
let c={}, draft={}, mode='normal', mac=false, status={}, page='', preview=false, toastTimer, historyData=[], lastHost='', hold=false;
let savedPending=false;let stagedKey='',stagedProfile=false,returnFocus,hasClient=false,lookDefaults={},blocked=[],afterSave=null,connectFailed=false,lastSuccess=0;
const reduced=matchMedia('(prefers-reduced-motion: reduce)');
let names,themes,nodes;function labels(){names={split:tr('split.title'),tunnels:tr('ui.tunnels'),look:tr('ui.settings'),network:tr('ui.settings'),system:tr('ui.settings'),vpn:tr('ui.connections'),zap:'Zapret',browser:tr('ui.browser_button'),chat:tr('ui.chatgpt_button'),games:tr('ui.games'),help:tr('ui.about')};
themes=[tr('ui.ocean'),tr('ui.iris'),tr('ui.mint'),tr('ui.rose'),tr('ui.obsidian'),tr('ui.titanium'),tr('ui.frost'),tr('ui.midnight')],nodes=[tr('ui.internet_auto'),'Cloudflare','Google',tr('ui.custom_ipv4')];}
const text=(id,val)=>$(id).textContent=val;
function toast(msg){text('toast',msg);$('toast').hidden=false;clearTimeout(toastTimer);toastTimer=setTimeout(()=>$('toast').hidden=true,4100)}
// Theme order is part of the saved settings format.
const palette=[
 ['#72d6fc','#0c3446'],['#c8b7ff','#2e2349'],['#8ce2bd','#123c33'],['#ffb2b5','#472632'],
 ['#a8d7ff','#202c3a'],['#e3ceae','#3c332a'],['#c4eef4','#294151'],['#a7b6ff','#151e46']
];
let appliedRadius,glass=0,frame=0,cursor,focusGlass;
const shell=$('shell');
// Static contour lines follow the bend of the Flux mark.
for(let i=0;i<30;i++){
 const path=document.createElementNS('http://www.w3.org/2000/svg','path');
 path.setAttribute('d',`M-20 ${245+i*3} C235 ${208-i*4} 360 ${335-i*10} 478 ${125-i*4} S620 ${60+i*2} 720 -45`);
 path.setAttribute('opacity',String(.1+.6*Math.sin(i*Math.PI/30)));
 $('flow').append(path)
}
function hideGlass(){
 cursor=null;cancelAnimationFrame(frame);frame=0;
 focusGlass?.classList.remove('lit');focusGlass=null
}
function drawGlass(){
 frame=0;if(!cursor||!focusGlass)return;
 if(!focusGlass.isConnected){hideGlass();return}
 const rect=focusGlass.getBoundingClientRect();
 const tx=cursor.clientX-rect.left,ty=cursor.clientY-rect.top;
 const x=cursor.x==null?tx:cursor.x+(tx-cursor.x)*.46;
 const y=cursor.y==null?ty:cursor.y+(ty-cursor.y)*.46;
 cursor.x=x;cursor.y=y;
 if(Math.abs(x-tx)+Math.abs(y-ty)>.8)frame=requestAnimationFrame(drawGlass);
 focusGlass.style.setProperty('--beam-x',x+'px');
 focusGlass.style.setProperty('--beam-y',y+'px');
 focusGlass.classList.add('lit')
}
document.addEventListener('pointermove',e=>{
 if(!glass||e.pointerType==='touch')return;
 const target=e.target.closest('dialog,.tabs,#services,.primary,#nav,.splitPanel,.modes>button');
 if(target!==focusGlass){hideGlass();focusGlass=target}
 if(!target)return;
 cursor={clientX:e.clientX,clientY:e.clientY,x:cursor?.x,y:cursor?.y};if(!frame)frame=requestAnimationFrame(drawGlass)
},{passive:true});
document.documentElement.addEventListener('pointerleave',hideGlass);
document.addEventListener('scroll',hideGlass,true);
document.addEventListener('visibilitychange',hideGlass);
window.addEventListener('blur',hideGlass);
function appearance(v){
 const b=document.body, set=(k,x)=>b.style.setProperty('--'+k,x);
 b.classList.toggle('animate',v.Animate&&!reduced.matches);b.classList.toggle('mac',mac);b.classList.toggle('compact',v.Compact);
 if(appliedRadius!==v.Radius){
  appliedRadius=v.Radius;set('radius',v.Radius+'px');
  if(!mac)post('radius',{value:v.Radius});
 }
 const simple=!v.Animate||reduced.matches;
 b.classList.toggle('simple',simple);
 glass=simple?0:v.CursorGlass??32;
 if(!glass)hideGlass();
 set('glass',Math.sqrt(glass/100));
 set('veil',.56+(v.BackgroundTransparency??0)*.003);
 set('opacity',1-(v.BackgroundTransparency??0)/100);
 // Keep labels readable even with a very dark custom accent.
 const rgb=v.Accent.slice(1).match(/../g).map(x=>parseInt(x,16)/255);
 const light=rgb.map(x=>x<=0.04045?x/12.92:((x+.055)/1.055)**2.4);
 set('ink',light[0]*.2126+light[1]*.7152+light[2]*.0722<.35?'color-mix(in srgb,'+v.Accent+' 25%,white)':v.Accent);
 set('font',v.Wide?'Russo,Inter':'Inter');set('accent',v.Accent);
 set('tone',palette[v.Theme][1]);
 set('tint','color-mix(in srgb,var(--tone) '+(85-v.Frost*.5)+'%,rgb(6 9 14 / .52))');
 $('wall').style.filter=['','hue-rotate(45deg)','hue-rotate(-48deg)','hue-rotate(110deg)','grayscale(1) brightness(.42)','grayscale(.85)','grayscale(.6) brightness(1.3)','brightness(.68)'][v.Theme]+' blur('+(simple?0:v.Blur)+'px) brightness('+(v.Light/100)+')';
 for(const [id,bit] of Object.entries({zap:1,happ:2,latency:4,advice:16,services:3}))$(id).hidden=!(v.Mask&bit);
 const pile=$('pile'),latency=$('latency');
 if(v.Mask&32){if(pile.firstElementChild!==latency)pile.prepend(latency)}
 else if(pile.lastElementChild!==latency)pile.append(latency);
 $('chart').hidden=!v.Chart;$('stats').hidden=!v.Stats;
}
function render(){
 appearance(c);
 text('clientName',c.Name);$('clientName').title=c.Name;
 $('automatic').checked=c.AutoPing;text('target',c.Target===3?c.IP:nodes[c.Target]);
 for(const x of document.querySelectorAll('[data-mode]'))x.classList.toggle('selected',x.dataset.mode===mode);
 text('language',locale.toUpperCase());$('language').title=tr('ui.language')+' · '+(languages[c.Language-1]||tr('ui.system_default'));
 for(const x of document.querySelectorAll('[data-mode]'))x.setAttribute('aria-pressed',String(x.dataset.mode===mode));
 $('advice').textContent=preview?tr('ui.sample_data_app_launch_disabled'):tr('ui.your_in_game_ping_may_differ');
 update();plot();
}
let routeBusy=false,checking=false;
function dependency(){
 const reason=status.dependency;
 if(mac||!reason)return;
 const ok=['installed','stopped'].includes(reason);
 const reasons={missing:tr('dependency.proxifyre_is_missing'),installed:tr('dependency.proxifyre_is_running'),stopped:tr('dependency.proxifyre_installed_service_stopped'),unavailable:tr('dependency.couldn_t_check_proxifyre'),service:tr('dependency.proxifyre_service_is_missing'),files:tr('dependency.proxifyre_files_are_missing_or_damaged'),disabled:tr('dependency.proxifyre_service_disabled'),path:tr('dependency.install_proxifyre_in_program_files_proxifyre'),driver:tr('dependency.windows_packet_filter_driver_is_not'),dotnet:tr('dependency.requires_net_framework_4_7_2'),vc:tr('dependency.requires_visual_c_redistributable_x64')};
 for(const id of ['dependency','dependencySettings']){
 const box=$(id);if(!box)continue;
 box.hidden=id==='dependency'&&(ok||c.SkipProxiFyre||nativeHapp()&&!selectedCount());
 if(box.hidden)continue;
 const tag=[reason,checking,locale].join('/');
 if(box.dataset.key===tag)continue;box.dataset.key=tag;
 const home=id==='dependency';
 const content=home?el('details'):el('div');
 content.append(el(home?'summary':'b',reasons[reason]||reasons.unavailable));
 box.replaceChildren(content);
 if(!ok)content.append(el('p',tr('dependency.apps_and_games_without_proxy_settings')));
 const actions=el('div',null,'line');
 if(!ok){const download=button(tr('dependency.download_proxifyre'),()=>post('download'));download.disabled=preview;actions.append(download)}
 const retry=button(checking?tr('dependency.checking'):tr('dependency.check_again'),()=>{checking=true;dependency();post('probe')});retry.disabled=checking||preview;actions.append(retry);
 if(id==='dependency')actions.append(button(tr('dependency.skip'),()=>post('save',{patch:{SkipProxiFyre:true}})));
 content.append(actions)
 }
}
function excluded(path){
 const name=path.split(/[\\/]/).pop().toLowerCase().replace(/\.exe$/,'');
 const list=new Set([...blocked,...c.Games.split(/\r?\n/)].map(x=>x.trim().toLowerCase().replace(/\.exe$/,'')));
 return list.has(name)||(name==='chatgpt-desktop'&&list.has('chatgpt'))
}
function conflict(){
 return (c.BrowserActionId===2&&excluded(c.Browser))||(c.ChatActionId===3&&excluded(c.Chat))||c.Tunnels.some(t=>t.mode===3&&excluded(t.path))
}
function selectedCount(){return (c.Tunnels||[]).filter(t=>t.mode===3).length+Number(c.BrowserActionId===2)+Number(c.ChatActionId===3)}
function switchEngine(stop){
 if(routeBusy||preview)return;setError('');$('stopHome').disabled=true;
 routeBusy=true;updateEngine();post('routing',{stop})
}
function updateEngine(){dependency();
 if(page!=='tunnels'||!$('engineStatus'))return;
 const n=selectedCount(),state=status.routing?.state||'wait',running=['changed','active'].includes(state);
 const same=state==='active'&&n===status.routing?.count;
 const blocked=status.dependency&&!['installed','stopped'].includes(status.dependency);
 const label=blocked?tr('ui.check_tunnel'):{off:tr('ui.off'),active:tr('ui.running'),changed:tr('ui.changes_pending'),foreign:tr('ui.external_rules'),missing:tr('ui.no_service'),wait:tr('dependency.checking')}[state];
 text('engineStatus',tr('ui.system_tunnel')+(routeBusy?tr('ui.applying'):label));
 text('engineHint',status.happ?.tun?tr('split.conflict'):conflict()?tr('ui.verify_apps'):blocked?'':n&&!status.socks?tr('ui.need_proxy'):state==='missing'?tr('ui.install_proxifyre_x64_with_windows_packet'):state==='foreign'?tr('ui.flux_won_t_overwrite_existing_proxifyre'):!n&&running?tr('ui.stop_the_service_to_clear_the'):!n?tr('ui.select_apps_below_listed_games_are'):same&&!status.socks?tr('ui.the_service_is_running_but_socks5'):(tr('ui.selected')+n+' · SOCKS5 · '+(c.TunnelUDP?'TCP + UDP':tr('ui.tcp_only'))+(running&&!same?tr('ui.previous_rules_still_active'):'')));
 $('enableEngine').disabled=!!status.happ?.tun||conflict()||!status.socks||!["installed","stopped"].includes(status.dependency)||routeBusy||!n||['foreign','missing','wait'].includes(state)||preview;
 $('enableEngine').textContent=routeBusy?tr('ui.applying'):n?tr('ui.apply_count').replace('{count}',n):tr('ui.enable');
 $('stopEngine').hidden=!running;$('stopEngine').disabled=routeBusy;
}
let zapCheck=null;
function zapSetup(){
 const box=$('zapOffer'),settings=$('zapDetection'),state=zapCheck?.state;
 const active=status.zap;
 const needsFile=!c.Profile||['changed','broken'].includes(state);
 const label=active?tr('ui.running_label'):({ready:tr('zap.ready'),custom:tr('zap.custom'),found:tr('zap.found'),changed:tr('zap.changed'),broken:tr('zap.broken'),missing:tr('zap.missing')})[state]||tr('ui.live_check');
 text('zapStatus',label);
 const z=$('zapToggle');delete z.dataset.page;delete z.dataset.run;
 if(needsFile){z.dataset.page='zap';z.textContent=state==='missing'&&!active?tr('ui.settings'):tr('ui.pick_profile')}
 else {z.dataset.run=active?'stopZap':'zap';z.textContent=active?tr('ui.disconnect'):tr('ui.enable')}
 z.disabled=z.dataset.busy==='1'||!state&&!active;
 $('zapStatus').classList.toggle('warn',!active&&needsFile);
 const missing=!active&&!zapCheck?.folder&&['missing','broken'].includes(state);
 box.hidden=!(c.Mask&1)||!missing||c.SkipZapret;
 if(!box.hidden&&box.dataset.lang!==locale){
  box.dataset.lang=locale;
  const buttons=el('div',null,'line');
  buttons.append(button(tr('zap.install'),()=>post('zapDownload')),button(tr('zap.already'),()=>show('zap')),button(tr('dependency.skip'),()=>post('save',{patch:{SkipZapret:true}})));
  box.replaceChildren(el('p',tr('zap.offer')),buttons)
 }
 if(page==='zap'&&settings){
  const tag=JSON.stringify([locale,label,state,zapCheck?.folder,needsFile]);if(settings.dataset.tag===tag)return;settings.dataset.tag=tag;
  const summary=el('div',null,'line'),retry=button(tr('dependency.check_again'),()=>{zapCheck=null;zapSetup();post('zapProbe')});
  retry.disabled=!state||preview;
  summary.append(el('b',label,'fill'),retry);settings.replaceChildren(summary);
  if(zapCheck?.folder){const path=el('p',zapCheck.folder,'path');path.tabIndex=0;path.title=zapCheck.folder;settings.append(path)}
  if(missing){const dl=button(tr('zap.install'),()=>post('zapDownload'));dl.disabled=preview;settings.append(el('p',tr('zap.guide')),dl)}
  if(active&&needsFile)settings.append(el('p',tr('zap.needProfile')))
 }
}
function update(){
 updateEngine();
 const live=c.UseHttp?status.http:status.socks;
 const active=status.active&&status.active!=='*'?status.active:'';
 const rule=c.Rules?.[active]||{};
 const tasks=[['ZapGame','Zapret'],['BrowserGame',tr('ui.browser')],['ChatGame','ChatGPT'],['GameWidget',tr('ui.widget')]].filter(([k])=>rule[k]??c[k]).map(([,label])=>label);
 $('modeinfo').hidden=mode==='normal';
 text('modeinfo',mode==='normal'?tr('ui.normal_routes_unchanged'):mode==='auto'&&!active?tr('ui.auto_waiting_for_a_game'):(active||tr('ui.manual_game'))+' · '+(tasks.join(', ')||tr('ui.no_game_tasks')));
 const state=status.routing?.state,liveRules=['active','changed'].includes(state);
 text('apps',tr('ui.apps')+' · '+selectedCount());
 text('route',mac?'':liveRules&&!status.socks?tr('ui.lost'):state==='foreign'?tr('ui.external'):state==='active'&&status.dependency==='installed'?tr('ui.applied'):state==='changed'?tr('ui.previous_rules'):state==='active'?tr('ui.check_tunnel'):selectedCount()?tr('ui.pending'):tr('ui.no_rules'));
 $('route').classList.toggle('warn',liveRules&&!status.socks||state==='changed');
 const useSplit=nativeHapp()&&!liveRules;
 $('routes').querySelector('[data-page]').dataset.page=useSplit?'split':'tunnels';
 if(useSplit){
  text('apps',tr('ui.apps'));
  const network=status.happ;
  text('route',network?.tun?(network.proxy?tr('split.mixed'):tr('split.tun')):network?.proxy?tr('split.proxy'):tr('split.title'));
  $('route').classList.toggle('warn',false)
 }
 $('stopHome').hidden=!liveRules;$('stopHome').disabled=routeBusy;
 if(!mac&&!preview){zapSetup()}else{
 text('zapStatus',status.zap?tr('ui.running_label'):c.Profile?tr('ui.profile_selected_off'):tr('ui.choose_a_profile_in_settings'));
 $('zapStatus').classList.toggle('warn',!status.zap);
 const z=$('zapToggle');z.dataset.run=status.zap?'stopZap':'zap';
 text('zapToggle',status.zap?tr('ui.disconnect'):c.Profile?tr('ui.enable'):tr('ui.pick_profile'));if(!status.zap&&!c.Profile){delete z.dataset.run;z.dataset.page='zap'}else delete z.dataset.page;z.disabled=(mac&&!!status.zap)||z.dataset.busy==='1';
 }
 $('zap').classList.toggle('online',!!status.zap);
 const b=$('connect');
 const needFile=!hasClient&&(!live||c.Kind===0);
 const waiting=c.Kind!==2&&status.socks===undefined;
 text('clientStatus',waiting?tr('ui.live_check'):needFile?tr('ui.missing_client'):c.Kind===2?tr('ui.launch_only'):live?tr('ui.proxy_available'):tr('ui.disconnected'));
 $('clientStatus').classList.toggle('available',!!live);
 b.disabled=waiting||!!b.dataset.action;
 if(!b.dataset.action)text('connect',needFile?(c.Kind===0?tr('ui.choose_happ'):tr('ui.choose_client')):c.Kind===0?(live?tr('ui.disconnect'):connectFailed?tr('ui.retry'):tr('ui.connect')):live?tr('ui.apps'):tr('ui.open'));
 b.onclick=()=>needFile?post('pick',{key:'Happ'}):c.Kind===0?runAction(b,live?'disconnect':'connect'):live?show('tunnels'):runAction(b,'open');
 $('signal').classList.toggle('online',!!live);
 if(live&&status.watching)text('clientStatus',tr('split.watch'));
 if(page==='split'&&$('interface')){
  const tag=JSON.stringify([status.happ,status.routing?.state,status.dependency]);
  if($('interface').dataset.live!==tag){$('interface').dataset.live=tag;showInspection()}
 }
}
function runAction(b,key){
 if(preview){toast(tr('ui.preview_app_launch_disabled'));return}
 if(b.disabled)return;
 setError('');post('run',{key});b.dataset.busy='1';b.disabled=true;
 if(key==='connect'||key==='disconnect'){b.textContent=key==='connect'?tr('ui.connecting'):tr('ui.disconnecting');b.dataset.action=key;return}
 setTimeout(()=>{delete b.dataset.busy;b.disabled=false;update()},1800)
}
function plot(){
 const now=Date.now();historyData=historyData.filter(x=>now-x.t<=60000);
 $('latency').classList.toggle('empty',!historyData.length);
 const values=historyData.flatMap(x=>x.values),sent=historyData.reduce((a,x)=>a+x.sent,0);
 const jit=values.slice(1).reduce((a,v,i)=>a+Math.abs(v-values[i]),0)/Math.max(1,values.length-1);
 const loss=sent?Math.round(1000*(sent-values.length)/sent)/10:0;
 const last=historyData[historyData.length-1],ms=last&&last.values.length?last.avg+tr('ui.ms'):tr('ui.ms_label');
 text('summary',!sent?(c.AutoPing&&c.Mask&4?tr('ui.checking_connection'):tr('ui.manual_mode')):!values.length?tr('ui.no_response'):loss?(c.TcpPing?tr('split.failed'):tr('ui.packet_loss')):jit>15?tr('ui.ping_fluctuating'):values.length>=6?tr('ui.stable_connection'):tr('ui.connected'));
 text('jitter',tr('ui.60_s_jitter')+(values.length>=2?jit.toLocaleString(locale,{minimumFractionDigits:1,maximumFractionDigits:1})+tr('ui.ms'):'—'));
 text('loss',(c.TcpPing?tr('split.failRate'):tr('ui.loss'))+(sent?loss.toLocaleString(locale)+tr('ui.percent'):'—'));text('ms',ms);
 text('result',last?sampleLabel(last):lastSuccess?tr('ui.stale')+' · '+new Date(lastSuccess).toLocaleTimeString(locale):c.AutoPing?tr('ui.waiting_for_a_reading'):tr('ui.select_test_to_check_your_ping'));
 if(c.Widget||status.active)post('widget',{label:'Flux · '+(last?ms:lastSuccess?tr('ui.stale'):ms)+(sent?'  ·  '+loss.toLocaleString(locale)+tr('ui.loss_label'):'')});
 const canvas=$('chart');if(!canvas.clientWidth||document.hidden||page)return;const ink=getComputedStyle($('ms')).color;
 const scale=window.devicePixelRatio||1,W=canvas.clientWidth,H=53;
 canvas.width=W*scale;canvas.height=H*scale;const g=canvas.getContext('2d');g.scale(scale,scale);
 g.fillStyle='#ffffff1a';for(const y of [8,29,50])for(let x=0;x<W;x+=6)g.fillRect(x,y,1,1);
 g.lineWidth=1.8;g.lineJoin='round';
 let prev;const low=Math.min(...values)-3,high=Math.max(...values)+3;
 for(const p of historyData){
  const x=4+(W-8)*(1-(now-p.t)/60000),ok=p.values.length,y=ok?5+42*(high-p.avg)/(high-low):48;
  g.fillStyle=ok?ink:'#ffad72';g.strokeStyle=ink;g.lineWidth=2;
  if(ok&&prev){g.beginPath();g.moveTo(prev.x,prev.y);const mid=(prev.x+x)/2;g.bezierCurveTo(mid,prev.y,mid,y,x,y);g.stroke()}
  g.beginPath();g.arc(x,y,3,0,Math.PI*2);g.fill();prev=ok?{x,y}:null;
 }
}
function sample(p,t=Date.now()){
 if(lastHost!==p.host){historyData=[];lastSuccess=0};lastHost=p.host;
 const avg=Math.round(p.values.reduce((a,b)=>a+b,0)/p.values.length)||0;
 if(p.values.length)lastSuccess=t;historyData.push({...p,t,avg});plot()}
function sampleLabel({t,...p}){return (p.tcp?'TCP · ':'ICMP · ')+({'1.1.1.1':'Cloudflare','8.8.8.8':'Google'}[p.host]||p.host)+' · '+new Date(t).toLocaleTimeString(locale)+(p.values.length?'':p.tcp?' · '+tr('ui.no_response'):tr('ui.no_icmp_response'))
}
function el(tag,content,cls){
 const a=document.createElement(tag);if(content!=null)a.textContent=content;if(cls)a.className=cls;return a
}
function button(title,fn){const b=el('button',title);b.onclick=fn;return b}
function ask(message,accept,label=tr('ui.remove')){
 const dialog=el('dialog',null,'card'),actions=el('div',null,'line');
 actions.append(button(tr('ui.cancel'),()=>dialog.close()),button(label,()=>{dialog.close();accept()}));
 dialog.append(el('p',message),actions);document.body.append(dialog);dialog.onclose=()=>dialog.remove();dialog.showModal()
}
function setError(message){
 const box=$('error');
 text('errorMessage',message);box.hidden=!message;
 (page?$('sheet'):$('home')).insertBefore(box,page?$('actions'):$('pile'));
 if(message&&!page)document.querySelector('main').scrollTop=0;
 fit()
}
function dirty(){return !!stagedKey||stagedProfile||Object.keys(c).some(k=>JSON.stringify(draft[k])!==JSON.stringify(c[k]))}
function leave(next){
 if(hold)return;
 if(!page||!dirty()){next();return}
 const dialog=el('dialog',null,'card'),actions=el('div',null,'line');
 actions.append(button(tr('ui.stay'),()=>dialog.close()),button(tr('ui.discard'),()=>{dialog.close();next()}),button(tr('ui.save'),()=>{dialog.close();saveForm(next)}));
 dialog.append(el('p',tr('ui.save_first')),actions);document.body.append(dialog);dialog.onclose=()=>dialog.remove();dialog.showModal()
}
function saveForm(next){
 if(hold)return;
 const bad=$('form').querySelector('input:invalid');if(bad){const section=bad.closest('details');if(section)section.open=true;bad.focus();setError(tr('ui.range_error').replace('{min}',bad.min).replace('{max}',bad.max));return}
 if(preview){closePanel();return}
 const patch={};for(const k of Object.keys(c))if(stagedKey===k||JSON.stringify(draft[k])!==JSON.stringify(c[k]))patch[k]=draft[k];
 afterSave=next;hold=true;post('save',{patch,createProfile:stagedProfile})
}
function changePage(k){leave(()=>{closePanel();show(k)})}
function stage(key){if(preview){toast(tr('ui.preview_app_launch_disabled'));return}post('stage',{key})}
function editApplication(path,index){
 const app=index===undefined?{path,name:path.split(/[\\/]/).pop().replace(/\.exe$/i,'').slice(0,64),mode:excluded(path)?4:3}:c.Tunnels[index];
 const dialog=el('dialog',null,'card edit'),actions=el('div',null,'line'),name=el('input'),method=el('select');
 name.value=app.name;name.maxLength=64;
 const field=(title,input)=>{const l=el('label',title,'field');l.append(input);return l};
 [tr('ui.http_environment_variables'),'Chromium · HTTP','Chromium · SOCKS5',tr('ui.system_tunnel_label'),tr('ui.disabled')].forEach((label,i)=>method.add(new Option(label,i)));
 method.value=app.mode;
 const warning=el('p',tr('ui.conflict'),'warn');warning.hidden=!excluded(path);
 const save=button(tr('ui.save'),()=>{
 if(!name.value.trim()){name.focus();return}
 post(index===undefined?'addTunnel':'editTunnel',{name:name.value.trim(),path,index,mode:Number(method.value)});dialog.close()
 });
 method.onchange=()=>{save.disabled=excluded(path)&&method.value==='3'};method.onchange();
 if(index!==undefined)actions.append(button(tr('ui.remove'),()=>ask(tr('ui.remove_this_app_from_flux'),()=>{dialog.close();post('removeTunnel',{index,path})})));
 actions.append(button(tr('ui.cancel'),()=>dialog.close()),save);save.className='primary';
 dialog.append(el('h3',tr('ui.edit_app')),el('p',path,'path'),field(tr('ui.name'),name),field(tr('ui.connection_method'),method),warning,actions);
 document.body.append(dialog);dialog.onclose=()=>dialog.remove();dialog.showModal()
}
function addGame(name){
 const names=draft.Games.split(/\r?\n/).map(x=>x.trim()).filter(Boolean);
 if(names.some(x=>x.toLowerCase().replace(/\.exe$/,'')===name.toLowerCase())){toast(tr('ui.game_duplicate'));return}
 draft.Games=[name,...names].join('\n');form();$('form').querySelector('textarea').focus()
}
let inspection=null;
const nativeHapp=()=>!mac&&c.Kind===0;
const appNames=v=>v.DirectApps.split(/\r?\n/).map(x=>x.trim()).filter(Boolean);
const asExe=s=>s.trim().replace(/\.exe$/i,'')+'.exe';
function editDirect(add=[],remove=''){
 const values=new Map(appNames(draft).map(n=>[asExe(n).toLowerCase(),asExe(n)]));
 for(const item of add){
  const name=asExe(item),key=name.toLowerCase();
  if(!/^[\p{L}\p{N}_()+ -][\p{L}\p{N}_.()+ -]*\.exe$/iu.test(name)||name.length>124){setError(tr('split.invalid'));return}
  if(/^(chatgpt(-desktop)?|codex(-app-server)?|happd?|flux|xray|system|svchost|winws2?|proxifyre|sing-box)\.exe$/i.test(name)){setError(tr('split.protected'));return}
  values.set(key,name)
 }
 values.delete(remove.toLowerCase());
 draft.DirectApps=[...values.values()].join('\n');setError('');renderNames()
}
function renderNames(){
 const group=$('directList');if(!group)return;
 group.replaceChildren();
 const selected=appNames(draft);
 text('directCount',tr('split.direct')+' · '+selected.length);
 for(const n of selected){
  const b=button(n,()=>editDirect([],n));b.setAttribute('aria-label',tr('ui.remove')+' '+n);b.title=tr('ui.remove')+' '+n;
  const cross=el('span','×');cross.setAttribute('aria-hidden','true');b.append(cross);group.append(b)
 }
 if(!selected.length)group.append(el('p',tr('split.empty')));
 showInspection()
}
function showInspection(){
 if(page!=='split'||!$('splitHint'))return;
 const view=inspection,report=view?.split,live=status.happ||view;
 const busy=live?.tun||view?.clientRunning;
 const state=report?.state||'setup', saved=!dirty();
 const current=live?.tun?(live.proxy?tr('split.mixed'):tr('split.tun')):live?.proxy?tr('split.proxy'):tr('split.noTun');
 text('interface',!live?tr('ui.live_check'):current+(live.interface?' · '+live.interface:''));
 const lines=$('clientChecks');lines.replaceChildren();
 for(const [key,label] of [['chatgpt','ChatGPT'],['codex','Codex']]){
  const stats=view?.clients?.[key],row=el('div',null,'line');
  row.append(el('span',label,'fill'),el('span',!view?.clients?'—':!stats?tr('split.notRunning'):tr('split.socket').replace('{local}',stats.local).replace('{tcp}',stats.tcp)));
  lines.append(row)
 }
 const warning=['active','changed'].includes(status.routing?.state)||status.dependency==='installed';
 const hint=warning?tr('split.conflict'):!saved?tr('split.unsaved'):!report?tr('split.check'):({setup:tr('split.setup'),format:tr('split.format'),pending:tr('split.pending'),match:tr('split.match')}[state]||tr('split.format')).replace('{count}',report.changes);
 text('splitHint',hint);
 $('splitHint').classList.toggle('warn',warning||state==='format');
 $('applyList').hidden=state!=='pending'||!saved;
 $('undoList').hidden=!report?.canUndo||!saved;
 $('applyList').disabled=preview||!!busy||warning;
 $('undoList').disabled=preview||!!busy;
 $('closeHapp').hidden=!busy||!saved||(state!=='pending'&&!report?.canUndo);
 $('exportList').disabled=!saved||preview||!appNames(c).length;
}
function splitForm(add,grid){
 const strip=el('div',null,'line'),heading=el('b',null,'fill');heading.id='interface';
 const refresh=button(tr('split.refresh'),()=>{inspection=null;showInspection();post('inspect')});refresh.disabled=preview;
 strip.append(heading,refresh);
 const body=el('section',null,'engine splitPanel'),clients=el('div');clients.id='clientChecks';
 body.append(strip,clients,el('p',tr('split.snapshot')));add(body);
 const count=el('h3');count.id='directCount';add(count);
 const group=el('div',null,'directList');group.id='directList';add(group);
 grid(button(tr('ui.game_exe'),()=>stage('Direct')),button(tr('ui.running_apps'),()=>{if(!preview)post('processes')}));
 const entry=el('div',null,'line'),input=el('input',null,'fill');input.placeholder=tr('split.example');input.maxLength=124;input.setAttribute('aria-label',tr('split.example'));
 const addOne=()=>{if(input.value.trim()){editDirect([input.value]);if($('error').hidden)input.value=''}};
 input.onkeydown=e=>{if(e.key==='Enter'){e.preventDefault();addOne()}};
 entry.append(input,button(tr('ui.add'),addOne),button(tr('split.fromGames'),()=>editDirect(draft.Games.split(/\r?\n/).map(s=>s.trim()).filter(Boolean))));add(entry);
 const hint=el('p');hint.id='splitHint';add(hint);
 const controls=el('div',null,'line');
 const apply=button(tr('split.write'),()=>post('splitApply',{undo:false}));apply.id='applyList';
 const undo=button(tr('split.undo'),()=>post('splitApply',{undo:true}));undo.id='undoList';
 controls.append(apply,undo);add(controls);
 const close=el('p',tr('split.close'));close.id='closeHapp';add(close);
 const more=el('details',null,'routeHelp');more.open=false;
 const exportBtn=button(tr('split.export'),()=>post('splitExport'));exportBtn.id='exportList';
 more.append(el('summary',tr('split.guide')),el('p',tr('split.steps')),el('p',tr('split.provider')),exportBtn);
 add(more);
 grid(button(tr('split.launchers'),()=>changePage('tunnels')),button(tr('ui.games'),()=>changePage('games')));
 renderNames()
}

function form(){
 const f=$('form');f.replaceChildren();const nav=$('nav');nav.replaceChildren();text('heading',page==='vpn'&&stagedProfile?tr('ui.new_profile'):names[page]);$('form').oninput=()=>setError('');
 const group=page==='tunnels'&&nativeHapp()?[]:['look','network','system'].includes(page)?['look','network','system']:['vpn','tunnels','split','zap'].includes(page)?['vpn',nativeHapp()?'split':'tunnels','zap']:[];
 nav.hidden=!group.length;
 const labels={split:tr('ui.apps'),look:tr('ui.appearance'),network:tr('ui.monitoring'),system:tr('ui.general'),vpn:tr('ui.vpn_client'),tunnels:tr('ui.tunnels'),zap:'Zapret'};
 $('form').setAttribute('aria-label',labels[page]||names[page]);
 for(const k of group){
 const b=button(labels[k],()=>{if(page!==k)changePage(k);$('nav').querySelector('.selected')?.focus()});
 b.setAttribute('role','tab');b.setAttribute('aria-controls','form');b.setAttribute('aria-selected',String(page===k));b.tabIndex=page===k?0:-1;
 b.classList.toggle('selected',page===k);nav.append(b)}
 $('actions').querySelectorAll('[data-engine]').forEach(x=>x.remove());
 const add=(...items)=>f.append(...items),grid=(...items)=>{let g=el('div',null,'grid');g.append(...items);add(g)},info=t=>add(el('p',t)),head=t=>add(el('h3',t));
 function field(k,title,type='text',opts,ref=draft){
  const item=el('label',null,type==='checkbox'?'':'field');
  const box=el(type==='select'?'select':type==='textarea'?'textarea':'input');
  if(box.tagName==='INPUT')box.type=type;
  if(type==='select')opts.forEach((v,i)=>box.add(new Option(v,i)));
  const titleEl=el('span',title);if(type==='number')box.required=true;
  if(type==='checkbox'){box.checked=!!ref[k];item.append(box,titleEl)}
  else{if(opts&&type!=='select'){box.min=opts[0];box.max=opts[1]}
   box.value=ref[k]??'';if(k.endsWith('Button')&&!box.value)box.value=tr('ui.open');item.append(titleEl,box);
   if(type==='text')box.maxLength=48;
  }
  const showValue=()=>{if(type==='range')titleEl.textContent=title+'  ·  '+box.value+(['Radius','Blur'].includes(k)?tr('ui.pixels'):tr('ui.percent'))};
  showValue();
  box.oninput=()=>{ref[k]=type==='checkbox'?box.checked:['range','number','select'].includes(type)?Number(box.value):box.value;
  showValue();
  if(page==='look')appearance(draft)};
  return item
 }
 const check=(k,t,ref)=>field(k,t,'checkbox',null,ref),sel=(k,t,v)=>field(k,t,'select',v),num=(k,t,min,max,ref)=>field(k,t,'number',[min,max],ref);
 function file(k,t){
 const row=el('div',null,'line');const txt=el('p',draft[k]||tr('ui.no_file_selected'),'path');txt.title=txt.textContent;txt.tabIndex=0;
 row.append(txt,button(tr('ui.browse'),()=>stage(k)),button(tr('ui.remove'),()=>{draft[k]='';form()}));head(t);add(row)
 }
 if(page==='look'){
 const colors=el('div',null,'palette'),accent=field('Accent',tr('ui.accent_color'),'color');
 colors.setAttribute('role','group');colors.setAttribute('aria-label',tr('ui.theme'));
 const themeName=el('span',themes[draft.Theme]);
 const title=el('div',null,'line');title.append(el('b',tr('ui.theme'),'fill'),themeName);
 palette.forEach(([ink,tone],idx)=>{
  const swatch=button('',()=>{
   draft.Theme=idx;draft.Accent=ink;accent.querySelector('input').value=ink;
   themeName.textContent=themes[idx];
   for(const b of colors.children)b.setAttribute('aria-pressed',String(b===swatch));
   appearance(draft)
  });
  swatch.setAttribute('aria-label',themes[idx]);swatch.title=themes[idx];
  swatch.setAttribute('aria-pressed',String(idx===draft.Theme));
  swatch.style.setProperty('--swatch',tone);swatch.style.setProperty('--sample',ink);colors.append(swatch)
 });
 add(title,colors,accent);
 grid(check('Wide',tr('ui.wide_headings')),check('Compact',tr('ui.compact_window')),check('Animate',tr('ui.smooth_transitions')),check('Pinned',tr('ui.always_on_top')));
 file('Wallpaper',tr('ui.wallpaper'));
 grid(field('Light',tr('ui.brightness'),'range',[20,100]),field('Blur',tr('ui.background_blur'),'range',[0,35]));head(tr('ui.surface'));grid(field('Frost',tr('ui.card_transparency'),'range',[0,100]),field('BackgroundTransparency',tr('ui.background_transparency'),'range',[0,100]));
 grid(...(mac?[]:[field('Radius',tr('ui.corner_radius'),'range',[14,56])]),field('CursorGlass',tr('ui.cursor_glow'),'range',[0,100]));
 head(tr('ui.home'));
 grid(...['Zapret',tr('ui.vpn_client'),tr('ui.ping'),'',tr('ui.tips'),tr('ui.show_ping_first')].flatMap((s,i)=>{if(!s)return [];const a=check('',s,{'':draft.Mask&(1<<i)});a.firstChild.oninput=e=>{draft.Mask=e.target.checked?draft.Mask|1<<i:draft.Mask&~(1<<i);appearance(draft)};return a}))
 add(button(tr('ui.clear_look'),()=>{for(const key of Object.keys(lookDefaults))if(!['Format','TickRate','Stats','Chart'].includes(key))draft[key]=lookDefaults[key];draft.Wallpaper='';appearance(draft);form();toast(tr('ui.theme_reset_note'))}))
 }else if(page==='network'){
 add(check('TcpPing',tr('split.tcp')));info(tr('split.tcpHint'));grid(check('AutoPing',tr('ui.auto_ping')),check('Chart',tr('ui.last_minute')),check('Stats',tr('ui.jitter_and_packet_loss')),check('Widget',tr('ui.mini_widget')));
 const target=sel('Target',tr('ui.ping_target'),nodes),address=field('IP',tr('ui.custom_server_ipv4'));address.hidden=draft.Target!==3;target.onchange=()=>address.hidden=draft.Target!==3;add(target,address);
 grid(num('TickRate',tr('ui.interval_s'),5,300),num('Samples',tr('ui.requests_per_test'),1,10),num('Timeout',tr('ui.timeout_ms'),100,5000),check('GameWidget',tr('ui.in_game_widget')));
 info(tr('ui.starting_a_game_won_t_start'))
 }else if(page==='system'){
 add(sel('Language',tr('ui.language'),[tr('ui.system_default'),...languages]));add(check('Tray',tr('ui.minimize_to_tray')));if(c.Kind!==0)add(check('AutoOpen',tr('ui.start_client_with_flux')));
 info(tr('ui.tray_help'));
 head(tr('ui.transfer_appearance'));grid(button(tr('ui.export_json'),()=>post('export')),button(tr('ui.import_json'),()=>leave(()=>{closePanel();post('import')})));

 }else if(page==='vpn'){
 info(tr('ui.connection_intro'));
 if(!stagedProfile){
 const list=el('select');list.setAttribute('aria-label',tr('ui.profile_list'));list.add(new Option(c.Name,0));c.Others.forEach((v,i)=>list.add(new Option(v.Name,i+1)));
 list.onchange=()=>{const index=+list.value-1;list.value=0;if(index>=0)leave(()=>{closePanel();post('vpn',{mode:'select',index});show('vpn')})};
 const row=el('div',null,'line');row.append(list,button(tr('ui.add'),()=>leave(()=>{show('vpn');stagedProfile=true;Object.assign(draft,{Name:'VPN '+(c.Others.length+2),Happ:'',Kind:1,SocksPort:10808,HttpPort:10809,UseHttp:false,AutoOpen:false});form();$('form').querySelector('input').select()})));
 if(c.Others.length)row.append(button(tr('ui.delete'),()=>leave(()=>ask(tr('ui.profile_remove').replace('{name}',c.Name),()=>{closePanel();post('vpn',{mode:'remove',index:0})}))));add(row)
 }
 const kind=sel('Kind',tr('ui.client'),['Happ',tr('ui.other_local_proxy'),tr('ui.launch_only')]);
 grid(field('Name',tr('ui.profile_name')),kind);
 file('Happ',tr('ui.vpn_client_label'));
 const extra=el('details',null,'routeHelp');extra.hidden=draft.Kind===2;kind.onchange=()=>{
 extra.hidden=draft.Kind===2;
 if(extra.hidden){for(const [i,key] of ['SocksPort','HttpPort'].entries()){
 const input=extra.querySelectorAll('input')[i];if(!input.validity.valid){draft[key]=c[key];input.value=c[key]}
 }}
};
 const ports=el('div',null,'grid');ports.append(num('SocksPort','SOCKS5',1,65535),num('HttpPort','HTTP',1,65535));
 extra.append(el('summary',tr('ui.advanced')),ports,check('UseHttp',tr('ui.use_http_instead_of_socks5_for')));add(extra);
 if(!stagedProfile&&hasClient&&draft.Happ===c.Happ){const open=el('button',tr('ui.open_label')+c.Name);open.dataset.run='open';add(open)}
 if(!mac){const box=el('section',null,'engine dependency');box.id='dependencySettings';
 const tools=el('details',null,'routeHelp');tools.append(el('summary',tr('ui.proxy_tools')),box);add(tools);dependency()}
 if(nativeHapp()&&!stagedProfile){add(check('ReconnectHapp',tr('split.reconnect')));info(tr('split.retryHint'))}
 }else if(page==='split'){
 splitForm(add,grid)
 }else if(page==='tunnels'){
 if(nativeHapp())add(button(tr('split.back'),()=>changePage('split')));
 const action=(title,key)=>{const a=el('button',title);a.dataset.run=key;return a};
 if(!mac){
  const summary=el('section',null,'engine');
  const title=el('b');title.id='engineStatus';
  const details=el('p');details.id='engineHint';
  const controls=el('div',null,'line');
  for(const [id,title,stop] of [['enableEngine',tr('ui.apply'),false],['stopEngine',tr('ui.stop'),true]]){
   const b=button(title,()=>switchEngine(stop));b.id=id;if(!stop)b.className='primary';controls.append(b)
  }
  controls.dataset.engine='1';$('actions').append(controls);summary.append(title,details);add(summary);const box=el('section',null,'engine dependency');box.id='dependencySettings';add(box);dependency();
 }
 const row=(name,key,label,config,enabled,toggle,disabled=false)=>{
  const box=el('div',null,'line tunnel');
  if(!mac){
   const pick=el('input');pick.type='checkbox';pick.checked=enabled;
   pick.setAttribute('aria-label',tr('ui.system_tunnel')+name);
   pick.onchange=()=>{pick.disabled=true;toggle(pick.checked)};box.append(pick)
  }
  const n=el('b',name,'fill');n.title=name;n.tabIndex=0;
  const file=key.startsWith('tunnel:')?c.Tunnels[+key.split(':')[1]].path:c[key==='browser'?'Browser':'Chat'];
  const conflictHere=!mac&&file&&excluded(file);
  if(conflictHere){const wrap=el('div',null,'fill');wrap.append(n,el('p',tr('ui.conflict'),'warn'));box.append(wrap);if(!enabled&&!mac)box.querySelector('input').disabled=true}
  const launch=action(label,key);launch.disabled=disabled||(enabled&&conflictHere);
  if(!conflictHere)box.append(n);box.append(launch);
  const gear=button('⚙',config);gear.setAttribute('aria-label',tr('ui.configure')+name);box.append(gear);add(box);
 };
 const built=(id,label,system)=>{
  const field=id+'ActionId',which=id.toLowerCase(),active=c[field]===system;
  row(label,which,c[id+'Button']?c[id+'Button']:tr('ui.open'),()=>show(which),active,on=>{
   if(on&&!c[id]){toast(tr('ui.choose_the_app_file_first'));show(which);return}
   const previous=id+'BeforeTunnel';
   post('save',{patch:on?{[field]:system,[previous]:c[field]}:{[field]:c[previous]??0}})
  })
 };
 built('Browser',tr('ui.browser'),2);built('Chat','ChatGPT',3);
 if(!mac){
 c.Tunnels.forEach((t,index)=>{
 row(t.name,'tunnel:'+index,tr('ui.open'),()=>editApplication(t.path,index),t.mode===3,on=>post('editTunnel',{...t,index,mode:on?3:4}),t.mode===4)
 });
 add(button(tr('ui.add_app'),()=>stage('Tunnel')));
 const option=(k,label)=>{const a=check(k,label,{[k]:c[k]});a.firstChild.onchange=e=>post('save',{patch:{[k]:e.target.checked}});return a};
 grid(option('TunnelUDP',tr('ui.route_udp')),option('TunnelAuto',c.Kind===0?tr('ui.start_with_happ'):tr('ui.start_with_flux')));
 add(button(tr('ui.game_exclusions'),()=>show('games')));
 const help=el('details',null,'routeHelp');
 help.append(el('summary',tr('ui.how_it_works')),
 el('p',tr('ui.choose_an_exe_select_enable_and')),
 el('p',tr('ui.use_proxy_mode_in_happ_with')),
 el('p',tr('ui.turning_off_the_system_tunnel_restores')));
 add(help);updateEngine();
 }
 }else if(page==='zap'){
 if(!mac&&!preview){const section=el('section',null,'engine splitPanel');section.id='zapDetection';add(section);zapSetup()}
 file('Profile',mac?tr('ui.local_executable'):tr('ui.bat_or_cmd_profile'));
 if(!mac)add(check('RequireFilter',tr('ui.check_that_game_filter_is_off')),check('Elevated',tr('ui.request_administrator_access')));
 if(!mac)info(tr('ui.scope'));info(mac?tr('ui.mac_doesn_t_support_windows_batch'):tr('ui.flux_checks_the_selected_file_s'))
 }else if(page==='browser'||page==='chat'){
 add(button(tr('ui.tunnels_label'),()=>changePage('tunnels')));
 const chat=page==='chat',k=chat?'Chat':'Browser';
 add(field(k+'Button',tr('ui.button_label')),sel(k+'ActionId',tr('ui.action'),chat?[mac?tr('ui.app_system_route'):tr('ui.windows_app_via_http'),tr('ui.website_via_proxy'),tr('ui.website_without_a_browser_proxy'),...(!mac?[tr('ui.system_tunnel_label')]:[])]:[tr('ui.separate_profile_via_proxy'),tr('ui.separate_profile_without_proxy'),...(!mac?[tr('ui.system_tunnel_label')]:[])]));
 file(k,chat?tr('ui.chatgpt_app'):tr('ui.chromium_browser'));
 const hint=el('p');const setHint=()=>hint.textContent=chat&&[0,3].includes(draft.ChatActionId)?tr('ui.app_hint'):tr('ui.browser_hint');f.querySelector('select').onchange=setHint;setHint();add(hint)
 }else if(page==='games'){
 head(tr('ui.game_direct'));info(nativeHapp()?tr('split.gameHint'):tr('ui.games_explained'));if(nativeHapp())add(button(tr('split.title'),()=>changePage('split')));
 if(!mac)grid(button(tr('ui.game_exe'),()=>stage('Game')),button(tr('ui.running_apps'),()=>post('processes')));
 add(field('Games',tr('ui.process_names_one_per_line'),'textarea'));
 head(tr('ui.game_automation'));grid(check('AutoMode',tr('ui.auto_mode_on_startup')),num('Delay',tr('ui.exit_delay_s'),0,180));
 head(tr('ui.when_a_game_starts'));grid(check('ZapGame',tr('ui.start_zapret')),check('BrowserGame',tr('ui.open_browser')),check('ChatGame',tr('ui.open_chatgpt')),check('GameWidget',tr('ui.show_widget')));
 const list=el('select');list.add(new Option(tr('ui.customize_a_game'),''));draft.Games.split(/\r?\n/).map(x=>x.trim()).filter(Boolean).forEach(n=>list.add(new Option(n,n)));
 const area=el('div',null,'grid');add(list,area);list.onchange=()=>{area.replaceChildren();const k=list.value;if(!k)return;
 const rule=Object.hasOwn(draft.Rules,k)?draft.Rules[k]:Object.fromEntries(['ZapGame','BrowserGame','ChatGame','GameWidget','TickRate'].map(n=>[n,draft[n]]));
 area.append(check('ZapGame','Zapret',rule),check('BrowserGame',tr('ui.browser'),rule),check('ChatGame','ChatGPT',rule),check('GameWidget',tr('ui.widget'),rule),num('TickRate',tr('ui.interval_s_label'),5,300,rule),button(tr('ui.use_global_settings'),()=>{delete draft.Rules[k];list.value='';area.replaceChildren()}));
 area.oninput=()=>{Object.defineProperty(draft.Rules,k,{value:rule,writable:true,configurable:true,enumerable:true})};
 };info(tr('ui.game_rules_note'))
 }else{
 info(tr('ui.help_client'));info(tr('ui.help_port'));info(tr('ui.help_rules'));head('Flux · 2.1.0');info(tr('ui.flux_stores_its_settings_separately_manage'));
 info(tr('ui.flowseal_maintains_zapret_discord_youtube_bol'));info(tr('ui.inter_and_russo_one_sil_ofl'))
 }
 $('apply').hidden=page==='help'||page==='tunnels';text('cancel',$('apply').hidden?tr('ui.close'):tr('ui.cancel'));$('formScroll').scrollTop=0;fit()
}
// Measure intrinsic content, including the hidden part of a scrolling sheet.
let fitFrame=0,lastFit='';
function fit(){
 if(fitFrame)return;
 fitFrame=requestAnimationFrame(()=>{
  fitFrame=0;
  if(!c.Name)return;
  const small=document.body.classList.contains('compact');
  const main=document.querySelector('main'),css=getComputedStyle(main);
  const sheet=$('sheet'),layout=getComputedStyle(sheet);
  const blocks=[...sheet.children].filter(x=>!x.hidden);
  const height=Math.ceil(page
   ? blocks.reduce((sum,node)=>sum+(node===$('formScroll')?$('form'):node).offsetHeight,0)
      +parseFloat(layout.paddingTop)+parseFloat(layout.paddingBottom)+(blocks.length-1)*parseFloat(layout.rowGap)+4
   : document.querySelector('header').offsetHeight+$('home').offsetHeight+parseFloat(css.paddingTop)+parseFloat(css.paddingBottom)+2);
  const key=[small,height,devicePixelRatio].join('/');
  if(key!==lastFit){lastFit=key;post('size',{small,height})}
 })
}
const dimensions=new ResizeObserver(fit);
for(const el of [document.querySelector('header'),$('home'),$('sheet'),$('form'),$('nav')])dimensions.observe(el);
document.fonts.ready.then(fit);
// A small static displacement map bends only the backdrop at the glass edge.
function lensMap(){
 const map=document.createElement('canvas');map.width=256;map.height=96;
 const ctx=map.getContext('2d'),img=ctx.createImageData(256,96);
 for(let y=0;y<96;y++)for(let x=0;x<256;x++){
  const i=4*(y*256+x);
  img.data[i]=128+110*(Math.exp(-x/2)-Math.exp((x-255)/2));
  img.data[i+1]=128+110*(Math.exp(-y/3)-Math.exp((y-95)/3));
  img.data[i+3]=255
 }
 ctx.putImageData(img,0,0);$('optics').setAttribute('href',map.toDataURL())
}
if(CSS.supports('backdrop-filter','url(#lens)'))lensMap();
function show(k){
 if(!page)returnFocus=document.activeElement;
 stagedKey='';stagedProfile=false;setError('');shell.classList.toggle('editLook',k==='look');
 document.querySelector('main').inert=true;document.querySelector('header').inert=true;
 if(k==='zap'&&!mac&&!preview)post('zapProbe');
 if(k==='split'){
 inspection=preview?{tun:true,proxy:true,interface:'happ-xray',split:{state:'setup'},clients:{chatgpt:{local:2,tcp:1},codex:{local:1,tcp:0}}}:null;
 if(!preview)post('inspect')
 }
 hideGlass();if(!mac&&['vpn','tunnels','split'].includes(k))post('probe');page=k;draft=JSON.parse(JSON.stringify(c));$('overlay').hidden=false;form();$('heading').focus()}
function closePanel(next=c){
 hideGlass();
 if(page){post('discard');setError('')}
 page='';stagedKey='';stagedProfile=false;shell.classList.remove('editLook');$('overlay').hidden=true;
 document.querySelector('main').inert=false;document.querySelector('header').inert=false;
 appearance(next);plot();returnFocus?.focus({preventScroll:true});fit()
}
$('stopHome').onclick=()=>switchEngine(true);
$('dismiss').onclick=()=>setError('');
$('nav').onkeydown=e=>{
 if(!['ArrowLeft','ArrowRight','End','Home'].includes(e.key))return;
 e.preventDefault();const tabs=[...$('nav').children],index=tabs.indexOf(e.target);
 tabs[e.key==='Home'?0:e.key==='End'?tabs.length-1:(index+tabs.length+(e.key==='ArrowRight'?1:-1))%tabs.length].click()
};
reduced.onchange=()=>appearance(page?draft:c);
function processDialog(names){
 const d=el('dialog',null,'card edit'),list=el('select');
 list.setAttribute('aria-label',tr('ui.choose_process'));list.size=9;
 for(const n of names)list.add(new Option(n,n));
 const add=()=>{if(list.value){if(page==='split')editDirect([list.value]);else addGame(list.value);d.close()}};
 list.ondblclick=add;list.onkeydown=e=>{if(e.key==='Enter')add()};
 const controls=el('div',null,'line');controls.append(button(tr('ui.cancel'),()=>d.close()),button(tr('ui.add'),add));
 d.append(el('h3',tr('ui.choose_process')),list,controls);document.body.append(d);d.onclose=()=>d.remove();d.showModal()
}
window.receive=m=>{
 if(m.trayPage&&!document.querySelector('dialog[open]'))changePage(m.trayPage);
 if(m.zapCheck){zapCheck=m.zapCheck;update()}
 if(m.requestClose){
  const blocked=document.querySelector('dialog[open]');
  if(m.trayQuit&&(blocked||page&&dirty()))post('reveal');
  if(!blocked)leave(()=>post('close'))
 }
 if(m.inspect&&page==='split'){inspection=m.inspect;showInspection()}
 if(m.processes&&['games','split'].includes(page))processDialog(m.processes);
 if(m.picked&&page){
 if(m.picked==='Direct'&&page==='split')editDirect([m.path.split(/[\\/]/).pop()]);
 else if(m.picked==='Game')addGame(m.path.split(/[\\/]/).pop().replace(/\.exe$/i,''));
 else if(m.picked==='Tunnel')editApplication(m.path);
 else {stagedKey=m.picked;draft[m.picked]=m.path;form()}
 }
 if(m.finished==='connect'){connectFailed=!!m.failed;update()}
 if(['connect','disconnect'].includes(m.finished)&&!m.failed){delete status.http;delete status.socks}

 if((['connect','disconnect','browser','chat'].includes(m.finished)||m.finished?.startsWith('tunnel:'))&&!mac)post('probe');if(m.finished&&$('connect').dataset.action===m.finished){const b=$('connect');delete b.dataset.busy;delete b.dataset.action;b.disabled=false;update()}
 if(m.routeDone){post('probe');routeBusy=false;update()}if(m.note){if(m.failed)setError(m.note);else{setError('');toast(m.note)}}
 if(m.failure){hold=false;savedPending=false;afterSave=null;$('automatic').checked=c.AutoPing;if(page==='tunnels'){draft=structuredClone(c);form()}setError(m.failure)}
 if(m.saved)setError('');if(m.saved&&!mac&&['vpn','tunnels','chat','browser'].includes(page))post('probe');
 if(m.saved&&hold)savedPending=true;
 if(m.config){
 const old=c;c=m.config;
 if(old.Profile!==undefined&&(old.Profile!==c.Profile||old.Fingerprint!==c.Fingerprint))zapCheck=null;
 if(page==='split'&&c.Kind!==0)closePanel();
 const clientChange=['Kind','Happ','UseHttp','SocksPort','HttpPort','Name'].some(k=>old[k]!==c[k]);
 if(clientChange){delete status.http;delete status.socks;connectFailed=false}
 if(clientChange||['Tunnels','BrowserActionId','ChatActionId','Games','TunnelUDP','Chat','Browser'].some(k=>JSON.stringify(old[k])!==JSON.stringify(c[k]))){
 if(status.routing?.state==='active')status.routing.state='changed'
 }
 hasClient=m.hasClient??!!c.Happ;lookDefaults=m.lookDefaults||{};blocked=(m.blocked||'').split(' ').filter(Boolean);localize(m);mac=m.mac;mode=m.mode;preview=m.preview;
 if(old.TcpPing!==c.TcpPing||old.IP!==c.IP||old.Target!==c.Target||!c.AutoPing&&old.AutoPing){historyData=[];lastSuccess=0}
 $('wall').style.backgroundImage=m.wallpaper?'url('+m.wallpaper+')':'';
 render();if(savedPending){
 savedPending=false;hold=false;const next=afterSave;afterSave=null;closePanel();if(next)next()
 }
 if(page){let changed=false;for(const k of Object.keys(c))if(JSON.stringify(old[k])!==JSON.stringify(c[k])){draft[k]=JSON.parse(JSON.stringify(c[k]));changed=true}if(changed){
 const scroll=$('formScroll'),top=scroll.scrollTop;
 const added=page==='tunnels'&&c.Tunnels.length>old.Tunnels.length;
 form();scroll.scrollTop=added?scroll.scrollHeight:top;
 }appearance(draft)}fit();
 if(preview){status={http:true,socks:true};update();[26,23,24,28,26,30,27,24,27,25,26,24].forEach((v,i)=>sample({host:'1.1.1.1',values:[v-1,v,v+1],sent:3},Date.now()-55000+i*5000))}
 }
 if(m.probe){if(checking)toast(tr('ui.check_done'));checking=false;status.dependency=m.probe;status.routing=m.routing;update();showInspection()}
 if(m.status){const previous=status.routing?.state;status={dependency:status.dependency,...m.status};if(!mac&&previous&&previous!==status.routing?.state&&!preview)post('probe');update()}
 if(m.ping)sample(m.ping)
};
document.addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;const d=b.dataset;
 if(d.page)show(d.page);if(d.mode)post('mode',{key:d.mode});if(d.cmd)post(d.cmd);if(d.run)runAction(b,d.run)});
$('apply').onclick=()=>saveForm(page==='split'?()=>{show('split');toast(tr('split.saved'))}:null);
$('cancel').onclick=()=>leave(()=>closePanel());
$('automatic').onchange=e=>post('save',{patch:{AutoPing:e.target.checked}});
$('grip').onmousedown=e=>{if(e.button===0)post('drag')};
document.addEventListener('keydown',e=>{if(!page||document.querySelector('dialog[open]'))return;
 if(e.key==='Escape'){e.preventDefault();$('cancel').click()}
 if(e.key==='Tab'){
 const items=[...$('sheet').querySelectorAll('button:enabled,input:enabled,textarea,select,summary,[tabindex="0"]')].filter(n=>n.tabIndex>=0&&n.getClientRects().length);
 if(!items.length)return;
 if(e.shiftKey&&[items[0],$('heading')].includes(document.activeElement)){e.preventDefault();items.at(-1).focus()}
 else if(!e.shiftKey&&document.activeElement===items.at(-1)){e.preventDefault();items[0].focus()}
 }});
document.addEventListener('contextmenu',e=>{if(!e.target.matches('input,textarea'))e.preventDefault()});
window.addEventListener('resize',()=>{if(c.Name){plot();fit()}});
let dragged='';
for(const id of ['services','latency']){const card=$(id);card.draggable=true;card.ondragstart=e=>{dragged=id;e.dataTransfer.setData('text/plain',id)};card.ondragover=e=>e.preventDefault();card.ondrop=e=>{e.preventDefault();if(dragged&&dragged!==id)post('save',{patch:{Mask:c.Mask^32}});dragged=''};card.ondragend=()=>dragged=''}
setInterval(()=>{if(historyData.length&&!document.hidden&&!page)plot()},1000);post('init');

