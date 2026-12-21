(() => {
 const call=(name,...args)=>window.__TAURI__.core.invoke('hd',{ch:'plus:'+name,args});
 const $=id=>document.getElementById(id);
 const mac=/Mac/.test(window.navigator?.userAgent||'');
 const presets={Gaming:'Discord, Steam',Development:mac?'Visual Studio Code, Terminal':'Visual Studio Code, Windows Terminal, Git Bash',Study:'Spotify',Streaming:'OBS Studio'};
 const groups=['Default','Browser','Editor','Game','Folder'];
 const actions={launcher:'Apps',note:'Quick note',clipboard:'Clipboard',focus:'Timer',palette:'Search',settings:'Settings',tools:'Tools',shelf:'File shelf',shot:'Screenshot',awake:'Caffeine',taskbar:'Taskbar',music:'Music',live:'Live activity',studio:'Workspaces',folder:'Folder',back:'Back'};
 if(mac)delete actions.taskbar;
 const defaults=Object.keys(actions).slice(0,8);
 const profileFor=(app,s)=>{const n=app.toLowerCase();if((s.gameApps||'steam,valorant,cs2,robloxplayerbeta').toLowerCase().split(',').map(x=>x.trim()).includes(n))return 'Game';
 if(/^(chrome|msedge|firefox|brave|opera|vivaldi|safari|arc|google chrome|microsoft edge|brave browser)$/.test(n))return 'Browser';if(/^(code|cursor|devenv|idea64|zed|windsurf|xcode|visual studio code|intellij idea)$/.test(n))return 'Editor';return 'Default'};
 async function profile(name){return call('workspace',name)}
 let timer;
 window.Plus={call,profileFor,actions,profile,open,feedback};
 if(!$('signals'))return;
 const el=(tag,text,cls)=>{const n=document.createElement(tag);if(text!=null)n.textContent=text;if(cls)n.className=cls;return n};
 const row=(...items)=>{const r=el('div',null,'p-row');r.append(...items);return r};
 const button=(text,fn)=>{let b=el('button',text,'p-btn');b.type='button';b.onclick=async()=>{b.disabled=true;try{await fn()}catch(e){feedback(String(e))}finally{b.disabled=false}};return b};
 const field=(v='',type='text')=>{let n=el('input');n.type=type;n.value=v;return n};
 const select=(opts,v)=>{const n=el('select');for(const [id,t] of Object.entries(opts))n.add(new Option(t,id));n.value=v;return n};
 const heading=(id,title,...btns)=>{const node=$(id);node.className='p-card';node.replaceChildren(row(el('h2',title),...btns));return node};
 const line=t=>el('span',t,'p-info');
 let active='',status={},ring='Default',moving=-1;
 function feedback(t){let n=$('plusFeedback');if(!n){n=el('div',null,'p-toast');n.id='plusFeedback';document.body.append(n)}n.textContent=t;n.hidden=false;clearTimeout(timer);timer=setTimeout(()=>n.hidden=true,4600)}
 function signals(v){
 const n=heading('signals','Now',button('Developer tools',()=>go('dev')));
 const entries=[v?.power&&['Battery',v.power.pct+'% · '+(v.power.ac?'Plugged in':'On battery')],v?.mic&&['Microphone',v.mic],v?.bt?.length&&['Bluetooth',v.bt.join(' • ')],v?.meeting&&['Next meeting',v.meeting.name+' · '+new Date(v.meeting.at).toLocaleString()],v?.claude&&['Claude Code',v.claude],v?.git&&['Git',v.git],v?.codex&&['Codex',v.codex.state],...(v?.downloads||[]).map(x=>[x.name,(x.bytes/1048576).toFixed(1)+' MB · '+(x.speed/1048576).toFixed(2)+' MB/s'])].filter(Boolean);
 for(const [k,t] of entries)n.append(row(el('b',k),line(t)));
 if(!entries.length)n.append(line('Enabled activity will appear here.'));
 }
 async function history(){
 const items=await call('history'),groups=new Map();
 for(const item of items){const k=item.title||'HoverDock';if(!groups.has(k))groups.set(k,[]);groups.get(k).push(item)}
 const n=heading('history','Notification history',button('Clear',async()=>{await call('clear');history()}));
 if(!items.length)n.append(line('No notifications this session.'));
 for(const [k,list] of groups){const d=el('details');const s=el('summary');s.append(el('span',k),'  ·  '+list.length+'   —   ',el('span',list[0].text||''));d.append(s);for(const e of list)d.append(row(line(new Date(e.at).toLocaleTimeString()),el('b',e.text)));d.toggleAttribute('data-raw',!!list[0].raw);n.append(d)}
 }
 async function mixer(){
 const mic=async mute=>feedback(await call('mic',{mute})?'Default microphone muted':'Default microphone unmuted');
 const n=heading('mixer','App volume',button('Mute mic',()=>mic(true)),button('Unmute mic',()=>mic(false)),button('Refresh',mixer));
 const rows=await call('audio').catch(()=>[]);if(!rows.length)n.append(line(mac?'macOS has no volume control for single apps.':'No audio sessions on the default output.'));
 for(const v of rows){let r=field(Math.round(v.level*100),'range'),value=line(r.value+'%');r.setAttribute('aria-label',v.name);
 r.oninput=()=>value.textContent=r.value+'%';r.onchange=()=>call('audio',{pid:v.pid,level:r.value/100}).catch(e=>feedback(String(e)));const app=el('b',v.name);app.setAttribute('data-raw','');n.append(row(app,r,value))}
 }
 function profiles(){
 const n=heading('profiles','Launch together',button('Resume notifications',()=>hd.saveSettings({streamQuiet:false})));
 const s=state.settings;const notes=['Enable game mode','Open developer tools','Start focus and open notes','Silence HoverDock alerts until resumed'];
 Object.keys(presets).forEach((k,i)=>{const input=field(s.workspaceApps?.[k]??presets[k]);input.setAttribute('aria-label',k+' apps');input.onchange=()=>hd.saveSettings({workspaceApps:{...state.settings.workspaceApps,[k]:input.value}});
 const name=el('div');name.append(el('b',k),line(notes[i]));n.append(row(name,input,button('Launch',async()=>{await hd.saveSettings({workspaceApps:{...state.settings.workspaceApps,[k]:input.value}});feedback(await profile(k))})))});
 n.append(line('Enter installed app names separated by commas. Each launch uses up to eight apps.'));
 }
 let pocketRevision=0, savedOnly=false, query='';
 async function pocket(){
   const revision=++pocketRevision;
   const tool=(key,title,fn)=>{
     const b=button('',fn);b.innerHTML=Icon(key);b.title=title;b.setAttribute('aria-label',title);return b;
   };
   const desktop=async next=>{await call('desktop',next);setTimeout(pocket,400)};
   const nav=row(tool('left','Previous desktop',()=>desktop(false)),el('span','Desktop'),tool('right','Next desktop',()=>desktop(true)));
   nav.className='pk-nav';
   const n=heading('pocket','Window Pocket',nav,tool('refresh','Refresh windows',pocket));
   const search=field(query,'search');search.placeholder='Find a window';search.setAttribute('aria-label',search.placeholder);
   const all=button('All',()=>{savedOnly=false;render()}),saved=button('Pocketed',()=>{savedOnly=true;render()});
   const filter=row(search,all,saved),list=el('div',null,'p-scroll');
   filter.classList.add('pk-filter');n.append(filter,list);
   let rows=[];
   function render(){
     list.replaceChildren();
     all.textContent='All · '+rows.length;saved.textContent='Pocketed · '+rows.filter(w=>w.saved).length;
     all.setAttribute('aria-pressed',!savedOnly);saved.setAttribute('aria-pressed',savedOnly);
     for(const w of rows){
       if(savedOnly&&!w.saved||!(w.name+' '+w.title).toLowerCase().includes(query.trim().toLowerCase()))continue;
       const icon=el('span',w.name.slice(0,1).toUpperCase(),'pk-icon');
       if(w.icon){const img=el('img');img.src=w.icon;img.alt='';icon.replaceChildren(img)}
       const label=el('div');label.title=w.title;label.append(el('b',w.title),line(w.name));label.setAttribute('data-raw','');
       const action=button(w.saved?'Restore':'Pocket',async()=>{
         await call('window',{id:w.id,pid:w.pid,save:!w.saved});
         await new Promise(resolve=>setTimeout(resolve,350));await pocket();
       });
       action.prepend(document.createRange().createContextualFragment(Icon(w.saved?'external':'inbox')));
       const entry=row(icon,label,action);entry.className='pk-entry';entry.classList.toggle('saved',w.saved);list.append(entry);
     }
     if(!list.children.length)list.append(line(query?'No matching windows.':savedOnly?'No pocketed windows.':'No other windows available.'));
   }
   search.oninput=()=>{query=search.value;render()};
   try{rows=(await call('windows')||[]).sort((a,b)=>Number(b.saved)-Number(a.saved));if(revision===pocketRevision)render()}
   catch(e){list.replaceChildren(line(mac&&e?String(e):'Could not load windows. Try Refresh.'))}
 }
 async function conversions(){
 const items=await hd.shelf();const n=heading('conversions','File tools',button('Add to shelf',()=>hd.shelfPick()),button('Shelf & QR',()=>go('shelf')));
 if(!items?.length)return n.append(line('Drop files onto the island or add them to your shelf.'));
 const src=select(Object.fromEntries(items.map(x=>[x.id,x.name])),items[0].id),mode=select({webp:'Image → WebP',resize:'Fit 1280 px · PNG',mp3:'Extract MP3',compress:'Compress MP4',zip:'ZIP archive'},'webp');
 n.append(row(src,mode,button('Convert',async()=>{feedback('Processing…');feedback('Created '+await call('convert',{id:src.value,mode:mode.value}))})),line('Output is saved next to the original and added to the shelf.'));
 }
 function agenda(){
 const n=heading('agenda','Upcoming meetings',button('Import .ics',importCalendar));const name=field(),time=field('','datetime-local');name.placeholder='Meeting title';name.maxLength=100;
 const list=(state.settings.agenda||[]).filter(x=>x.at>Date.now()).sort((a,b)=>a.at-b.at);
 async function save(items){await hd.saveSettings({agenda:items});state.settings.agenda=items;agenda()}
 n.append(row(name,time,button('Add',()=>{const at=new Date(time.value).getTime();if(!name.value.trim()||!(at>Date.now()))return feedback('Enter a name and future time');return save([...list,{name:name.value.trim(),at}])})),line('Local reminders appear five minutes before each meeting.'));
 for(const x of list)n.append(row(el('b',x.name),line(new Date(x.at).toLocaleString()),button('Remove',()=>save(list.filter(y=>x!==y)))));
 }
 async function editor(){
 const s=state.settings;const appList=(await hd.apps()).apps||[];
 const choices={...actions};if(ring==='Folder')delete choices.folder;else delete choices.back;
 for(const a of appList)choices['app:'+a.id]=a.name;
 for(const c of state.commands||[])if(c.id)choices['cmd:'+c.id]='Command · '+c.name;
 for(const p of Object.keys(presets))choices['profile:'+p]='Workspace · '+p;
 for(const m of s.macros||[])choices['macro:'+m.name]='Macro · '+m.name;
 const choose=select(Object.fromEntries(groups.map(k=>[k,k])),ring);choose.onchange=()=>{ring=choose.value;editor()};
 const slots=[...(s.rings?.[ring]||(ring==='Folder'?['shot','music','awake','live','back',mac?'palette':'taskbar','studio','launcher']:defaults))];
 const save=async()=>{const rings={...state.settings.rings,[ring]:slots};await hd.saveSettings({rings});state.settings.rings=rings;editor()};
 const n=heading('editor','Wheel layout',choose,button('Reset',async()=>{const rings={...s.rings};delete rings[ring];await hd.saveSettings({rings});state.settings.rings=rings;editor()}));
 n.append(line('Starts at twelve o’clock, clockwise. Unedited profiles inherit your default wheel. Default initially follows pinned apps.'));
 const grid=el('div',null,'p-grid');n.append(grid);
 slots.forEach((v,i)=>{const sel=select(choices,v);sel.onchange=()=>{slots[i]=sel.value;save()};const r=row(el('b','⠿  '+(i+1)),sel);r.draggable=true;r.ondragstart=e=>{moving=i;e.dataTransfer.setData('text/plain',String(i))};r.ondragover=e=>e.preventDefault();r.ondragend=()=>moving=-1;r.ondrop=e=>{e.preventDefault();if(moving<0)return;[slots[i],slots[moving]]=[slots[moving],slots[i]];moving=-1;save()};grid.append(r)});
 const games=field(s.gameApps??'steam,valorant,cs2,robloxplayerbeta');games.onchange=()=>hd.saveSettings({gameApps:games.value});n.append(row(el('b','Game processes'),games));
 const name=field();name.placeholder='Macro name';const steps=el('div');const options=Object.fromEntries(Object.entries(choices).filter(([k])=>/^(app:|cmd:)/.test(k)));const picks=[];
 function add(){if(picks.length>=8)return;const p=select({'':'Skip',...options},'');picks.push(p);steps.append(row(line('Step '+picks.length),p))}
 add();add();n.append(row(el('h2','Macros'),button('+ Step',add)),steps,row(name,button('Save sequence',async()=>{const ids=picks.map(p=>p.value).filter(Boolean);if(!name.value.trim()||!ids.length)return feedback('Choose a name and at least one step');const macros=[...(s.macros||[]).filter(x=>x.name!==name.value.trim()),{name:name.value.trim(),ids}];await hd.saveSettings({macros});s.macros=macros;editor()})));
 for(const m of s.macros||[])n.append(row(el('b',m.name),line(m.ids.map(x=>choices[x]).join(' → ')),button('Remove',async()=>{s.macros=s.macros.filter(x=>x!==m);await hd.saveSettings({macros:s.macros});editor()})));
 }
 function pickFile(accept,read){
  const f=field('','file');f.accept=accept;f.onchange=async()=>{try{const file=f.files[0];if(!file)return;if(file.size>1024*1024)throw Error('Use a file under 1 MB');await read(await file.text())}catch(e){feedback(String(e))}};f.click()
 }
 function importCalendar(){pickFile('.ics',async raw=>{
  const events=[...(state.settings.agenda||[]).filter(e=>e.at>Date.now())];const before=events.length;
  for(const part of raw.replace(/\r?\n[ \t]/g,'').split('BEGIN:VEVENT').slice(1)){
   const x=part.split('END:VEVENT')[0];if(/^STATUS:CANCELLED/m.test(x))continue;
   const date=x.match(/^DTSTART(?:;VALUE=DATE-TIME)?:(\d{4})(\d{2})(\d{2})T(\d{2})(\d{2})(\d{2})(Z?)/m);
   if(!date)continue;
   const [,y,m,d,h,min,sec,z]=date;const at=Date.parse(y+'-'+m+'-'+d+'T'+h+':'+min+':'+sec+z);
   const name=(x.match(/^SUMMARY(?:;[^:]*)?:(.+)/m)?.[1]||'Meeting').trim().slice(0,100);
   if(at>Date.now()&&!events.some(e=>e.at===at&&e.name===name)&&events.length<100)events.push({name,at})
  }
  await hd.saveSettings({agenda:events});state.settings.agenda=events;agenda();feedback((events.length-before)+' upcoming events imported · local and UTC dates only')
 })}
 function builds(){
  const n=heading('builds','Build & commands',button('Edit commands',()=>go('dev')));
  const opts=Object.fromEntries(state.commands.map(c=>[c.id,c.name]));
  if(!state.commands.length)return n.append(line('Add a build command in Developer tools.'));
  const pick=select(opts,state.settings.buildId||state.commands[0].id);
  pick.onchange=()=>hd.saveSettings({buildId:pick.value});
  n.append(row(pick,button('Run',()=>{if(pick.value)hd.run(pick.value)})),line('Uses your saved command and work folder. Silent runs report completion in history.'))
 }
 function extensions(){
  const cards=state.settings.actionCards||[];
  const save=async list=>{await hd.saveSettings({actionCards:list});state.settings.actionCards=list;extensions()};
  const n=heading('extensions','Action extensions',button('Import JSON',()=>pickFile('.json',async raw=>{
    const card=JSON.parse(raw);
    if(!card||typeof card.name!=='string'||!card.name.trim()||card.name.length>48||!Array.isArray(card.actions)||!card.actions.length||card.actions.length>8||!card.actions.every(a=>typeof a==='string'&&/^(app|cmd):[a-zA-Z0-9_.-]{1,100}$/.test(a)))throw Error('Expected a name and 1–8 registered app or command IDs');
    await save([...cards.filter(x=>x.name!==card.name),{name:card.name,actions:card.actions}].slice(-16));
  })));
  n.append(line('Import a card of saved actions. Example  {"name":"Git","actions":["cmd:git","app:'+(mac?'finder':'explorer')+'"]}'));
  for(const card of cards){const r=row(el('b',card.name));for(const a of card.actions){const id=a.slice(4);const cmd=state.commands.find(c=>c.id===id);r.append(button(a.startsWith('app:')?id:cmd?.name||id,()=>a.startsWith('app:')?hd.appLaunch(id):call('command',id)))}r.append(button('Remove',()=>save(cards.filter(x=>x!==card))));r.style.flexWrap='wrap';n.append(r)}
 }
 function open(p){active=p;if(p==='live'){signals(status);call('status').then(v=>signals(status=v));builds();mixer();history()}if(p==='studio'){profiles();pocket();conversions();agenda();extensions()}if(p==='rings')editor()}
 window.__TAURI__.event.listen('plus:status',e=>{status=e.payload;if(active==='live')signals(status)});
 hd.onNotify(()=>{if(active==='live')history()});hd.onShelf(()=>{if(active==='studio')conversions()});
})();