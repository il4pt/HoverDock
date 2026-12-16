const test=require('node:test');
const assert=require('node:assert/strict');
const vm=require('node:vm');
const fs=require('node:fs');
const path=require('node:path');
const js=fs.readFileSync(path.join(__dirname,'../src/renderer/lyrics.js'),'utf8');
test('timed lyrics respect opt-in, repeated timestamps, seeking and track changes',async()=>{
 const media={has:true,title:'Test',key:'a',pos:3000,playing:false};
 const listeners=new Set();
 const lyric={classList:{remove(){}},removeAttribute(){},setAttribute(){}};
 let apply,requests=0;
 const context={
  document:{querySelector:s=>s==='#player'?null:{insertAdjacentHTML(){},nextElementSibling:{querySelector:s=>s==='.lyric-line'?lyric:{}}},createElement:()=>lyric,documentElement:{classList:{toggle(){}}}},
  window:{__TAURI__:{event:{listen(){}}}},
  Widgets:{mediaState:{media,listeners}},clearTimeout,setTimeout,
  hd:{getState:async()=>({settings:{}}),onState:f=>apply=f},
  Plus:{call:async()=>{requests++;return {lrc:'[00:02.00][00:08.00]repeat\n[00:05.00]middle'}}}
 };
 vm.runInNewContext(js,context);
 await new Promise(r=>setImmediate(r));assert.equal(requests,0);
 apply({settings:{liveLyrics:true}});await new Promise(r=>setImmediate(r));
 assert.equal(lyric.textContent,'repeat');
 for(const [pos,expected] of [[6100,'middle'],[9000,'repeat'],[100,'']]){
  media.pos=pos;listeners.forEach(f=>f());assert.equal(lyric.textContent,expected);
 }
 assert.equal(requests,1);
 media.key='b';listeners.forEach(f=>f());apply({settings:{liveLyrics:false}});
 await new Promise(r=>setImmediate(r));assert.equal(requests,2);assert.equal(lyric.textContent,'');
});
