(() => {
  const button = document.getElementById('quickWheel');
  button.innerHTML = Icon('wheel');
  function show(e) {
    e.preventDefault();
    e.stopPropagation();
    window.__TAURI__.core.invoke('hd', {ch:'wheel:toggle', args:[]});
  }
  document.addEventListener('keyup',e=>{
    if(e.key==='Tab'&&state.settings.wheelRelease)window.__TAURI__.core.invoke('hd',{ch:'wheel:release',args:[]});
  });
  button.addEventListener('click', show);
  document.getElementById('homeWheel')?.addEventListener('click', show);
  document.addEventListener('keydown', e => {
    if (e.target.closest('#assistant') || document.querySelector('#tabEditor:not([hidden])')) return;
    if (e.key !== 'Tab' || e.defaultPrevented || e.isComposing || e.ctrlKey || e.altKey || e.shiftKey || e.metaKey ||
        e.target.isContentEditable || e.target.closest('input,textarea,select,[role="textbox"],[role="dialog"]') ||
        document.querySelector('.modal.show') || state.settings.wheelTab === false) return;
    if (e.repeat) return e.preventDefault();
    show(e);
  });
})();