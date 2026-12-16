const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const vm = require('node:vm');
const path = require('node:path');

async function setup(settings,foreground="code") {
  const calls = [], nodes = new Map(), handlers = {};
  const element = () => ({
    style: {setProperty(){}}, classList: {add(){}, remove(){}, toggle(){}},
    children: [], hidden: true, value: '',
    append(...children){this.children.push(...children)},
    focus(){this.onfocus?.()}, blur(){}, setAttribute(k,v){this[k]=v},
    replaceChildren(...items){this.children=items}
  });
  const get = key => {
    if(!nodes.has(key)) nodes.set(key,element());
    return nodes.get(key);
  };
  const document = {
    querySelector:get,createElement:element,createElementNS:element,
    addEventListener(k,fn){handlers[k]=fn}
  };
  const window = {addEventListener(){},__TAURI__:{
    event:{listen(k,cb){handlers[k]=cb}},
    core:{async invoke(_, {ch,args}){
      calls.push([ch,...args]);
      if(ch==='state:get')return {settings,commands:[]};
      if(ch==='plus:foreground')return foreground;
      if(args[0]==='state')return {windows:true,awake:false};
      if(ch==='apps:list')return {apps:[{builtin:true,id:'vscode',name:'VS Code'}]};
    }}
  }};
  if(settings){
    document.getElementById=()=>null;
    vm.runInNewContext(fs.readFileSync(path.join(__dirname,'../src/renderer/plus.js'),'utf8'),{document,window});
  }
  const code=fs.readFileSync(path.join(__dirname,'../src/renderer/wheel.js'),'utf8');
  vm.runInNewContext(code,{window,document,Icon:id=>id,clearInterval,setInterval});
  await new Promise(resolve=>setImmediate(resolve));
  function key(k,opts={}){
    let prevented=false;
    handlers.keydown({key:k,preventDefault(){prevented=true},...opts});
    return prevented;
  }
  return {get,calls,key,handlers,plus:window.Plus};
}
test('eight positions, keyboard wrap and tools submenu',async()=>{
  const {get,key,calls}=await setup();
  const buttons=get('#labels').children;
  assert.equal(buttons.length,8);
  assert.equal(new Set(buttons.map(b=>b.style.left+','+b.style.top)).size,8);
  key('ArrowLeft');
  assert.equal(get('#hint').textContent,'File shelf');
  key('Tab');
  assert.equal(get('#hint').textContent,'Apps');
  key('7');
  assert.equal(buttons[6]['aria-label'],'Taskbar');
  key('7');
  assert.deepEqual(calls.at(-1),['wheel:action','taskbar']);
});
test('quick note consumes its shortcut and keeps text input normal',async()=>{
  const {get,key,calls}=await setup();
  assert.equal(key('2'),true);
  assert.equal(get('form').hidden,false);
  assert.equal(key('2'),false);
  get('textarea').value='Test note';
  await get('form').onsubmit({preventDefault(){}});
  assert.deepEqual(calls.slice(-2),[['notes:append','Test note'],['wheel:action','close']]);
});
test('app shortcuts use the registered app id',async()=>{
  const {key,calls}=await setup();
  key('3');
  await new Promise(resolve=>setImmediate(resolve));
  assert.deepEqual(calls.at(-1),['apps:launch','vscode']);
});
test('app-specific layout, nested folder and back',async()=>{
 const slots=['folder','live','studio','taskbar','focus','clipboard','note','music'];
 const {get,key,plus}=await setup({rings:{Editor:slots}});
 assert.equal(plus.profileFor('CODE',{}),'Editor');
 assert.equal(plus.profileFor('msedge',{}),'Browser');
 assert.equal(plus.profileFor('demo',{gameApps:'demo,other'}),'Game');
 assert.equal(plus.profileFor('explorer',{}),'Default');
 const b=get('#labels').children;
 assert.equal(b[0]['aria-label'],'Folder');
 key('1');assert.equal(b[4]['aria-label'],'Back');
 key('5');assert.equal(b[1]['aria-label'],'Live activity');
});
test('macro dispatches registered actions in order',async()=>{
 const slots=['macro:dev','live','studio','taskbar','focus','clipboard','note','music'];
 const {key,calls}=await setup({rings:{Default:slots},macros:[{name:'dev',ids:['app:vscode','cmd:git']}]});
 key('1');await new Promise(r=>setImmediate(r));
 assert.deepEqual(calls.slice(-3),[['wheel:action','close'],['apps:launch','vscode'],['plus:command','git']]);
});
test('release-to-select only fires for a held shortcut',async()=>{
 const {key,calls,handlers}=await setup({wheelRelease:true});
 key('ArrowRight');handlers['wheel:release']({});
 assert.notDeepEqual(calls.at(-1),['wheel:action','launcher']);
 await new Promise(r=>setTimeout(r,175));handlers['wheel:release']({});
 assert.deepEqual(calls.at(-1),['wheel:action','launcher']);
});