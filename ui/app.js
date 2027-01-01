'use strict';
const $=id=>document.getElementById(id), post=(cmd,extras={})=>window.ipc.postMessage(JSON.stringify({cmd,...extras}));
let c={}, draft={}, mode='normal', mac=false, status={}, page='', preview=false, toastTimer, historyData=[], lastHost='', lastResult='', hold=false;
const names={tunnels:'Туннели',look:'Настройки',network:'Настройки',system:'Настройки',vpn:'Подключения',zap:'Zapret',browser:'Кнопка браузера',chat:'Кнопка ChatGPT',games:'Список игр',help:'О проекте'};
const themes=['Океан','Ирис','Мята','Роза','Обсидиан','Титан','Иней','Полночь'],nodes=['Интернет · авто','Cloudflare','Google','Свой IPv4'];
const text=(id,val)=>$(id).textContent=val;
function toast(msg){text('toast',msg);$('toast').hidden=false;clearTimeout(toastTimer);toastTimer=setTimeout(()=>$('toast').hidden=true,4100)}
let appliedRadius, glass=0, frame=0, cursor;
const shell=$('shell');
function hideGlass(){
 cursor=null;cancelAnimationFrame(frame);frame=0;shell.classList.remove('tracking')
}
function drawGlass(){
 frame=0;
 if(!cursor||!glass)return;
 const rect=shell.getBoundingClientRect();
 shell.style.setProperty('--cx',cursor.clientX-rect.left+'px');
 shell.style.setProperty('--cy',cursor.clientY-rect.top+'px');
 shell.classList.add('tracking')
}
shell.addEventListener('pointermove',e=>{
 if(!glass||e.pointerType==='touch')return;
 cursor=e;if(!frame)frame=requestAnimationFrame(drawGlass)
});
shell.addEventListener('pointerleave',hideGlass);
window.addEventListener('blur',hideGlass);
function appearance(v){
 const b=document.body, set=(k,x)=>b.style.setProperty('--'+k,x);
 b.classList.toggle('animate',v.Animate);b.classList.toggle('mac',mac);b.classList.toggle('compact',v.Compact);
 if(appliedRadius!==v.Radius){
  appliedRadius=v.Radius;set('radius',v.Radius+'px');
  if(!mac)post('radius',{value:v.Radius});
 }
 glass=v.CursorGlass??32;
 if(!glass)hideGlass();
 set('glass',glass/100);
 set('opacity',1-(v.BackgroundTransparency??0)/100);
 set('font',v.Wide?'Russo,Inter':'Inter');set('accent',v.Accent);
 set('tint','rgba(11,14,20,'+(.95-v.Frost*.006)+')');
 $('wall').style.filter=['','hue-rotate(45deg)','hue-rotate(-48deg)','hue-rotate(110deg)','grayscale(1) brightness(.42)','grayscale(.85)','grayscale(.6) brightness(1.3)','brightness(.68)'][v.Theme]+' blur('+v.Blur+'px) brightness('+(v.Light/100)+')';
 for(const [id,bit] of Object.entries({zap:1,happ:2,latency:4,advice:16,services:3}))$(id).hidden=!(v.Mask&bit);
 $('latency').style.order=v.Mask&32?-1:1;
 $('chart').hidden=!v.Chart;$('stats').hidden=!v.Stats;
}
function render(){
 appearance(c);text('platform',mac?'macOS':'Windows');
 text('clientName',c.Name);
 $('automatic').checked=c.AutoPing;text('target',c.Target===3?c.IP:nodes[c.Target]);
 for(const x of document.querySelectorAll('[data-mode]'))x.classList.toggle('selected',x.dataset.mode===mode);
 text('route','Сеть');
 $('advice').textContent=preview?'Демонстрационные данные · программы не запускаются':'Пинг контрольного узла может отличаться от задержки в игре.';
 update();plot();
}
let routeBusy=false;
function selectedCount(){return (c.Tunnels||[]).filter(t=>t.mode===3).length+Number(c.BrowserActionId===2)+Number(c.ChatActionId===3)}
function switchEngine(stop){
 if(routeBusy||preview)return;
 routeBusy=true;updateEngine();post('routing',{stop})
}
function updateEngine(){
 if(!$('engineStatus'))return;
 const n=selectedCount(),state=status.routing?.state||'wait',running=['changed','active'].includes(state);
 const same=state==='active'&&n===status.routing?.count;
 const label={off:'Выключен',active:'Работает',changed:'Есть изменения',foreign:'Внешние правила',missing:'Нет службы',wait:'Проверка…'}[state];
 text('engineStatus','Системный туннель · '+(routeBusy?'Применение…':label));
 text('engineHint',state==='missing'?'Установите ProxiFyre x64 с Windows Packet Filter.':state==='foreign'?'Flux не заменяет существующие правила ProxiFyre.':!n&&running?'Остановите службу, чтобы снять предыдущие правила.':!n?'Выберите приложения ниже. Игры из списка исключены.':same&&!status.socks?'Служба работает, но SOCKS5 недоступен.':('Выбрано: '+n+' · SOCKS5 · '+(c.TunnelUDP?'TCP + UDP':'только TCP')+(running&&!same?' · действуют старые правила':'')));
 $('enableEngine').disabled=routeBusy||!n||['foreign','missing','wait'].includes(state)||preview;
 $('enableEngine').textContent=running?'Применить':'Включить';
 $('stopEngine').hidden=!running;$('stopEngine').disabled=routeBusy;
}
function update(){
 updateEngine();
 const live=c.UseHttp?status.http:status.socks;
 text('modeinfo',mode==='normal'?'Обычный режим · маршруты без изменений':mode==='play'?'Игровой режим · активен':status.active?'Авто · '+status.active:'Авто · жду запуска игры');
 text('zapStatus',status.zap?'Запущен':c.Profile?'Профиль выбран · выключен':'Выберите профиль в настройках');
 $('zapStatus').classList.toggle('warn',!status.zap);
 const z=$('zapToggle');z.dataset.run=status.zap?'stopZap':'zap';
 text('zapToggle',status.zap?'Отключить':'Включить');z.disabled=(mac&&!!status.zap)||z.dataset.busy==='1';
 const b=$('connect');
 text('clientStatus',status.routing?.state==='changed'?'Примените изменения':status.routing?.state==='active'&&status.socks?'Туннель активен':c.Kind===2?'Только запуск':live?'Прокси доступен':'Нет подключения');
 if(!b.dataset.action)text('connect',c.Kind===0?(live?'Отключить':'Подключить'):live?'Туннели':'Открыть');
 b.onclick=()=>c.Kind===0?runAction(b,live?'disconnect':'connect'):live?show('tunnels'):runAction(b,'open');
 $('signal').style.background=live?'var(--accent)':'#aaa';
}
function runAction(b,key){
 if(preview){toast('Предпросмотр · запуск отключён');return}
 if(b.disabled)return;
 post('run',{key});b.dataset.busy='1';b.disabled=true;
 if(key==='connect'||key==='disconnect'){b.textContent=key==='connect'?'Подключение…':'Отключение…';b.dataset.action=key;return}
 setTimeout(()=>{delete b.dataset.busy;b.disabled=false;update()},1800)
}
function plot(){
 const now=Date.now();historyData=historyData.filter(x=>now-x.t<=60000);
 const values=historyData.flatMap(x=>x.values),sent=historyData.reduce((a,x)=>a+x.sent,0);
 const jit=values.slice(1).reduce((a,v,i)=>a+Math.abs(v-values[i]),0)/Math.max(1,values.length-1);
 const loss=sent?Math.round(1000*(sent-values.length)/sent)/10:0;
 const last=historyData[historyData.length-1],ms=last&&last.values.length?last.avg+' мс':'— мс';
 text('summary',!sent?(c.AutoPing&&c.Mask&4?'Проверка сети':'Ручной режим'):!values.length?'Нет ответа':loss?'Есть потери':jit>15?'Пинг меняется':values.length>=6?'Сеть стабильна':'Есть связь');
 text('jitter','60 с   ·   Джиттер  '+(values.length>=2?jit.toFixed(1)+' мс':'—'));
 text('loss','Потери  '+(sent?loss+' %':'—'));text('ms',ms);
 text('result',last?lastResult:c.AutoPing?'Ожидание замера':'Нажмите «Измерить» для разовой проверки.');
 if(c.Widget||status.active)post('widget',{label:'Flux  ·  '+ms+(sent?'  ·  '+loss+' % потерь':'')});
 const canvas=$('chart');if(!canvas.clientWidth)return;
 const scale=window.devicePixelRatio||1,W=canvas.clientWidth,H=53;
 canvas.width=W*scale;canvas.height=H*scale;const g=canvas.getContext('2d');g.scale(scale,scale);
 g.fillStyle='#ffffff24';for(const y of [26,52])g.fillRect(0,y,W,1);
 let prev;const low=Math.min(...values)-3,high=Math.max(...values)+3;
 for(const p of historyData){
  const x=4+(W-8)*(1-(now-p.t)/60000),ok=p.values.length,y=ok?5+42*(high-p.avg)/(high-low):48;
  g.fillStyle=ok?c.Accent:'#ffad72';g.strokeStyle=c.Accent;g.lineWidth=2;
  if(ok&&prev){g.beginPath();g.moveTo(prev.x,prev.y);const mid=(prev.x+x)/2;g.bezierCurveTo(mid,prev.y,mid,y,x,y);g.stroke()}
  g.beginPath();g.arc(x,y,3,0,Math.PI*2);g.fill();prev=ok?{x,y}:null;
 }
}
function sample(p,t=Date.now()){
 if(lastHost!==p.host)historyData=[];lastHost=p.host;
 const avg=Math.round(p.values.reduce((a,b)=>a+b,0)/p.values.length)||0;
 historyData.push({...p,t,avg});lastResult=({'1.1.1.1':'Cloudflare','8.8.8.8':'Google'}[p.host]||p.host)+' · '+new Date(t).toLocaleTimeString('ru-RU')+(p.values.length?'':' · нет ответа ICMP');plot()
}
function el(tag,content,cls){
 const a=document.createElement(tag);if(content!=null)a.textContent=content;if(cls)a.className=cls;return a
}
function button(title,fn){const b=el('button',title);b.onclick=fn;return b}
function form(){
 const f=$('form');f.replaceChildren();const nav=$('nav');nav.replaceChildren();text('heading',names[page]);
 const group=['look','network','system'].includes(page)?['look','network','system']:['vpn','tunnels','zap'].includes(page)?['vpn','tunnels','zap']:[];
 nav.hidden=!group.length;
 const labels={look:'Оформление',network:'Мониторинг',system:'Программа',vpn:'Клиент VPN',tunnels:'Туннели',zap:'Zapret'};
 for(const k of group){const b=button(labels[k],()=>{page=k;form()});b.classList.toggle('selected',page===k);nav.append(b)}
 const add=(...items)=>f.append(...items),grid=(...items)=>{let g=el('div',null,'grid');g.append(...items);add(g)},info=t=>add(el('p',t)),head=t=>add(el('h3',t));
 function field(k,title,type='text',opts,ref=draft){
  const item=el('label',null,type==='checkbox'?'':'field');
  const box=el(type==='select'?'select':type==='textarea'?'textarea':'input');
  if(box.tagName==='INPUT')box.type=type;
  if(type==='select')opts.forEach((v,i)=>box.add(new Option(v,i)));
  const titleEl=el('span',title);if(type==='number')box.required=true;
  if(type==='checkbox'){box.checked=!!ref[k];item.append(box,titleEl)}
  else{if(opts&&type!=='select'){box.min=opts[0];box.max=opts[1]}
   box.value=ref[k]??'';item.append(titleEl,box);
   if(type==='text')box.maxLength=48;
  }
  const showValue=()=>{if(type==='range')titleEl.textContent=title+'  ·  '+box.value+(['Radius','Blur'].includes(k)?' px':' %')};
  showValue();
  box.oninput=()=>{ref[k]=type==='checkbox'?box.checked:['range','number','select'].includes(type)?Number(box.value):box.value;
  showValue();
  if(page==='look')appearance(draft)};
  return item
 }
 const check=(k,t,ref)=>field(k,t,'checkbox',null,ref),sel=(k,t,v)=>field(k,t,'select',v),num=(k,t,min,max,ref)=>field(k,t,'number',[min,max],ref);
 function file(k,t){
 const row=el('div',null,'line');const txt=el('p',draft[k]||'Файл не выбран','path');txt.title=txt.textContent;
 row.append(txt,button('Обзор',()=>post('pick',{key:k})),button('Убрать',()=>post('clear',{key:k})));head(t);add(row)
 }
 if(page==='look'){
 grid(sel('Theme','Тема',themes),field('Accent','Акцент','color'));
 grid(check('Wide','Широкие заголовки'),check('Compact','Компактное окно'),check('Animate','Плавные переходы'),check('Pinned','Поверх других окон'));
 file('Wallpaper','Обои');
 grid(field('Light','Яркость','range',[20,100]),field('Blur','Размытие фона','range',[0,35]),field('Frost','Прозрачность карточек','range',[0,100]),field('BackgroundTransparency','Прозрачность фона','range',[0,100]));
 grid(...(mac?[]:[field('Radius','Скругление окна','range',[14,56])]),field('CursorGlass','Блик под курсором','range',[0,100]));
 head('Главный экран');
 grid(...['Zapret','Клиент VPN','Пинг','','Подсказки','Пинг сверху'].flatMap((s,i)=>{if(!s)return [];const a=check('',s,{'':draft.Mask&(1<<i)});a.firstChild.oninput=e=>{draft.Mask=e.target.checked?draft.Mask|1<<i:draft.Mask&~(1<<i);appearance(draft)};return a}))
 }else if(page==='network'){
 grid(check('AutoPing','Автозамер пинга'),check('Chart','График за минуту'),check('Stats','Джиттер и потери'),check('Widget','Мини-виджет'));
 add(sel('Target','Контрольный узел',nodes),field('IP','IPv4 для своего сервера'));
 grid(num('TickRate','Пауза, с',5,300),num('Samples','Запросов за замер',1,10),num('Timeout','Тайм-аут, мс',100,5000),check('GameWidget','Виджет в игре'));
 info('Пинг не включается сам при входе в игру. Замеры выполняются только для видимой карточки или вручную.')
 }else if(page==='system'){
 add(check('Tray','Сворачивать в трей'));if(c.Kind!==0)add(check('AutoOpen','Запускать клиент вместе с Flux'));
 info('Нажмите на значок в трее для возврата. Опции запуска относятся только к этой версии Flux.');
 head('Перенос оформления');grid(button('Экспорт JSON',()=>post('export')),button('Импорт JSON',()=>post('import')));
 info('Выбор файлов, импорт и смена VPN-профиля применяются сразу. Перед этим сохраните остальные правки.')
 }else if(page==='vpn'){
 if(c.Happ){const open=el('button','Открыть '+c.Name);open.dataset.run='open';add(open)}
 const list=el('select');list.add(new Option(c.Name,0));c.Others.forEach((v,i)=>list.add(new Option(v.Name,i+1)));
 list.onchange=()=>{if(+list.value)post('vpn',{mode:'select',index:+list.value-1})};
 const row=el('div',null,'line');row.append(list,button('Добавить',()=>post('vpn',{mode:'add'})));if(c.Others.length)row.append(button('Удалить',()=>{if(confirm('Убрать активный профиль из Flux?'))post('vpn',{mode:'remove',index:0})}));add(row);
 add(field('Name','Название профиля'),sel('Kind','Клиент',['Happ','Другой локальный прокси','Только запуск']));
 file('Happ','VPN-клиент');grid(num('SocksPort','SOCKS5',1,65535),num('HttpPort','HTTP',1,65535));add(check('UseHttp','Браузер через HTTP вместо SOCKS5'));
 info('Порты на 127.0.0.1. Управляйте подпиской и сервером в самом клиенте. Переключение профилей и выбор файла применяются сразу.')
 }else if(page==='tunnels'){
 const action=(title,key)=>{const a=el('button',title);a.dataset.run=key;return a};
 if(!mac){
  const summary=el('section',null,'engine');
  const title=el('b');title.id='engineStatus';
  const details=el('p');details.id='engineHint';
  const controls=el('div',null,'line');
  for(const [id,title,stop] of [['enableEngine','Применить',false],['stopEngine','Остановить',true]]){
   const b=button(title,()=>switchEngine(stop));b.id=id;if(!stop)b.className='primary';controls.append(b)
  }
  summary.append(title,details,controls);add(summary);
 }
 const row=(name,key,label,config,enabled,toggle,disabled=false)=>{
  const box=el('div',null,'line tunnel');
  if(!mac){
   const pick=el('input');pick.type='checkbox';pick.checked=enabled;
   pick.setAttribute('aria-label','Системный туннель · '+name);
   pick.onchange=()=>{pick.disabled=true;toggle(pick.checked)};box.append(pick)
  }
  const n=el('b',name,'fill');n.title=name;
  const launch=action(label,key);launch.disabled=disabled;
  box.append(n,launch);
  const gear=button('⚙',config);gear.setAttribute('aria-label','Настроить '+name);box.append(gear);add(box);
 };
 const built=(id,label,system)=>{
  const field=id+'ActionId',which=id.toLowerCase(),active=c[field]===system;
  row(label,which,c[id+'Button']||'Открыть',()=>show(which),active,on=>{
   if(on&&!c[id]){toast('Сначала выберите файл приложения');show(which);return}
   const previous=id+'BeforeTunnel';
   post('save',{patch:on?{[field]:system,[previous]:c[field]}:{[field]:c[previous]??0}})
  })
 };
 built('Browser','Браузер',2);built('Chat','ChatGPT',3);
 if(!mac){
 c.Tunnels.forEach((t,index)=>{
 const editor=el('div',null,'tunnelEdit');editor.hidden=true;
 row(t.name,'tunnel:'+index,'Открыть',()=>{editor.hidden=!editor.hidden},t.mode===3,on=>post('editTunnel',{...t,index,mode:on?3:4}),t.mode===4);
 const temp={...t},name=field('name','Название','text',null,temp),kind=field('mode','Способ подключения','select',['HTTP · окружение','Chromium · HTTP','Chromium · SOCKS5','Системный туннель','Отключено'],temp);
 const line=el('div',null,'line');
 line.append(button('Сохранить',()=>post('editTunnel',{...temp,index})),button('Убрать',()=>{if(confirm('Убрать приложение из Flux?'))post('removeTunnel',{index,path:t.path})}));
 editor.append(el('p',t.path,'path'),name,kind,line);add(editor)
 });
 add(button('＋ Добавить приложение',()=>post('addTunnel')));
 const option=(k,label)=>{const a=check(k,label);a.firstChild.onchange=e=>post('save',{patch:{[k]:e.target.checked}});return a};
 grid(option('TunnelUDP','Передавать UDP'),option('TunnelAuto',c.Kind===0?'Включать с Happ':'Включать с Flux'));
 add(button('Игры · исключения',()=>show('games')));
 const help=el('details',null,'routeHelp');
 help.append(el('summary','Как это работает'),
 el('p','Выберите EXE, нажмите «Включить» и подтвердите UAC. Перезапустите выбранные программы. Служба остаётся активной после закрытия Flux до её остановки или перезагрузки ПК.'),
 el('p','В Happ используйте прокси без системного TUN. Остальные программы, локальная сеть и обычный DNS используют маршрут Windows. Собственные настройки прокси программ продолжают действовать.'),
 el('p','После отключения системного туннеля браузер и ChatGPT возвращаются к прежнему способу запуска. Измените его через ⚙. При изменении списка примените правила заново.'));
 add(help);updateEngine();
 }
 }else if(page==='zap'){
 file('Profile',mac?'Локальный исполняемый файл':'Профиль .bat или .cmd');
 if(!mac)add(check('RequireFilter','Проверять отключение Game Filter'),check('Elevated','Запрашивать права администратора'));
 info(mac?'Windows-скрипты .bat на Mac не поддерживаются. Выберите подготовленный локальный исполняемый файл. Flux не повышает права.':'Перед запуском Flux проверяет SHA-256 выбранного файла. Используйте только доверенную сборку и её зависимости.')
 }else if(page==='browser'||page==='chat'){
 add(button('‹ Туннели',()=>show('tunnels')));
 const chat=page==='chat',k=chat?'Chat':'Browser';
 add(field(k+'Button','Надпись на кнопке'),sel(k+'ActionId','Действие',chat?[mac?'Приложение · системный маршрут':'Приложение Windows через HTTP','Сайт через прокси','Сайт без прокси браузера',...(!mac?['Системный туннель']:[])]:['Отдельный профиль через прокси','Отдельный профиль без прокси',...(!mac?['Системный туннель']:[])]));
 file(k,chat?'Приложение ChatGPT':'Браузер Chromium');
 info('Для сайта используется выбранный Chromium. Перед сменой маршрута закройте отдельный профиль. Системный VPN может влиять на все приложения.')
 }else if(page==='games'){
 add(field('Games','Имена процессов, по одному в строке','textarea'));
 grid(check('AutoMode','Авто при старте'),num('Delay','Задержка выхода, с',0,180));
 head('При входе в игру');grid(check('ZapGame','Запускать Zapret'),check('BrowserGame','Открывать браузер'),check('ChatGame','Открывать ChatGPT'),check('GameWidget','Показывать виджет'));
 const list=el('select');list.add(new Option('Настроить отдельную игру',''));draft.Games.split(/\r?\n/).map(x=>x.trim()).filter(Boolean).forEach(n=>list.add(new Option(n,n)));
 const area=el('div',null,'grid');add(list,area);list.onchange=()=>{area.replaceChildren();const k=list.value;if(!k)return;
 const rule=Object.hasOwn(draft.Rules,k)?draft.Rules[k]:Object.fromEntries(['ZapGame','BrowserGame','ChatGame','GameWidget','TickRate'].map(n=>[n,draft[n]]));
 area.append(check('ZapGame','Zapret',rule),check('BrowserGame','Браузер',rule),check('ChatGame','ChatGPT',rule),check('GameWidget','Виджет',rule),num('TickRate','Интервал, с',5,300,rule),button('Общие настройки',()=>{delete draft.Rules[k];list.value='';area.replaceChildren()}));
 area.oninput=()=>{Object.defineProperty(draft.Rules,k,{value:rule,writable:true,configurable:true,enumerable:true})};
 };info('Сохраните список перед настройкой новой игры. Приложения используют действия своих кнопок. При выходе Flux не завершает их.')
 }else{
 head('Flux · 1.3.1');info('Приложение использует отдельное хранилище настроек. Подписку и сервер настраивайте в VPN-клиенте. Flux не меняет маршруты системы.');
 info('Flowseal — автор сборки zapret-discord-youtube. bol-van — автор Zapret и Zapret2. Happ Proxy Utility устанавливается отдельно.');info('Шрифты Inter и Russo One · SIL OFL 1.1. Интерфейс работает через системный WebView.')
 }
 $('apply').hidden=page==='help'||page==='tunnels';text('cancel',$('apply').hidden?'Закрыть':'Отмена');$('formScroll').scrollTop=0;fit()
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
  const height=Math.ceil(page
   ? $('sheet').offsetHeight-$('formScroll').clientHeight+$('form').offsetHeight+32
   : document.querySelector('header').offsetHeight+$('home').offsetHeight+parseFloat(css.paddingTop)+parseFloat(css.paddingBottom)+2);
  const key=[small,height,devicePixelRatio].join('/');
  if(key!==lastFit){lastFit=key;post('size',{small,height})}
 })
}
const dimensions=new ResizeObserver(fit);
for(const el of [document.querySelector('header'),$('home'),$('sheet'),$('form'),$('nav')])dimensions.observe(el);
document.fonts.ready.then(fit);
function show(k){page=k;draft=JSON.parse(JSON.stringify(c));$('overlay').hidden=false;form()}
function closePanel(next=c){page='';$('overlay').hidden=true;appearance(next);fit()}
window.receive=m=>{
 if(m.finished&&$('connect').dataset.action===m.finished){const b=$('connect');delete b.dataset.busy;delete b.dataset.action;b.disabled=false;update()}
 if(m.routeDone){routeBusy=false;updateEngine()}if(m.note)toast(m.note);if(m.failure){hold=false;if(page==='tunnels')form();toast(m.failure);render();if(page)appearance(draft)}
 if(m.saved&&hold){hold=false;closePanel(m.config||draft)}
 if(m.config){
 const old=c;c=m.config;mac=m.mac;mode=m.mode;preview=m.preview;
 if(old.IP!==c.IP||old.Target!==c.Target||!c.AutoPing&&old.AutoPing)historyData=[];
 $('wall').style.backgroundImage=m.wallpaper?'url('+m.wallpaper+')':'';
 render();if(page){let changed=false;for(const k of Object.keys(c))if(JSON.stringify(old[k])!==JSON.stringify(c[k])){draft[k]=JSON.parse(JSON.stringify(c[k]));changed=true}if(changed){
 const scroll=$('formScroll'),top=scroll.scrollTop;
 const added=page==='tunnels'&&c.Tunnels.length>old.Tunnels.length;
 form();scroll.scrollTop=added?scroll.scrollHeight:top;
 }appearance(draft)}fit();
 if(preview){status={http:true,socks:true};update();[26,23,24,28,26,30,27,24,27,25,26,24].forEach((v,i)=>sample({host:'1.1.1.1',values:[v-1,v,v+1],sent:3},Date.now()-55000+i*5000))}
 }
 if(m.status){status=m.status;update()}
 if(m.ping)sample(m.ping)
};
document.addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;const d=b.dataset;
 if(d.page)show(d.page);if(d.mode)post('mode',{key:d.mode});if(d.cmd)post(d.cmd);if(d.run)runAction(b,d.run)});
$('apply').onclick=()=>{if(hold)return;const bad=$('form').querySelector('input:invalid');if(bad){bad.reportValidity();return}if(preview){closePanel();return}
 let patch={};for(const k of Object.keys(c))if(JSON.stringify(draft[k])!==JSON.stringify(c[k]))patch[k]=draft[k];
 hold=true;post('save',{patch})};
$('cancel').onclick=()=>closePanel();
$('automatic').onchange=e=>post('save',{patch:{AutoPing:e.target.checked}});
$('grip').onmousedown=e=>{if(e.button===0)post('drag')};
document.addEventListener('keydown',e=>{if(e.key==='Escape'&&page)closePanel()});
document.addEventListener('contextmenu',e=>{if(!e.target.matches('input,textarea'))e.preventDefault()});
window.addEventListener('resize',()=>{if(c.Name){plot();fit()}});
let dragged='';
for(const id of ['services','latency']){const card=$(id);card.draggable=true;card.ondragstart=e=>{dragged=id;e.dataTransfer.setData('text/plain',id)};card.ondragover=e=>e.preventDefault();card.ondrop=e=>{e.preventDefault();if(dragged&&dragged!==id)post('save',{patch:{Mask:c.Mask^32}});dragged=''};card.ondragend=()=>dragged=''}
setInterval(()=>{if(historyData.length)plot()},1000);post('init');

