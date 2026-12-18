(() => {
  const $ = s => document.querySelector(s);
  const call = (ch,...args) => window.__TAURI__.core.invoke('hd',{ch,args});
  const action = id => call('wheel:action',id);
  const listen = (event,fn) => window.__TAURI__.event.listen(event,e=>fn(e.payload));
  const root = $('#wheel'), form = $('form'), note = $('textarea'), hint = $('#hint');
  const base = [
    ['launcher','Apps','globe'],['note','Quick note','note'],['clipboard','Clipboard','clipboard'],
    ['focus','Timer','timer'],['palette','Search','search'],['settings','Settings','settings'],
    ['tools','Tools','tools'],['shelf','File shelf','library']
  ];
  const mac = /Mac/.test(window.navigator?.userAgent||'');
  const tools = [
    ['shot','Screenshot','scissors'],['note','Quick note','note'],['clipboard','Clipboard','clipboard'],
    ['focus','Timer','timer'],['back','Back','back'],['awake','Caffeine','zap'],
    mac?['live','Live activity','cpu']:['taskbar','Taskbar','taskbar'],['launcher','All apps','grid']
  ];

  const point = (a,r) => [Math.sin(a*Math.PI/180)*r,-Math.cos(a*Math.PI/180)*r];
  const buttons=[], paths=[], rims=[];
  let items=base, selected=-1, awake=false, windows=true, busy=false, media={}, art, timer, visible=true;
  let config={},apps=[],profile='Default',current=base,openedAt=0;
  function layout(folder=false){
    const list=folder?(config.rings?.Folder||['shot','music','awake','live','back',mac?'palette':'taskbar','studio','launcher']):(config.rings?.[profile]||config.rings?.Default);
    if(!Array.isArray(list)||list.length!==8)return base;
    return list.map(id=>{
      const app=apps.find(a=>'app:'+a.id===id);
      if(app)return [id,app.name,app.glyph||'app',app.icon];
      const entry=[...base,...tools].find(e=>e[0]===id);
      if(entry)return entry;
      const title=window.Plus.actions[id]||config.commands?.find(c=>'cmd:'+c.id===id)?.name||id.split(':').slice(1).join(':')||id;
      return [id,title,({folder:'folder',live:'cpu',studio:'inbox',music:'music',note:'note',focus:'timer',clipboard:'clipboard'})[id]||'grid'];
    });
  }
  async function configure(){
    if(!window.Plus)return;
    const [s,app,data]=await Promise.all([call('state:get'),window.Plus.call('foreground').catch(()=>''),call('apps:list')]);
    config={...s.settings,commands:s.commands};apps=data.apps||[];populate(data);
    profile=window.Plus.profileFor(app,config);current=layout();draw(current);
    root.style.opacity=(config.wheelOpacity??98)/100;root.style.animationDuration=(config.wheelSpeed??240)+'ms';
  }
  function select(i) {
    selected=buttons[i]?.disabled ? -1 : i;
    buttons.forEach((b,j)=>{
      for(const el of [b,paths[j],rims[j]]) el.classList.toggle('active',j===selected);
    });
    hint.hidden=selected<0;
    if (selected<0) return;
    const [x,y]=point(i*45,64);
    hint.style.left=(50+x)+'%';
    hint.style.top=(50+y)+'%';
    hint.textContent=items[i][1]+(items[i][0]==='awake' && awake ? ' · On':'');
  }
  function draw(list) {
    items=list;
    select(-1);
    items.forEach(([id,label,icon,img],i)=>{
      const b=buttons[i];
      b.setAttribute('aria-label',label);
      b.disabled=id==='shot'&&!windows;
      b.classList.toggle('on',id==='awake'&&awake);
      if(img) {
        const image=new Image();
        image.src=img;
        image.alt='';
        b.replaceChildren(image);
      } else b.innerHTML=Icon(icon);
    });
    $('#music').innerHTML=Icon(items!==current?'x':'music');
    $('#music').setAttribute('aria-label',items!==current?'Back':'Open music');
  }
  function edit(on) {
    root.classList.toggle('editing',on);
    form.hidden=!on;
    if(on){$('small').textContent='Tasks · Notes';note.focus();}
    else {note.blur();select(-1);}
  }
  function close(){return action('close');}
  async function run(i) {
    if(busy||buttons[i]?.disabled)return;
    if(i<0)return close();
    const [id]=items[i];
    if(id==='tools')return draw(tools); 
    if(id==='back')return draw(current);
    if(id==='folder')return draw(layout(true));
    if(/^(cmd|macro|profile):/.test(id)){
      busy=true;
      try{await close();
      if(id.startsWith('profile:'))await window.Plus.profile(id.slice(8),config);
      else for(const step of (id.startsWith('cmd:')?[id]:config.macros?.find(m=>m.name===id.slice(6))?.ids||[]).slice(0,8)){
        if(step.startsWith('app:'))await call('apps:launch',step.slice(4));
        if(step.startsWith('cmd:'))await window.Plus.call('command',step.slice(4));
      }}finally{busy=false}
      return;
    }
    if(id==='note')return edit(true);
    busy=true;
    try{
      if(id==='awake'){
        awake=await action('awake');
        draw(items); select(i);
      } else if(id.startsWith('app:')){
        await close();
        await call('apps:launch',id.slice(4));
      } else await action(id);
    } finally {busy=false;}
  }
  for(let i=0;i<8;i++){
    const a=i*45, start=a-22.5, end=a+22.5;
    const svg=name=>document.createElementNS('http://www.w3.org/2000/svg',name);
    const path=svg('path'),rim=svg('path'),line=svg('line');
    path.setAttribute('d','M'+point(start,67)+'L'+point(start,179)+'A179 179 0 0 1 '+point(end,179)+'L'+point(end,67)+'A67 67 0 0 0 '+point(start,67)+'Z');
    rim.setAttribute('d','M'+point(start+2,174)+'A174 174 0 0 1 '+point(end-2,174));
    rim.classList.add('rim');
    const [x1,y1,x2,y2]=[...point(start,108),...point(start,140)];
    for(const [k,v] of Object.entries({x1,y1,x2,y2}))line.setAttribute(k,v);
    $('#slices').append(path,rim,line);
    const b=document.createElement('button'),[x,y]=point(a,34.5);
    b.style.left=(50+x)+'%';b.style.top=(50+y)+'%';
    b.onclick=path.onclick=()=>run(i);
    path.onpointerenter=b.onfocus=()=>select(i);
    path.onpointerleave=()=>select(-1);
    $('#labels').append(b);
    buttons.push(b);paths.push(path);rims.push(rim);
  }
  function populate(data){
    const available=(data?.apps||[]).filter(a=>a.exists!==false);
    const pinned=available.filter(a=>!a.builtin);
    const used=new Set();
    (mac?['terminal','notes','calc','finder']:['edge','claude','vscode','explorer']).forEach((id,i)=>{
      const app=(i===3?null:pinned[i])||available.find(a=>a.id===id&&!used.has(id));
      if(app){
        used.add(app.id);
        base[i]=['app:'+app.id,'Launch '+app.name,app.glyph||['globe','app','code','folder'][i],app.icon];
      } else base[i]=[['launcher','Apps','globe'],['note','Quick note','note'],['clipboard','Clipboard','clipboard'],['focus','Timer','timer']][i];
    });
    if(items===base){const previous=selected;draw(base);select(previous);}
  }
  function tick(){
    const t=media.updated>0?media.updated:media.received;
    const pos=(media.pos||0)+(media.playing&&t?Date.now()-t:0);
    const pct=media.has&&media.dur?Math.min(1,Math.max(0,pos/media.dur)):0;
    $('#center').style.setProperty('--angle',(pct*360)+'deg');
  }
  function renderMedia(){
    clearInterval(timer);
    if(!visible)return;
    const src=media.has&&art?.key===media.key?art.art:null;
    const img=$('#disc img');
    if(src&&img.getAttribute('src')!==src)img.src=src;
    img.hidden=!src;
    $('#disc span').innerHTML=Icon(media.has?(media.playing?'pause':'play'):'music');
    $('#disc').title=media.has?[media.title,media.artist].filter(Boolean).join(' · '):'Open music';
    tick();
    if(media.playing&&media.dur)timer=setInterval(tick,1000);
  }
  $('#disc').onclick=()=>media.has?call('media:cmd','toggle'):action('music');
  $('#disc').onwheel=e=>{e.preventDefault();call('media:cmd',e.deltaY>0?'next':'prev');};
  $('#mute').onclick=()=>call('volume:mute').then(()=>setTimeout(refreshVolume,180));
  function refreshVolume(){call('volume:get').then(v=>$('#mute').innerHTML=Icon(v?.muted?'mute':'volume'));}
  $('#music').onclick=()=>items!==current?draw(current):action('music');
  $('#cancel').onclick=()=>edit(false);
  form.onsubmit=async e=>{
    e.preventDefault();
    if(!note.value.trim()||busy)return note.focus();
    busy=true;note.readOnly=true;
    try{
      await call('notes:append',note.value);
      note.value='';edit(false);await close();
    }catch(err){$('small').textContent=String(err);}
    finally{busy=false;note.readOnly=false;}
  };
  document.addEventListener('pointerdown',e=>{if(!root.contains(e.target))close();});
  document.addEventListener('keydown',e=>{
    if(e.isComposing)return;
    const key=e.key;
    if(!form.hidden){
      if(key==='Escape'){e.preventDefault();edit(false);}
      if(key==='Enter'&&!e.shiftKey){e.preventDefault();form.requestSubmit();}
      return;
    }
    if(key==='Escape'){e.preventDefault();return items!==current?draw(current):close();}
    if(['Tab','ArrowRight','ArrowDown','ArrowLeft','ArrowUp'].includes(key)){
      e.preventDefault();
      const dir=e.shiftKey||['ArrowLeft','ArrowUp'].includes(key)?-1:1;
      let next=selected<0?(dir>0?0:7):(selected+dir+8)%8;
      if(buttons[next].disabled)next=(next+dir+8)%8;
      buttons[next].focus({preventScroll:true});select(next);
    }else if(key==='Enter'||key===' '){
      e.preventDefault();
      if(!e.repeat)selected<0?$('#disc').click():run(selected);
    }else if(/^[1-8]$/.test(key) && !e.ctrlKey && !e.altKey && !e.metaKey){
      e.preventDefault();
      if(!e.repeat)run(Number(key)-1);
    }
  });
  function show(on){
    openedAt=Date.now();configure();awake=on;visible=true;edit(false);draw(base);refreshVolume();
    call('media:get').then(m=>{media=m?.media||{};art=m?.art;renderMedia();});
    root.classList.remove('enter');void root.offsetWidth;root.classList.add('enter');
  }
  window.addEventListener('blur',()=>{visible=false;clearInterval(timer);});
  document.addEventListener('keyup',e=>{if(e.key==='Tab'&&config.wheelRelease&&form.hidden&&selected>=0&&Date.now()-openedAt>150)run(selected)});
  listen('wheel:release',()=>{if(visible&&config.wheelRelease&&form.hidden&&Date.now()-openedAt>150&&selected>=0)run(selected)});
  listen('wheel:show',e=>show(e));
  listen('media',m=>{if(visible){media=m;renderMedia();}});
  listen('media:art',a=>{if(visible){art=a;renderMedia();}});
  listen('apps',populate);
  listen('volume',v=>{if(visible)$('#mute').innerHTML=Icon(v?.muted?'mute':'volume');});
  draw(base);
  action('state').then(s=>{windows=s.windows;show(s.awake);});
  call('apps:list').then(populate);
})();