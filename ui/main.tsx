import {useState} from 'react'
import {createRoot} from 'react-dom/client'
import {flushSync} from 'react-dom'
import {parsePatch,formatPatch} from 'diff'
import {Composer, ComposerBar,ComposerToolbar,ComposerActions,ComposerAttachButton,ComposerSend} from './elements/composer'
import {CodeBlock,CodeBlockHeader,CodeBlockTitle,CodeBlockActions,CodeBlockCopyButton,CodeBlockContent,CodeBlockLine} from './elements/code-block'
import {ReviewableDiff} from './elements/reviewable-diff'
import {FileTree} from './elements/file-tree'
import {FlowGraph} from './elements/flow-graph'
import {AgentPlan} from './elements/agent-plan'

import highlighter from 'highlight.js/lib/core'
import js from 'highlight.js/lib/languages/javascript'
import ts from 'highlight.js/lib/languages/typescript'
import rust from 'highlight.js/lib/languages/rust'
import python from 'highlight.js/lib/languages/python'
import json from 'highlight.js/lib/languages/json'
import css from 'highlight.js/lib/languages/css'
import bash from 'highlight.js/lib/languages/bash'
for(const [name,language] of Object.entries({javascript:js,typescript:ts,rust,python,json,css,bash}))highlighter.registerLanguage(name,language)

function numbered(code,lang){
 if(code.length>16000||!highlighter.getLanguage(lang))return code
 return code.split('\n').map((line,i)=>{
   if(!line||line.length>700)return <CodeBlockLine key={i}>{line}</CodeBlockLine>
   // highlight.js escapes source text before returning its token spans.
   const html=highlighter.highlight(line,{language:lang,ignoreIllegals:true}).value
   return <CodeBlockLine key={i}><span dangerouslySetInnerHTML={{__html:html}}/></CodeBlockLine>
 })
}

function Graph({paths}){
 const nodes=[],edges=[],seen=new Map()
 paths.forEach((labels,row)=>{
   let from
   labels.forEach((label,column)=>{
     const id=column+':'+label
     if(!seen.has(id)){
       seen.set(id,true)
       nodes.push({id,label,column,row,state:column===0?'active':'pending'})
     }
     if(from&&!edges.some(e=>e.from===from&&e.to===id))edges.push({from,to:id})
     from=id
   })
 })
 return <FlowGraph className="max-w-none" nodes={nodes} edges={edges} visibleCount={nodes.length}/>
}
function Plan({steps}){
 const [index,set]=useState(0)
 return <section className="hd-plan"><AgentPlan className="max-w-none" steps={steps} activeIndex={index}/>
 <div className="hd-tools"><button disabled={!index} onClick={()=>set(index-1)}>Undo</button>
 <button disabled={index===steps.length} onClick={()=>set(index+1)}>{index===steps.length?'Completed':'Complete step'}</button></div></section>
}
function Review({file,name}){
 const [decisions,set]=useState({}), [status,notify]=useState('')
 const choose=decision=>id=>{set({...decisions,[id]:decision});notify('')}
 const hunks=file.hunks.map((h,i)=>({
   id:String(i),decision:decisions[i]||'pending',range:'@@ -'+h.oldStart+','+h.oldLines+' +'+h.newStart+','+h.newLines+' @@',
   lines:h.lines.map(s=>({kind:s[0]==='+'?'added':s[0]==='-'?'removed':'context',text:s.slice(1)}))
 }))
 async function copy(){
   let shift=0
   const selected=file.hunks.flatMap((h,i)=>{
     if(decisions[i]!=='kept')return []
     const newStart=h.oldStart+shift
     shift+=h.newLines-h.oldLines
     return [{...h,newStart,lines:[...h.lines]}]
   })
   try{await navigator.clipboard.writeText(formatPatch({...file,hunks:selected}));notify('Patch copied')}
   catch{notify('Clipboard unavailable')}
 }
 return <section><ReviewableDiff className="max-w-none" filename={name} hunks={hunks}
 onKeep={choose('kept')} onDiscard={choose('discarded')} onApply={copy}/>
 {Object.keys(decisions).length>0&&<div className="hd-tools"><span role="status">{status}</span>
 <button onClick={()=>{set({});notify('')}}>Reset review</button></div>}</section>
}
function Changes({files}){
 const nodes=[],folders=new Set(),paths=[]
 let plus=0,minus=0
 const names=files.map((file,i)=>{
   const name=(file.newFileName==='/dev/null'?file.oldFileName:file.newFileName||file.oldFileName)?.replace(/^[ab]\//,'')||'Change '+(i+1)
   const parts=name.split('/'),leaf=parts.pop()
   parts.forEach((part,depth)=>{
     const path=parts.slice(0,depth+1).join('/')
     if(!folders.has(path)){folders.add(path);nodes.push({path,name:part,depth,kind:'folder'})}
   })
   let additions=0,deletions=0
   for(const h of file.hunks)for(const l of h.lines){if(l[0]==='+')additions++;if(l[0]==='-')deletions++}
   plus+=additions;minus+=deletions
   nodes.push({path:name+'#'+i,name:leaf,depth:parts.length,kind:'file',additions,deletions})
   paths.push(['Proposal',name,'+'+additions+' / −'+deletions])
   return name
 })
 return <><FileTree className="max-w-none" nodes={nodes} visibleCount={nodes.length} totalAdditions={plus} totalDeletions={minus}/>
 <details><summary>Change graph</summary><Graph paths={paths}/></details>
 {files.map((file,i)=><Review key={i} file={file} name={names[i]}/>)}</>
}
function Block({source}){
 const first=source.indexOf('\n')
 const lang=first<0?'':source.slice(0,first).trim().toLowerCase().split(/\s+/)[0]
 const code=source.slice(first+1).replace(/\n$/,'')
 const lines=code.split('\n').map(s=>s.trim()).filter(Boolean)
 if(lang==='plan'&&lines.length)return <Plan steps={lines.map(s=>s.replace(/^(?:[-*]|\d+[.)])\s+(?:\[[ x]\]\s*)?/i,''))}/>
 if(lang==='flow'&&lines.length&&lines.length<=40){
   const paths=lines.map(l=>l.split(/\s*(?:->|→)\s*/).filter(Boolean))
   if(paths.every(p=>p.length>1&&p.length<=12))return <Graph paths={paths}/>
 }
 if(['diff','patch'].includes(lang)){
   try{
     const files=parsePatch(code+'\n')
     if(files.length&&files.length<=40&&files.every(f=>f.oldFileName && f.newFileName && f.hunks.length&&f.hunks.every(h=>
       h.lines.filter(l=>' -'.includes(l[0])).length===h.oldLines&&h.lines.filter(l=>' +'.includes(l[0])).length===h.newLines
     )))return <Changes files={files}/>
   }catch{}
 }
 return <CodeBlock><CodeBlockHeader><CodeBlockTitle>{lang||'text'}</CodeBlockTitle>
 <CodeBlockActions><CodeBlockCopyButton value={code}/></CodeBlockActions></CodeBlockHeader>
 <CodeBlockContent lineNumbers>{numbered(code,lang)}</CodeBlockContent></CodeBlock>
}
const instructions={
 Ask:'',
 Plan:'Return a fenced block labelled plan, one concise actionable step per line. No heading inside.',
 Review:'Suggest edits as a fenced diff block with valid unified diff, --- a/path and +++ b/path headers and accurate @@ line counts. Explain if no changes are needed.',
 Graph:'Return a fenced flow block. Each line is a path of 2 to 5 short labels separated by ->. Repeat shared prefixes for branches.'
}
function Input({busy,mode,select,submit}){
 return <Composer><ComposerBar className="gap-1 rounded-2xl px-3 py-2">
 <textarea id="aiInput" rows={2} maxLength={7500} aria-label="Message" placeholder="Ask anything…   Shift + Enter for a new line"/>
 <ComposerToolbar><ComposerActions><ComposerAttachButton id="aiAttach" title="Attach text · 24 KB"/>
 {Object.keys(instructions).map(key=><button type="button" key={key} className="hd-mode" aria-pressed={key===mode} disabled={busy} onClick={()=>select(key)}>{key}</button>)}
 </ComposerActions><ComposerSend id="aiSend" idle={false} streaming={busy} onClick={submit}/></ComposerToolbar>
 </ComposerBar></Composer>
}
let root
const answers=new WeakMap()
window.HDUI={
 instructions,
 composer(el,props){
   root??=createRoot(el)
   flushSync(()=>root.render(<Input {...props}/>))
 },
 answer(m){
   if(!answers.has(m)){
     const el=document.createElement('div')
     el.className='hd-ui dark hd-answer'
     const chunks=m.content.replace(/\r\n/g,'\n').split('```')
     const view=chunks.map((s,i)=>i%2&&i<chunks.length-1?<Block key={i} source={s}/>:s.trim()?<p key={i}>{s.trim()}</p>:null)
     flushSync(()=>createRoot(el).render(view))
     answers.set(m,el)
   }
   return answers.get(m)
 }
}
