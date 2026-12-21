(() => {
  const api=(name,arg)=>window.__TAURI__.core.invoke('hd',{ch:'ai:'+name,args:arg===undefined?[]:[arg]});
  const host=$('#assistant'),storageKey='hoverdock.threads.v1';
  const providers={codex:'Codex CLI',claude:'Claude Code',ollama:'Ollama',openai:'OpenAI',gemini:'Gemini',groq:'Groq'};
  const isCloud=p=>['openai','gemini','groq'].includes(p);
  let ready,threads=[],active,job,loaded=false,clearPill,models=[],providerRevision=0;
  const uid=()=>crypto.randomUUID();
  const fresh=(provider='codex',model='')=>({id:uid(),provider,model,messages:[],draft:'',project:''});
  function persist(){
    try{
      if(!$('#rememberAI').checked){localStorage.removeItem(storageKey);return}
      const data=threads.map(({id,provider,model,messages,project})=>({id,provider,model,messages,project}));
      localStorage.setItem(storageKey,JSON.stringify(data));
    }catch{$('#aiError').textContent='Local history is full. Delete an old chat or disable saving.'}
  }
  function getStatus(t){
    if(!ready)return 'Checking providers…';
    if(isCloud(t.provider))return ready.keys.includes(t.provider)?'Cloud API · uses your key':'Add a key in Voice settings';
    if(t.provider==='ollama')return models.length?'Local · on this computer':'Start Ollama or install a model';
    return ready[t.provider]?'Uses your CLI sign-in':'Install and sign in to '+providers[t.provider];
  }
  function showPill(text){
    clearTimeout(clearPill);ui.assist=!!text;
    $('#aiPill').textContent=text;
    $('#askNow').classList.toggle('working',!!job);
    island.classList.toggle('ai-working',!!job);
    render();
    if(!job&&text)clearPill=setTimeout(()=>showPill(''),6000);
  }
  function button(text,fn,title){
    const b=document.createElement('button');b.type='button';b.textContent=text;b.onclick=fn;
    if(title)b.title=title;
    return b;
  }
  function history(){
    const list=$('#aiThreads');list.replaceChildren();
    const grouped=new Map();
    for(const t of threads){
      const name=t.project?.trim()||'Chats';
      if(!grouped.has(name))grouped.set(name,[]);
      grouped.get(name).push(t);
    }
    for(const [name,items] of grouped){
      const label=document.createElement('small');label.textContent=name;list.append(label);
      for(const t of items){
      const b=button(t.messages[0]?.content.slice(0,54)||window.t('New chat'),()=>{active=t;draw()});
      b.classList.toggle('chosen',active===t);
      const sub=document.createElement('small');sub.textContent=providers[t.provider]+(job?.thread===t?' · Working':t.error?' · Check reply':'');
      const name=document.createElement('span');name.textContent=b.textContent;b.replaceChildren(name,sub);list.append(b);
      }
    }
  }
  function copyButton(text,label='Copy'){
    return button(label,async e=>{
      const b=e.currentTarget;
      try{await navigator.clipboard.writeText(text);b.textContent='Copied'}
      catch{b.textContent='Select to copy'}
    });
  }
  let loading;
  function loadElements(){
    return loading??=Promise.all(['elements.css','elements.js'].map(path=>new Promise((resolve,reject)=>{
      const css=path.endsWith('.css'),node=document.createElement(css?'link':'script');
      if(css){node.rel='stylesheet';node.href=path}else node.src=path;
      node.onload=resolve;node.onerror=()=>{node.remove();reject(new Error(path))};
      document.head.append(node);
    })));
  }
  function composer(){
    HDUI.composer($('#aiComposer'),{mode:active.mode||'Ask',busy:job?.thread===active,submit,
      select(mode){active.mode=mode;composer();$('#aiInput').focus()}});
  }
  window.__TAURI__.event.listen('ai:delta',e=>{
    if(!job||job.id!==e.payload.id)return;
    job.partial=(job.partial||'')+e.payload.part;
    if(job.repaint)return;
    const request=job;
    request.repaint=requestAnimationFrame(()=>{
      request.repaint=0;
      if(request!==job||active!==request.thread)return;
      const line=$('#aiPartial'),log=$('#aiLog');
      if(!line||!request.partial)return;
      const follow=log.scrollHeight-log.clientHeight-log.scrollTop<55;
      line.textContent=request.partial;
      if(follow)log.scrollTop=log.scrollHeight;
    });
  });
  function draw(){
    if(!active)return;
    composer();history();
    const t=active,log=$('#aiLog'),p=t.provider,local=p==='ollama';
    log.replaceChildren();
    if(!t.messages.length){
      const intro=document.createElement('div');intro.className='aiIntro';
      intro.innerHTML=Icon('sparkle')+'<b>What are you working on?</b><span>Ask a question or attach a text file for review.</span>';
      for(const [label,prompt] of [['Plan','Make a step-by-step plan for '],['Review code','Review this code for bugs and suggest fixes: '],['Summarize','Summarize the key points of ']]){
        intro.append(button(label,()=>{t.mode=label==='Plan'?'Plan':label==='Review code'?'Review':'Ask';composer();t.draft=prompt;$('#aiInput').value=prompt;$('#aiInput').focus()}));
      }
      log.append(intro);
    }
    for(const m of t.messages){
      const line=document.createElement('div');line.className='aiMsg '+m.role;
      const body=m.role==='assistant'?HDUI.answer(m):document.createElement('div');if(m.role!=='assistant')body.textContent=m.content;
      line.append(body);
      if(m.role==='assistant')line.append(copyButton(m.content));
      log.append(line);
    }
    if(job?.thread===t){
      const wait=document.createElement('div');
      wait.className='aiMsg assistant';wait.id='aiPartial';
      if(job.partial)wait.textContent=job.partial;
      else{
        const status=document.createElement('span'),grid=document.createElement('span');
        status.className='aiThinking';status.setAttribute('role','status');
        grid.className='aiGrid';grid.setAttribute('aria-hidden','true');
        for(let i=0;i<9;i++){
          const cell=document.createElement('i');
          cell.style.animationDelay=(i*1500/11-1500)+'ms';grid.append(cell);
        }
        status.append(grid,providers[p]+' is thinking…');wait.append(status);
      }
      log.append(wait);
    }
    log.scrollTop=log.scrollHeight;
    $('#aiInput').value=t.draft||'';
    $('#aiProject').value=t.project||'';
    for(const id of ['aiAttach','aiFileName','aiInput'])$('#'+id).disabled=job?.thread===t;
    $('#aiError').textContent=t.error||'';
    $('#aiProvider').value=p;
    $('#aiModel').hidden=local;$('#aiModel').value=t.model;
    $('#aiModels').hidden=!local;$('#aiModels').replaceChildren(...models.map(n=>new Option(n,n)));
    if(local){if(!models.includes(t.model))t.model=models[0]||'';$('#aiModels').value=t.model}
    $('#aiStart').hidden=!local||models.length>0;
    $('#aiSetup').hidden=!isCloud(p);
    $('#aiState').textContent=getStatus(t);
    $('#aiFileName').hidden=!t.file;$('#aiFileName').textContent=t.file?t.file.name+' ×':'';

    $('#aiSend').disabled=!!job&&job.thread!==t;
    $('#aiDelete').disabled=job?.thread===t;
    $('#aiDelete').textContent='Delete';
    for(const el of host.querySelectorAll('#aiProvider,#aiModel,#aiModels'))el.disabled=!!t.messages.length||job?.thread===t;
    $('#aiNew').disabled=threads.length>=12;
    $('#aiNew').title=threads.length>=12?'Delete a chat to create another':'New chat (Ctrl+N)';
    $('#aiProvider').title=t.messages.length?'Start a new chat to change providers':'Provider';
    refit();
  }
  async function refresh(start=false){
    const rev=++providerRevision;
    try{
      ready=await api('providers');
      if(active.provider==='ollama'){
        const names=await api(start?'start':'models');
        if(rev===providerRevision)models=Array.isArray(names)?names:[];
      }
    }catch(e){if(rev===providerRevision){models=[];if(start)active.error=String(e)}}
    if(rev===providerRevision)draw();
  }
  async function submit(){
    const t=active;
    if(job){
      if(job.thread===t)await api('cancel',job.id);
      return;
    }
    const text=t.draft.trim();if(!text){$('#aiInput').focus();return}
    if(!ready||isCloud(t.provider)&&!ready.keys.includes(t.provider)||t.provider==='ollama'&&!t.model||!isCloud(t.provider)&&t.provider!=='ollama'&&!ready[t.provider]){
      t.error=getStatus(t);draw();return;
    }
    const suffix=t.file?'\n\nAttached text file '+t.file.name+':\n'+t.file.text:'';
    const format=HDUI.instructions[t.mode||'Ask'];
    const messages=[{role:'user',content:text+(format?'\n\n'+format:'')+suffix}];
    const bytes=s=>new TextEncoder().encode(s).length;
    for(const m of t.messages.slice(-14).reverse()){
      if(bytes(m.content)+messages.reduce((n,v)=>n+bytes(v.content),0)>62500)break;
      messages.unshift(m);
    }
    if(messages[0].role==='assistant')messages.shift();
    const sentFile=t.file;
    const task=job={id:uid(),thread:t};
    t.messages.push({role:'user',content:text+(sentFile?'\n📎 '+sentFile.name:'')});
    t.draft='';t.file=null;t.error='';draw();showPill(providers[t.provider]+' · Working…');
    let status='Reply ready';
    try{
      const result=await api('ask',{id:task.id,provider:t.provider,model:t.model,messages});
      if(typeof result!=='string'||!result)throw Error('No reply');
      t.messages.push({role:'assistant',content:result});
      t.messages=t.messages.slice(-40);
    }catch(e){
      t.messages.pop();t.draft=text;t.file=sentFile;t.error=String(e);status=t.error==='Stopped'?'Stopped':'Check Assistant';
    }finally{
      job=null;draw();persist();showPill(ui.open&&tab==='assistant'?'':status);
    }
  }
  window.startAssistant=async()=>{
    try{await loadElements()}catch{loading=null;host.textContent='Could not load Assistant. Reopen the tab to retry.';return}
    if(loaded){draw();refresh();return}
    loaded=true;
    host.innerHTML=`<div class="aiDesk"><aside><button id="aiNew">${Icon('plus')} New chat</button><input id="aiProject" placeholder="Project name" maxlength="40" aria-label="Project name"><div id="aiThreads"></div>
    <label title="Save messages on this computer, unencrypted"><input id="rememberAI" type="checkbox">Save on this computer</label><button id="aiDelete">Delete</button></aside>
    <main><div class="aiBar"><select id="aiProvider" aria-label="Provider"></select><input id="aiModel" aria-label="Model" placeholder="Default model" maxlength="128"><select id="aiModels" aria-label="Local model"></select><button id="aiStart">Start Ollama</button><button id="aiSetup">API keys</button><small id="aiState"></small></div>
    <div id="aiLog"></div><div id="aiError" role="alert"></div><button id="aiFileName" hidden></button>
    <input type="file" id="aiFile" hidden><div id="aiComposer" class="hd-ui dark"></div>
    <small class="aiNote">Chat only · No automatic edits · Sends recent messages and the selected file to your provider.</small></main></div>`;
    for(const [id,name]of Object.entries(providers))$('#aiProvider').add(new Option(name,id));
    try{
      const saved=JSON.parse(localStorage.getItem(storageKey)||'null');
      if(Array.isArray(saved)){threads=saved.filter(t=>t&&Object.hasOwn(providers,t.provider)&&Array.isArray(t.messages)).slice(0,12).map(t=>({...t,draft:''}));$('#rememberAI').checked=true}
    }catch{}
    if(!threads.length)threads.push(fresh());
    active=threads[0];composer();
    $('#aiProject').oninput=e=>{active.project=e.target.value;history();persist()};
    $('#aiNew').onclick=()=>{active={...fresh(active.provider,active.model),project:active.project};threads.unshift(active);draw();persist();$('#aiInput').focus()};
    $('#aiDelete').onclick=e=>{
      if(e.target.textContent==='Delete'){e.target.textContent='Confirm delete';return}
      threads=threads.filter(t=>t!==active);if(!threads.length)threads.push(fresh(active.provider,active.model));active=threads[0];draw();persist();
    };
    $('#rememberAI').onchange=persist;
    document.addEventListener('keydown',e=>{if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='n'&&ui.open&&tab==='assistant'&&$('#tabEditor').hidden){e.preventDefault();$('#aiNew').click()}});
    $('#aiProvider').onchange=e=>{active.provider=e.target.value;active.model='';active.error='';draw();refresh()};
    $('#aiStart').onclick=()=>{active.error='';refresh(true)};
    $('#aiSetup').onclick=()=>hd.openMenu('voice');
    $('#aiModels').onchange=e=>active.model=e.target.value;
    $('#aiModel').oninput=e=>active.model=e.target.value.trim();
    $('#aiInput').oninput=e=>active.draft=e.target.value;
    $('#aiInput').onkeydown=e=>{if(e.key==='Enter'&&!e.shiftKey&&!e.isComposing){e.preventDefault();submit()}};
    $('#aiAttach').onclick=()=>$('#aiFile').click();
    $('#aiFileName').onclick=()=>{active.file=null;draw()};
    $('#aiFile').onchange=async e=>{
      const f=e.target.files[0],t=active;e.target.value='';if(!f)return;
      try{
        if(f.size>24576)throw Error('Use a text file up to 24 KB.');
        const text=new TextDecoder('utf-8',{fatal:true}).decode(await f.arrayBuffer());
        if(text.includes('\0'))throw Error('Select a UTF-8 text file.');
        t.file={name:f.name,text};t.error='';
      }catch(err){t.error=String(err)}
      draw();
    };

    draw();await refresh();
    if(!active.messages.length&&active.provider==='codex'&&!ready?.codex&&ready){
      active.provider=ready.claude?'claude':ready.keys[0]||'ollama';refresh();
    }
  };
})();
