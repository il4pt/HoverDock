(() => {
 const island=!!document.querySelector('#player'),player=document.querySelector('#player,#bigPlayer');
 player.insertAdjacentHTML('afterend', '<aside class="lyric-panel" aria-label="Lyrics"><header>Lyrics</header><div class="lyric-body"><div class="lyric-neighbor before" hidden></div><div class="lyric-line"></div><div class="lyric-neighbor after" hidden></div><p></p><button type="button">Enable lyrics</button></div></aside>');
 const panel=player.nextElementSibling,lyric=panel.querySelector('.lyric-line');
 const hint=panel.querySelector('p'),action=panel.querySelector('button');
 let key=null,lines=[],timer,game=false,settings={},gen=0;
 function message(text,button=''){
  hint.textContent=text;hint.hidden=!text;
  action.hidden=!button;action.textContent=button;
 }
 const before=panel.querySelector('.lyric-neighbor.before'),after=panel.querySelector('.lyric-neighbor.after');
 const rows=[before,lyric,after];
 let index=null,animations=[];
 function stopMotion(){
  animations.forEach(a=>a.cancel());animations=[];
 }
 function showLine(i){
  if(index===i)return;
  const delta=i-index;
  const animate=index!==null&&index>=0&&i>=0&&!(game&&settings.gameEco)&&lyric.offsetHeight&&
    !window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  stopMotion();
  const old=animate?rows.map(el=>({top:el.offsetTop,visible:!el.hidden,size:parseFloat(getComputedStyle(el).fontSize)})):[];
  index=i;
  rows.forEach((el,k)=>{
    el.textContent=lines[i+k-1]?.[1]||'';
    if(k!==1)el.hidden=!el.textContent;
  });
  lyric.scrollTop=0;
  if(!animate)return;
  const next=rows.map(el=>({top:el.offsetTop,size:parseFloat(getComputedStyle(el).fontSize)}));
  rows.forEach((el,k)=>{
    if(el.hidden)return;
    const from=old[k+delta],matched=from?.visible;
    const y=matched?from.top-next[k].top:Math.sign(delta)*24;
    const scale=matched?from.size/next[k].size:.96;
    animations.push(el.animate([
      {transform:'translateY('+y+'px) scale('+scale+')',opacity:matched?1:0,color:k+delta===1?'#fafafd':'#a0a0ac'},
      {transform:'none',opacity:1,color:k===1?'#fafafd':'#a0a0ac'}
    ],{duration:390,easing:'cubic-bezier(.22,1,.36,1)'}));
  });
 }
 function clear(){
  stopMotion();index=null;before.hidden=after.hidden=true;before.textContent=after.textContent='';
  lines=[];lyric.textContent='';lyric.classList.remove('plain');
  lyric.removeAttribute('data-prev');lyric.removeAttribute('data-next');
 }
 action.onclick=async()=>{
  if(settings.liveLyrics){key=null;sync();return}
  action.disabled=true;
  try{const saved=await hd.saveSettings({liveLyrics:true});if(saved?.settings)apply(saved)}
  catch{message('Could not save the lyrics setting.','Try again')}
  finally{action.disabled=false}
 };
 const sync=()=>{
  clearTimeout(timer);
  const m=Widgets.mediaState.media||{};
  const next=m.has&&m.title?JSON.stringify([m.key,m.title,m.artist,!!settings.liveLyrics]):null;
  if(next!==key){
   key=next;clear();const id=++gen;
   if(island)document.querySelector('#peekArtist').textContent=m.artist||'';
   if(!next)return;
   if(!settings.liveLyrics){
    message('Share the song title and artist with LRCLIB to follow along.','Enable lyrics');return;
   }
   message('Finding lyrics…');
   Plus.call('lyrics').then(v=>{
    if(id!==gen)return;
    if(v?.key && m.key && v.key!==m.key){message('Track changed.','Try again');return}
    lines=(v?.lrc||'').split(/\r?\n/).flatMap(line=>{
     const tags=[...line.matchAll(/\[(\d+):(\d+(?:\.\d+)?)\]/g)];
     return tags.map(t=>[(+t[1]*60+ +t[2])*1000,line.slice(tags.at(-1).index+tags.at(-1)[0].length).trim()]);
    }).filter(l=>l[1]).sort((a,b)=>a[0]-b[0]);
    message('');
    if(lines.length)sync();
    else if(v?.plain?.trim()){
     lyric.classList.add('plain');lyric.textContent=v.plain.trim();lyric.scrollTop=0;
    }else if(v?.instrumental)message('Instrumental');
    else message('No lyrics available for this track.','Try again');
   }).catch(()=>{if(id===gen)message('Lyrics unavailable for this track.','Try again')});
  }
  if(!lines.length)return;
  const start=m.updated||m.received||Date.now(),at=(m.pos||0)+(m.playing?Date.now()-start:0);
  const i=lines.findLastIndex(l=>l[0]<=at);
  const current=lines[i]?.[1]||'';
  showLine(i);
  if(island)document.querySelector('#peekArtist').textContent=current||m.artist||'';
  if(m.playing&&lines[i+1]&&!(game&&settings.gameEco))timer=setTimeout(sync,Math.max(40,lines[i+1][0]-at+10));
 };
 function apply(s){settings=s.settings||{};document.documentElement.classList.toggle('eco',!!(settings.gameEco&&game));sync()}
 hd.getState().then(apply);hd.onState(apply);Widgets.mediaState.listeners.add(sync);
 window.__TAURI__.event.listen('plus:game',e=>{game=e.payload;apply({settings})});
 if(island){
 const chip=document.createElement('button');chip.className='live-chip';chip.onclick=()=>hd.openMenu('live');document.querySelector('#heroNp').after(chip);
 function render(v){const d=v?.downloads?.[0];chip.textContent=[v?.mic&&'● Mic · '+v.mic,d&&'↓ '+(d.bytes/1048576).toFixed(1)+' MB · '+(d.speed/1048576).toFixed(1)+' MB/s',v?.power&&v.power.pct+'%'+(v.power.ac?' ⚡':''),v?.codex&&'Codex · '+v.codex.state,v?.meeting&&new Date(v.meeting.at).toLocaleTimeString([],{hour:'2-digit',minute:'2-digit'})+' '+v.meeting.name].filter(Boolean).join('   ·   ')}
 Plus.call('status').then(render);window.__TAURI__.event.listen('plus:status',e=>render(e.payload));
 }
})();