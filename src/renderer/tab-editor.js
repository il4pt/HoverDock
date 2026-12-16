(() => {
  const edit = $('#editTabs'), editor = $('#tabEditor'), choices = $('#tabChoices');
  let draft = [];
  edit.innerHTML = Icon('plus');
  function paint(focusId, action) {
    const hidden = ALL_TABS.filter(t=>!draft.includes(t.id));
    $('#tabCount').textContent = draft.length + ' of ' + ALL_TABS.length;
    const button = (act, icon, text, disabled=false) =>
      '<button data-action="'+act+'" aria-label="'+text+'" title="'+text+'"'+(disabled?' disabled':'')+'>'+Icon(icon)+'</button>';
    function row(id,i) {
      const t=ALL_TABS.find(t=>t.id===id);
      const controls = i<0 ? button('add','plus','Add '+t.title) :
        button('left','left','Move '+t.title+' left',i===0)+
        button('right','right','Move '+t.title+' right',i===draft.length-1)+
        button('remove','minus',draft.length===1?'Keep at least one tab':'Remove '+t.title,draft.length===1);
      return '<div class="tab-option" data-id="'+id+'">'+Icon(t.icon)+'<b>'+t.title+'</b>'+controls+'</div>';
    }
    choices.innerHTML='<h3>On the island</h3>'+draft.map(row).join('')+
      (hidden.length?'<h3>Available</h3>'+hidden.map(t=>row(t.id,-1)).join(''):'');
    if(focusId) {
      const target=choices.querySelector('[data-id="'+focusId+'"]');
      (target.querySelector('[data-action="'+action+'"]:enabled') || target.querySelector('button:enabled') || $('#tabSave')).focus({preventScroll:true});
    }
    refit();
  }
  edit.onclick=()=>{
    if(!editor.hidden) return closeTabEditor(true);
    draft=TABS.map(t=>t.id);
    $('#tabError').textContent='';
    hideTools();editor.hidden=false;fitDock();
    pickWidgets(state.settings.homeWidgets);
    edit.setAttribute('aria-expanded','true');
    paint();
    editor.scrollTop=0;
    $('#tabSave').focus({preventScroll:true});
  };
  choices.onclick=e=>{
    const button=e.target.closest('button:enabled');
    if(!button)return;
    const id=button.parentElement.dataset.id,i=draft.indexOf(id),act=button.dataset.action;
    if(act==='add')draft.push(id);
    else if(act==='remove')draft.splice(i,1);
    else {const j=i+(act==='left'?-1:1);[draft[i],draft[j]]=[draft[j],draft[i]]}
    paint(id,act);
  };
  $('#tabReset').onclick=()=>{draft=[...DEFAULT_TABS];pickWidgets();paint()};
  $('#tabCancel').onclick=()=>closeTabEditor(true);
  $('#tabSave').onclick=async()=>{
    const list=draft.slice();
    editor.inert=true;
    try{
      await hd.saveSettings({islandTabs:list,homeWidgets:[...document.querySelectorAll('#widgetsPick select')].map(s=>s.value)});
      buildTabs(list);
      closeTabEditor(true);
      if(ui.open)edit.focus({preventScroll:true});
    }catch{
      $('#tabError').textContent='Could not save tabs. Try again.';
    }finally{editor.inert=false}
  };
})();
