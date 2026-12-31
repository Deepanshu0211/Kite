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
  ['Switch Windows','Ctrl + W','app','tasks switcher'],
  ['Quicklinks','Ctrl + L','search','urls bookmarks'],
  ['Search Snippets','Ctrl + S','clip','saved text'],
  ['Search Files','Ctrl + F','search','seek docs find'],
  ['Clipboard History','Ctrl + H','clip','copy paste'],
  ['Notepad','Application','app','note editor'],
  ['Downloads','Folder','folder','download'],
  ['Calculator','Application','answer','calc'],
  ['Display Settings','Command','app','screen monitor'],
  ['Visual Studio Code','Application','app','code vscode vsc']
]
const files=['Project notes.md','Project archive','Project budget.xlsx','Project brief.pdf','Project timeline.csv'].map(name=>[name,name==='Project archive'?'Folder':'File',name==='Project archive'?'folder':'file',''])
const clips=['Kite release checklist','Design review on Thursday','cargo build --release','Confirm the keyboard shortcuts'].map(name=>[name,'Text','clip',''])
const windowsList=['Kite - Visual Studio Code','Meeting notes - Notepad','Documents - File Explorer','Rust documentation - Microsoft Edge'].map(name=>[name,'Window','app',''])
const links=[['GitHub','gh','search','gh'],['YouTube','yt','search','yt'],['Google Maps','maps','search','maps']]
const snippets=[['Email signature',';sig','clip',';sig'],['Meeting follow-up',';thanks','clip',';thanks']]
const views=new Map([['Search Files',files],['Clipboard History',clips],['Switch Windows',windowsList],['Quicklinks',links],['Search Snippets',snippets]])
const usage=new Map()
let launches=0
function suggestions(){
  return [...catalog].sort(([a],[b])=>{
    const first=usage.get(a),second=usage.get(b)
    return (second?.count||0)-(first?.count||0)||(second?.last||0)-(first?.last||0)
  }).slice(0,6)
}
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
  if(data===catalog && views.has(name)){
    data=views.get(name)
    field.value=''
    render()
  }else if(kind==='Application'){
    usage.set(name,{count:(usage.get(name)?.count||0)+1,last:++launches})
    search('')
    statusLine.textContent='Would open '+name
  }else if(kind.startsWith(';')){
    statusLine.textContent='Would paste “'+(kind===';sig'?'Thanks, Alex':'Thanks! I’ll send the budget today.')+'”'
  }else if(kind==='Window'){
    statusLine.textContent='Would switch to '+name
  }else{
    statusLine.textContent=(kind==='Calculator'||kind==='Text'?'Would copy ':'Would open ')+name
  }
  field.focus({preventScroll:true})
}
function render(){
  const q=field.value.toLowerCase().trim()
  document.querySelectorAll('[data-query]').forEach(b=>b.classList.toggle('active',q===b.dataset.query && data===(views.get(b.dataset.view)||catalog)))
  get('run').disabled=false
  const answer=data===catalog&&math(q)
  const quick=(data===catalog||data===links)&&links.find(([,word])=>q===word||q.startsWith(word+' '))
  const source=data===catalog&&q.startsWith(';')?snippets:data
  const topic=quick?field.value.trim().slice(quick[1].length).trim():''
  if(quick) results=[[quick[0]+(topic?' · '+topic:''),quick[1],'search','']]
  else if(answer) results=[answer]
  else if(!q&&data===catalog) results=suggestions()
  else results=source.filter(([name,,,terms])=>(name+' '+terms).toLowerCase().includes(q)).slice(0,6)
  rows.replaceChildren()
  const section=quick?'quicklinks':source===snippets?'snippets':data===windowsList?'windows':data===links?'quicklinks':data===files?'files':data===clips?'clips':''
  get('scope').textContent=section?'Sample '+section:q?'Results':launches?'Most used':'Suggestions'
  field.placeholder=section?'Search sample '+section+'…':'Search apps, files…'
  statusLine.textContent=data===catalog?'Kite':'Esc to return'
  if(!results.length){
    get("run").disabled=true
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
function search(value,view){
  data=views.get(view)||catalog
  field.value=value
  render()
  field.focus({preventScroll:true})
}
get('run').addEventListener('click',()=>open(index))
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
document.querySelectorAll('[data-query]').forEach(b=>b.addEventListener('click',()=>search(b.dataset.query,b.dataset.view)))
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
const preset=new URLSearchParams(location.search).get('try')
const example=Array.from(document.querySelectorAll('[data-query]')).find(b=>b.dataset.query===preset)
if(example && location.hash==='#demo'){
  data=views.get(example.dataset.view)||catalog
  field.value=example.dataset.query
}
render()

const shots=document.querySelectorAll('.shot')
const choices=document.querySelectorAll('.choices button')
choices.forEach((choice,i)=>choice.addEventListener('click',()=>{
  get('feature-text').textContent=descriptions[i]
  choices.forEach((b,n)=>b.setAttribute('aria-pressed',String(i===n)))
  shots.forEach((shot,n)=>shot.hidden=n!==i)
}))

const descriptions=[
  get('feature-text').textContent,
  'Press Ctrl+W and type part of a window title. Kite restores minimized windows, too. Press F5 to refresh the list.',
  'Press Ctrl+L to browse quicklinks or Ctrl+N there to add your own. Type gh rust in the launcher to search GitHub for Rust.',
  'Save a signature or a common reply with Ctrl+S, then Ctrl+N. Type a keyword like ;sig in Kite to paste it. You can switch to copy only.'
]

// The link still reaches the release page if native dialogs are unavailable.
const packages=get('packages')
get('download-linux').addEventListener('click',event=>{
  if(!packages.showModal||event.ctrlKey||event.metaKey||event.shiftKey||event.altKey)return
  event.preventDefault()
  packages.showModal()
})
packages.addEventListener('click',event=>{
  if(event.target!==packages)return
  const bounds=packages.getBoundingClientRect()
  if(event.clientX<bounds.left||event.clientX>bounds.right||event.clientY<bounds.top||event.clientY>bounds.bottom)packages.close()
})

const slider=get('release')
const metric=get('metric')
const ticks=document.querySelector('.ticks')
const platformButtons=document.querySelectorAll('[data-platform]')
const percentileButtons=document.querySelectorAll('#percentiles button')
const linuxRelease=get('linux-release')
const samples=get('samples')
const windowsSamples=samples.href
const options={
  windows:Array.from(metric.options),
  linux:[new Option('256 entries','small'),new Option('10,000 entries','expanded'),new Option('Executable size','exe_bytes')]
}
const selectedMetric={windows:metric.value,linux:'small'}
let platform='windows', percentile=0
linuxReleases.forEach((row,i)=>linuxRelease.add(new Option('v'+row.version,String(i))))
linuxRelease.selectedIndex=linuxReleases.length-1
linuxRelease.disabled=linuxReleases.length===1
const captions={
  local:['µs',r=>'Median time to rank '+r.entries+' local entries across 10,000 searches.'],
  expanded:['ms',()=> 'Median time to rank a larger catalog of 10,000 entries over 2,000 searches.'],
  indexed:['ms',()=> 'Median of 25 Windows Search lookups on an open connection. Excludes typing delay and drawing.'],
  history:['µs',()=> 'Median time to filter 50 sample text clips over 2,000 searches.'],
  aliases:['µs',()=> 'Median time to rank 1,000 app entries with 2,000 aliases.'],
  windows:['µs',()=> 'Median time to search 50 sample window titles. Excludes window discovery and switching.'],
  quicklinks:['µs',()=> 'Median time to find a keyword among 100 quicklinks and build the URL.'],
  snippets:['µs',()=> 'Median time to filter 1,000 sample snippets. Excludes clipboard access and pasting.'],
  command:['ms',()=> 'Median time from the Search Files shortcut message to drawing the Files view.'],
  first_frame:['ms',()=> 'Time from starting window creation to the first drawing, measured once.'],
  validation:['ms',()=> 'Median of 25 checks for changes to shortcuts and package registration. A full scan is timed separately.'],
  working_set_bytes:['MiB',()=> 'Resident memory, including shared pages, five seconds after starting Kite in the tray.'],
  reopen:['ms',()=> 'Median of 25 reopens, from shortcut message to drawing. Excludes physical key delivery and screen refresh.'],
  typing:['ms',()=> 'Median of 120 edits, from the input change to drawing the results.'],
  discovery:['ms',()=> 'One full scan of installed apps and shortcuts, including building the search index.'],
  exe_bytes:['KiB',()=> 'Size of the portable Windows executable. The download contains the launcher and its icons.'],
  private_bytes:['MiB',()=> 'Private memory five seconds after launching Kite in the tray with fresh preferences.']
}
const figure=get('figure'), digits=get('digits'), unitLabel=get('unit')
const reducedMotion=matchMedia('(prefers-reduced-motion: reduce)')
let counterFrame, previousMetric, shown

function showFigure(value,unit,key){
  cancelAnimationFrame(counterFrame)
  const changed=previousMetric!==key
  const missing=value===undefined
  const target=missing?null:Number(value.replaceAll(',',''))
  const from=changed||shown==null?0:shown
  const entrance=changed||missing||shown==null
  const animated=previousMetric!==undefined&&!reducedMotion.matches
  previousMetric=key
  figure.classList.toggle('long',!missing&&value.length>=7)
  unitLabel.textContent=missing?'':' '+unit
  // Announce only the final measurement, never the intermediate frames.
  get('measurement').textContent=missing?'No measurement':value+' '+unit
  if(entrance){
    figure.getAnimations().forEach(a=>a.cancel())
    if(animated)figure.animate(
      [{opacity:.15,transform:'translateY(.055em)'},{opacity:1,transform:'translateY(0)'}],
      {duration:260,easing:'cubic-bezier(.2,.7,.2,1)'}
    )
  }
  if(!animated||missing||from===target){
    shown=target
    digits.textContent=value??'–'
    return
  }
  const places=value.split('.')[1]?.length??0
  const format=new Intl.NumberFormat('en-US',{minimumFractionDigits:places,maximumFractionDigits:places})
  const start=performance.now()
  function draw(now){
    const t=Math.max(0,Math.min(1,(now-start)/420))
    shown=from+(target-from)*(1-(1-t)**3)
    digits.textContent=t===1?value:format.format(shown)
    if(t<1)counterFrame=requestAnimationFrame(draw)
  }
  draw(start)
}
function updateLinux(){
  const row=linuxReleases[linuxRelease.selectedIndex]
  const key=metric.value
  const size=key==='exe_bytes'
  get('percentiles').hidden=size
  get('binary-info').hidden=!size
  if(size){
    showFigure(row.exe_bytes,'KiB','linux-size')
    get('method').textContent='Size of the unpacked Linux executable. The Debian package and portable archive contain the same binary.'
    return
  }
  const small=key==='small'
  const workload=small?'256 entries over 1,000 searches':'10,000 entries over 200 searches'
  const stat=['Median','95th percentile','99th percentile'][percentile]
  showFigure(row[key][percentile],small?'µs':'ms','linux-'+key)
  get('method').textContent=stat+' for ranking '+workload+'. Synthetic data on Debian 12 under QEMU emulation.'
  percentileButtons.forEach((button,i)=>button.setAttribute('aria-pressed',String(i===percentile)))
}
function updateMetric(){
  if(platform==='linux')return updateLinux()
  const row=releases[Number(slider.value)]
  const key=metric.value
  get('version').textContent='v'+row.version
  slider.setAttribute('aria-valuetext','Version '+row.version)
  const [unit,label]=captions[key]
  const measured=Object.hasOwn(row,key)
  showFigure(row[key],unit,key)
  if(measured){
    const context=['typing','reopen','command','first_frame'].includes(key)?row.ui:row.desktop
    const extra=row.locked?.[key]?' The locked run took '+row.locked[key]+' '+unit+'.':''
    get('method').textContent=label(row)+(key==='exe_bytes'?'':context==='locked'?' Windows 11, locked session.':' Windows 11, interactive session.')+extra
  }else{
    const first=releases.find(r=>Object.hasOwn(r,key))
    get('method').textContent='No measurement for this release. Choose v'+first.version+' or later.'
  }
  Array.from(ticks.children).forEach((el,n)=>el.setAttribute('aria-pressed',String(n===Number(slider.value))))
}
platformButtons.forEach(button=>button.addEventListener('click',()=>{
  if(platform===button.dataset.platform)return
  selectedMetric[platform]=metric.value
  platform=button.dataset.platform
  platformButtons.forEach(el=>el.setAttribute('aria-pressed',String(el===button)))
  get('windows-controls').hidden=platform!=='windows'
  get('linux-controls').hidden=platform!=='linux'
  metric.replaceChildren(...options[platform])
  metric.value=selectedMetric[platform]
  samples.href=platform==='linux'?windowsSamples.replace('benchmarks/README.md','benchmarks/linux/README.md'):windowsSamples
  updateMetric()
}))
percentileButtons.forEach((button,i)=>button.addEventListener('click',()=>{
  percentile=i
  updateMetric()
}))
linuxRelease.addEventListener('change',updateMetric)
slider.max=String(releases.length-1)
slider.value=slider.max
releases.forEach((row,n)=>{
  const tick=document.createElement('button')
  tick.textContent=row.version
  tick.addEventListener('click',()=>{slider.value=String(n);updateMetric()})
  ticks.append(tick)
})
slider.addEventListener('input',updateMetric)
metric.addEventListener('change',updateMetric)
reducedMotion.addEventListener('change',()=>{
  if(reducedMotion.matches){
    figure.getAnimations().forEach(a=>a.cancel())
    updateMetric()
  }
})
updateMetric()

if('IntersectionObserver' in window && matchMedia('(prefers-reduced-motion: no-preference)').matches){
  const observer=new IntersectionObserver(entries=>{
    for(const {target,isIntersecting} of entries)if(isIntersecting){
      target.classList.add('reveal')
      observer.unobserve(target)
    }
  },{threshold:.08})
  document.querySelectorAll('.instructions>*,.examples button,.palette,.features h2,.gallery>*,.speed>*,.faq>div,footer>*').forEach(el=>observer.observe(el))
}
