// A closed sample catalog. No desktop, clipboard or network access for searches.
const get = id => document.getElementById(id)
const field = get('query'), rows = get('rows'), statusLine = get('status')
const paths = {
  folder:'M2 5h7l2 3h11v12H2Z',
  app:'M3 3h18v18H3ZM3 9h18M9 9v12',
  search:'M17 10a7 7 0 1 1-14 0 7 7 0 0 1 14 0Zm-2 5 6 6',
  clip:'M8 5H4v16h16V5h-4M8 3h8v5H8ZM8 13h8m-8 4h6',
  answer:'M4 9h16M4 15h16',
  file:'M5 2h9l5 5v15H5ZM14 2v6h5M9 13h6m-6 4h4',
  terminal:'M4 5l7 7-7 7m9-1h7'
}
const catalog=[
  ['File Explorer','Application','folder','files explorer'],
  ['Terminal','Application','terminal','wt shell'],
  ['Search Files','Ctrl + Alt + D','search','seek docs find'],
  ['Clipboard History','Ctrl + H','clip','copy paste'],
  ['Notepad','Application','app','note editor'],
  ['Downloads','Folder','folder','download'],
  ['Calculator','Application','answer','calc'],
  ['Display Settings','Command','app','screen monitor'],
  ['Visual Studio Code','Application','app','code vscode vsc']
]
const files=['Project notes.md','Project archive','Project budget.xlsx','Project brief.pdf','Project timeline.csv'].map(name=>[name,name==='Project archive'?'Folder':'File',name==='Project archive'?'folder':'file',''])
const clips=['Kite release checklist','Design review on Thursday','cargo build --release','Confirm the keyboard shortcuts'].map(name=>[name,'Text','clip',''])
let data=catalog, results=[], index=0
function math(q) {
  const match=q.match(/^(-?\d+(?:\.\d+)?)\s*([+*/-])\s*(-?\d+(?:\.\d+)?)$/)
  if(!match) return
  const a=Number(match[1]),b=Number(match[3])
  const value={'+':a+b,'-':a-b,'*':a*b,'/':a/b}[match[2]]
  if(Number.isFinite(value))return [String(Number(value.toPrecision(12))),'Calculator','answer','']
}
function select(i){
  index=i
  Array.from(rows.children).forEach((el,n)=>el.setAttribute('aria-selected',String(i===n)))
  if(results.length) field.setAttribute('aria-activedescendant','result-'+i)
  else field.removeAttribute('aria-activedescendant')
}
function open(i){
  const entry=results[i]
  if(!entry) return
  const [name,kind]=entry
  if(data===catalog && (name==='Search Files'||name==='Clipboard History')){
    data=name==='Search Files'?files:clips
    field.value=''
    render()
  }else{
    statusLine.textContent=(kind==='Calculator'||kind==='Text'?'Would copy ':'Would open ')+name
  }
  field.focus({preventScroll:true})
}
function render(){
  const q=field.value.toLowerCase().trim()
  const answer=data===catalog&&math(q)
  results=answer?[answer]:data.filter(([name,,,terms])=>(name+' '+terms).toLowerCase().includes(q)).slice(0,6)
  rows.replaceChildren()
  get('scope').textContent=data===files?'Sample files':data===clips?'Sample clips':q?'Results':'Suggestions'
  field.placeholder=data===files?'Search sample files…':data===clips?'Search sample clips…':'Search apps and commands…'
  statusLine.textContent=data===catalog?'Kite':'Esc to return'
  if(!results.length){
    const p=document.createElement('p')
    p.textContent='No sample matches. Press Esc to start over.'
    rows.append(p)
    field.removeAttribute('aria-activedescendant')
    return
  }
  results.forEach(([name,kind,icon],i)=>{
    const el=document.createElement('div')
    el.id='result-'+i
    el.className='option'
    el.setAttribute('role','option')
    const svg=document.createElementNS('http://www.w3.org/2000/svg','svg')
    for(const [key,value] of Object.entries({width:20,height:20,viewBox:'0 0 24 24',fill:'none',stroke:icon==='folder'?'#ffbf69':icon==='answer'?'#87e1b9':'currentColor','stroke-width':1.6,'stroke-linejoin':'round','aria-hidden':'true'}))svg.setAttribute(key,value)
    const path=document.createElementNS(svg.namespaceURI,'path')
    path.setAttribute('d',paths[icon])
    svg.append(path)
    const title=document.createElement('span'),type=document.createElement('small')
    title.textContent=name
    type.textContent=kind
    el.append(svg,title,type)
    el.addEventListener('mousemove',()=>select(i))
    el.addEventListener('click',()=>open(i))
    rows.append(el)
  })
  select(0)
}
function search(value){
  data=catalog
  field.value=value
  render()
  field.focus({preventScroll:true})
}
field.addEventListener('input',render)
field.addEventListener('keydown',event=>{
  if(event.isComposing)return
  if(event.key==='Escape')search('')
  else if(event.key==='Enter')open(index)
  else if(results.length && ['ArrowUp','ArrowDown'].includes(event.key)){
    event.preventDefault()
    select((index+(event.key==='ArrowUp'?-1:1)+results.length)%results.length)
  }
})
get('reset').addEventListener('click',()=>search(''))
document.querySelectorAll('[data-query]').forEach(b=>b.addEventListener('click',()=>search(b.dataset.query)))
document.querySelectorAll('a[href="#demo"]').forEach(a=>a.addEventListener('click',event=>{
  event.preventDefault()
  get('demo').scrollIntoView({block:'start'})
  search('')
}))
get('share').addEventListener('click',async event=>{
  const url=document.querySelector('link[rel=canonical]').href
  const button=event.currentTarget
  try{
    if(navigator.share){await navigator.share({title:document.title,url});return}
    await navigator.clipboard.writeText(url)
    button.textContent='Link copied'
    setTimeout(()=>button.textContent='Share Kite',2200)
  }catch(error){
    if(error.name!=='AbortError')window.prompt('Copy this link',url)
  }
})
render()

const shots=document.querySelectorAll('.shot')
const choices=document.querySelectorAll('.choices button')
choices.forEach((choice,i)=>choice.addEventListener('click',()=>{
  choices.forEach((b,n)=>b.setAttribute('aria-pressed',String(i===n)))
  shots.forEach((shot,n)=>shot.hidden=n!==i)
}))
if('IntersectionObserver' in window){
  const observer=new IntersectionObserver(entries=>entries.forEach(entry=>{
    if(!entry.isIntersecting)return
    entry.target.classList.add('in-view')
    observer.unobserve(entry.target)
  }),{threshold:0.16})
  document.querySelectorAll('.pair').forEach(el=>observer.observe(el))
}
