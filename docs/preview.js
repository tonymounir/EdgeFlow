const lessons=[{"icon":"↗","name":"Drag and drop","method":"3 fingers · move together","gesture":"drag","result":"Drag the window","tip":"Point at a title bar first. Move three fingers together without clicking. Lift a finger to drop. Start over text to select it instead.","source":"EdgeFlow","group":"Mac-style gestures"},{"icon":"↘","name":"Open Start","method":"4 fingers · pinch inward","gesture":"pinch","result":"Start menu","tip":"Bring your thumb and three fingertips together. Keep the center still. Lift all four before repeating to close Start.","source":"EdgeFlow","group":"Mac-style gestures"},{"icon":"↖","name":"Reveal desktop","method":"4 fingers · spread outward","gesture":"spread","result":"Show or restore desktop","tip":"Start with four fingertips close together and spread them apart. Repeat to restore your windows.","source":"EdgeFlow","group":"Mac-style gestures"},{"icon":"◎","name":"Pinch and pause","method":"4 fingers · hold after pinching","gesture":"pause","result":"Task View","tip":"Pinch inward, stay together for at least half a second, then lift. A quick lift opens Start instead.","source":"EdgeFlow","group":"Mac-style gestures"},{"icon":"↻","name":"Rotate a PDF","method":"2 fingers · twist in Edge","gesture":"twist","result":"Rotate the page 90°","tip":"Open a PDF in Microsoft Edge. Turn two fingertips around their midpoint at least 40°, then lift. Reverse to turn the other way. EdgeFlow sends Ctrl + [ or ] in Edge, even outside PDFs. Disable it under Pinch if needed.","source":"EdgeFlow","group":"Mac-style gestures"},{"icon":"↔","name":"Switch apps","method":"5 fingers · sideways","gesture":"5h","result":"Window picker","tip":"Slide horizontally to move through open windows. Lift to select. Five fingers keep three-finger drag available.","source":"EdgeFlow","group":"Mac-style gestures"},{"icon":"↕","name":"Start and Search","method":"5 fingers · up or down","gesture":"5v","result":"Up for Start · Down for Search","tip":"Outside Chrome, Edge and Firefox, swipe up for Start or down for Search.","source":"EdgeFlow","group":"Mac-style gestures"},{"icon":"↩","name":"Browser history","method":"5 fingers · up or down","gesture":"5v","result":"Up for Back · Down for Forward","tip":"Use in Chrome, Edge or Firefox. You can also use ordinary two-finger horizontal swipes when the browser supports them.","source":"EdgeFlow","group":"Mac-style gestures"},{"icon":"☷","name":"Quick Settings","method":"5 fingers · tap","gesture":"5t","result":"Windows Quick Settings","tip":"Tap five fingers together and lift. This opens the Windows equivalent of Control Center.","source":"EdgeFlow","group":"Mac-style gestures"},{"icon":"↑","name":"Go Home","method":"3 fingers · swipe up","gesture":"3u","result":"Start menu","tip":"Select Drag in EdgeFlow and enable iPad navigation. This replaces three-finger drag. Swipe up and lift promptly.","source":"iPad mode","group":"iPad navigation mode"},{"icon":"⇡","name":"App Switcher","method":"3 fingers · swipe up and pause","gesture":"3p","result":"Task View","tip":"Select Drag in EdgeFlow and enable iPad navigation. This replaces three-finger drag. Swipe up, pause for half a second, then lift.","source":"iPad mode","group":"iPad navigation mode"},{"icon":"⇄","name":"Change apps","method":"3 fingers · swipe sideways","gesture":"3h","result":"Switch applications","tip":"Select Drag in EdgeFlow and enable iPad navigation. This replaces three-finger drag. Swipe left for Alt + Tab or right for Alt + Shift + Tab.","source":"iPad mode","group":"iPad navigation mode"},{"icon":"↓","name":"Find an app","method":"3 fingers · swipe down","gesture":"3d","result":"Windows Search","tip":"Select Drag in EdgeFlow and enable iPad navigation. This replaces three-finger drag. Swipe down with three fingers moving together.","source":"iPad mode","group":"iPad navigation mode"},{"icon":"↑","name":"Task View","method":"4 fingers · swipe up","gesture":"4u","result":"All open windows","tip":"Slide four fingers upward together, then lift. Select a window or create a new desktop.","source":"Windows","group":"Windows gestures"},{"icon":"↓","name":"Show desktop","method":"4 fingers · swipe down","gesture":"4d","result":"Desktop","tip":"Move four fingers straight down together. Keep their spacing even.","source":"Windows","group":"Windows gestures"},{"icon":"⇄","name":"Switch desktops","method":"4 fingers · left or right","gesture":"4h","result":"Switch virtual desktops","tip":"Swipe sideways with four fingers. You need two desktops. Press Win + Ctrl + D to create one.","source":"Windows","group":"Windows gestures"},{"icon":"⌕","name":"Search","method":"3 fingers · tap","gesture":"3t","result":"Windows Search","tip":"Touch with three fingers at once and quickly lift without moving or clicking.","source":"Windows","group":"Windows gestures"},{"icon":"☷","name":"Notifications","method":"4 fingers · tap","gesture":"4t","result":"Notification center","tip":"Tap four fingers together without swiping or squeezing them.","source":"Windows","group":"Windows gestures"},{"icon":"↕","name":"Scroll","method":"2 fingers · slide","gesture":"2v","result":"Scroll the page","tip":"Move both fingers in parallel. Two-finger scrolling works in the middle of the pad.","source":"Windows","group":"Windows gestures"},{"icon":"±","name":"Zoom","method":"2 fingers · pinch or spread","gesture":"zoom","result":"Zoom in or out","tip":"Spread two fingers to zoom in. Pinch to zoom out in apps that support it.","source":"Windows","group":"Windows gestures"},{"icon":"⋯","name":"Right-click","method":"2 fingers · tap","gesture":"2t","result":"Context menu","tip":"Place the pointer on an item, then tap with two fingers together.","source":"Windows","group":"Windows gestures"},{"icon":"•","name":"Select","method":"1 finger · tap","gesture":"1t","result":"Select an item","tip":"Move the pointer to an item. Tap once in the middle to select it.","source":"Windows","group":"Windows gestures"},{"icon":"↝","name":"Tap and drag","method":"1 finger · double-tap and hold","gesture":"hold","result":"Move a selection","tip":"Tap twice in quick succession. Keep the finger down on the second tap, move, then lift.","source":"Windows","group":"Windows gestures"},{"icon":"◖","name":"Volume","method":"Left edge · 1 finger","gesture":"L","result":"Louder / quieter","tip":"Enter from outside the pad, away from the corners. Slide up for louder or down for quieter. Hold Ctrl + Shift for smaller steps.","source":"EdgeFlow","group":"Edge controls"},{"icon":"☀","name":"Brightness","method":"Right edge · 1 finger","gesture":"R","result":"Brighter / dimmer","tip":"Enter from outside the pad, away from the corners. Slide up to brighten the display or down to dim it. Hold Ctrl + Shift for fine adjustments.","source":"EdgeFlow","group":"Edge controls"},{"icon":"▣","name":"Switch windows","method":"Top edge · 1 finger","gesture":"T","result":"Alt + Tab","tip":"Enter from outside the pad, away from the corners. Slide right for the next window or left for the previous one. Lift to choose the highlighted window.","source":"EdgeFlow","group":"Edge controls"},{"icon":"↔","name":"Horizontal scroll","method":"Bottom edge · 1 finger","gesture":"B","result":"Move content sideways","tip":"Enter from outside the pad, away from the corners. Content follows your finger in a horizontally scrollable window. Lifting stops the scroll immediately.","source":"EdgeFlow","group":"Edge controls"},{"icon":"◤","name":"Toggle desktop","method":"Top left · 1 tap","gesture":"tl1","result":"Desktop","tip":"Tap once without pressing down. Tap again after a pause to restore windows.","source":"EdgeFlow","group":"Corner controls"},{"icon":"◥","name":"Open Task View","method":"Top right · 1 tap","gesture":"tr1","result":"Task View","tip":"Lightly tap once, then lift and wait.","source":"EdgeFlow","group":"Corner controls"},{"icon":"◥","name":"See notifications","method":"Top right · 2 taps","gesture":"tr2","result":"Notification center","tip":"Tap twice quickly in the same spot. No physical click is needed.","source":"EdgeFlow","group":"Corner controls"},{"icon":"◣","name":"Lock your PC","method":"Bottom left · 1 click","gesture":"bl1","result":"Lock screen","tip":"Press until the pad clicks once. This locks your PC immediately when performed on the real pad.","source":"EdgeFlow","group":"Corner controls"},{"icon":"◢","name":"Play or pause","method":"Bottom right · 1 click","gesture":"br1","result":"Play / pause","tip":"Physically click once to control the active media player.","source":"EdgeFlow","group":"Corner controls"},{"icon":"◢","name":"Next track","method":"Bottom right · 2 clicks","gesture":"br2","result":"Skip forward","tip":"Click down twice quickly in the same corner.","source":"EdgeFlow","group":"Corner controls"},{"icon":"◢","name":"Previous track","method":"Bottom right · 3 clicks","gesture":"br3","result":"Go back","tip":"Click down three times quickly without leaving the corner.","source":"EdgeFlow","group":"Corner controls"},{"icon":"＋","name":"Increase zoom","method":"Top left · 2 taps","gesture":"tl2","result":"Zoom in","tip":"Double-tap for one zoom step in a browser or compatible PDF reader. This is a shortcut, not automatic content fitting.","source":"EdgeFlow","group":"Corner controls"},{"icon":"−","name":"Reset zoom","method":"Top left · 3 taps","gesture":"tl3","result":"Default zoom","tip":"Triple-tap quickly to send Ctrl + 0 in a supported app.","source":"EdgeFlow","group":"Corner controls"},{"icon":"▤","name":"Focus the taskbar","method":"Top left · touch and hold","gesture":"tlH","result":"Taskbar","tip":"Rest one finger for half a second to focus the Windows taskbar. Use the arrow keys and Enter to open an app.","source":"EdgeFlow","group":"Corner controls"},{"icon":"▦","name":"Widgets","method":"Top right · touch and hold","gesture":"trH","result":"Widgets board","tip":"Hold a finger still for half a second to open Windows Widgets if available.","source":"EdgeFlow","group":"Corner controls"},{"icon":"☷","name":"Quick Settings","method":"Bottom right · click and hold","gesture":"brH","result":"Quick Settings","tip":"Press until the touchpad clicks, hold for half a second and release.","source":"EdgeFlow","group":"Corner controls"},{"icon":"+","name":"Five-finger tap","method":"5 fingers · tap","gesture":"5t","result":"Example · Take a screenshot","tip":"Choose 5 fingers → Tap → Screenshot. Check for five orange dots on the EdgeFlow map.","source":"Optional","group":"Optional assignments"},{"icon":"+","name":"Browser tabs","method":"5 fingers · sideways","gesture":"5h","result":"Example · Change tabs","tip":"Select the five-finger horizontal swipe, then Custom keys and the Ctrl + Tab preset.","source":"Optional","group":"Optional assignments"},{"icon":"+","name":"Seek media","method":"5 fingers · up or down","gesture":"5v","result":"Example · Seek forward or back","tip":"Choose Seek on the vertical swipe. The player must support arrow-key seeking.","source":"Optional","group":"Optional assignments"},{"icon":"+","name":"Long press","method":"Top left · hold","gesture":"long","result":"Example · Mute","tip":"Assign Mute to the hold slot. Keep your finger still for half a second.","source":"Optional","group":"Optional assignments"},{"icon":"+","name":"Split an edge","method":"Left edge · upper half","gesture":"split","result":"Example · Two controls","tip":"Enable Split in two halves on the left edge. Assign each half separately. The starting half controls the entire slide.","source":"Optional","group":"Optional assignments"},{"icon":"+","name":"Click and slide","method":"Right edge · press first","gesture":"press","result":"Example · Adjust brightness","tip":"Enable Require a physical click on the right edge. Click down, keep holding, slide and release.","source":"Optional","group":"Optional assignments"},{"icon":"+","name":"Two directions","method":"5 fingers · sideways","gesture":"5h","result":"Example · Arrange windows","tip":"Choose A different action each way. Assign left and right screen halves to their matching directions.","source":"Optional","group":"Optional assignments"}]
const $=s=>document.querySelector(s)
let idx=0
const clamp=x=>Math.min(1,Math.max(0,x)),ease=x=>(1-Math.cos(Math.PI*clamp(x)))/2
function draw(t){
 const a=lessons[idx],g=a.gesture,corner=/^[tb][lr]/.test(g),tap=g.endsWith('t')&&g.length===2,edge=['L','R','T','B','split','press'].includes(g)
 let u=ease((t-.18)/.52),phase=t<.18?'Place fingers':t<.73?'Move together':'Lift to finish',dots='',paths='',zone='',alpha=1-clamp((t-.79)*7),res=a.result
 function area(x,y,w,h){zone='<rect x="'+x+'" y="'+y+'" width="'+w+'" height="'+h+'" rx="9" fill="#20b99b" opacity=".36"/>'}
 function dot(x,y,X=x,Y=y,p=u,press=0){
 const cx=x+(X-x)*p,cy=y+(Y-y)*p
 if(X!==x||Y!==y)paths+='<path d="M'+x+' '+y+'L'+X+' '+Y+'" stroke="#087c70" stroke-width="3" stroke-dasharray="5 5" marker-end="url(#arrow)"/>'
 dots+='<g transform="translate('+cx+' '+cy+')" opacity="'+alpha+'"><circle r="'+(20+press*10)+'" fill="#008f80" opacity=".22"/><circle r="'+(14-press*3)+'" fill="#07635f" stroke="#fff" stroke-width="2.5"/><circle r="5" fill="#8df8df"/></g>'
 }
 if(g==='twist'){
 let angle=(ease((t-.12)/.6)*1.7-.85)
 phase=t<.73?'Twist around the center':'Lift to finish'
 paths='<circle cx="260" cy="147" r="88" fill="none" stroke="#087c70" stroke-width="3" stroke-dasharray="5 5"/>'
 for(let sign of [-1,1])dot(260+sign*88*Math.cos(angle),147+sign*88*Math.sin(angle))
 }else if(corner||tap||g==='long'){
 let holding=g==='long'||g[2]==='H',n=corner&&!holding?+g[2]:1,k=tap?+g[0]:1,x=tap?260:g[1]==='r'?443:77,y=tap?147:g[0]==='b'?258:36
 if(!tap)area(x-31,y-19,62,38)
 let beat=(t-.12)/.185,down=holding?t>.13&&t<.7:beat>=0&&beat<n&&beat%1<.62
 let verb=holding?'Hold still':g[0]==='b'?'Click':'Tap'
 phase=down?verb+(n>1?' '+(1+Math.floor(beat))+' of '+n:''):t<.12?'Get ready':beat<n&&g!=='long'?'Lift':'Release'
 alpha=down?1:t<.12||beat<n&&g!=='long'?.38:0
 for(let j=0;j<k;j++){let xx=x+(j-(k-1)/2)*49,yy=y+Math.abs(j-(k-1)/2)*9;dot(xx,yy,xx,yy,0,down?1:0)}
 }else if(edge){
 let v=['L','R','split','press'].includes(g),left=g==='L'||g==='split',top=g==='T'
 let reverse=t>=.5&&g!=='split'&&g!=='press',f=g==='split'||g==='press'?t:t*2%1
 let entry=ease(f/.19),move=ease((f-.24)/.52)
 alpha=1-clamp((f-.79)*6)
 phase=f<.22?g==='press'?'Click and hold':'Enter from outside':f>.79?'Lift':v?reverse?'Slide down':'Slide up':reverse?'Slide left':'Slide right'
 if(v){let x=left?58:462,yy=g==='split'?129:215
 area(left?45:433,56,42,g==='split'?90:182)
 if(g!=='press')x+=(left?-35:35)*(1-entry)
 dot(x,reverse?79:yy,x,reverse?yy:79,move,g==='press'?1:0)
 if(g==='L'||g==='R')res=(g==='L'?'Volume  ':'Brightness  ')+Math.round(25+55*(reverse?1-move:move))+'%'
 }else{let y=(top?28:266)+(top?-26:26)*(1-entry);area(109,top?17:251,302,26);dot(reverse?390:130,y,reverse?130:390,y,move)
 res=top?reverse?'Previous window':'Next window':reverse?'Content moves left':'Content moves right'}
 }else if(['pinch','spread','zoom','pause'].includes(g)){
 let rev=g==='pinch'||g==='pause'||g==='zoom'&&t>=.5,n=g==='zoom'?2:4
 if(n===2){u=ease((t*2%1-.16)/.54);alpha=1-clamp((t*2%1-.78)*6);res=rev?'Zoom out':'Zoom in'}
 phase=alpha<.5?'Lift all fingers':rev?'Pinch inward':'Spread outward'
 if(g==='pause'){u=ease((t-.1)/.35);if(t>.45&&t<.8)phase='Pause for ½ second'}
 for(let j=0;j<n;j++){let angle=j*2*Math.PI/n-.72,dx=Math.cos(angle),dy=Math.sin(angle),start=rev?106:32,end=rev?32:106;dot(260+dx*start,147+dy*start,260+dx*end,147+dy*end)}
 }else if(g==='hold'){
 phase=t<.19?'Tap once':t<.35?'Tap again and hold':t<.78?'Drag':'Release';if(t>.12&&t<.21)alpha=.1;dot(160,180,355,105,ease((t-.34)/.42),1)
 }else{
 let drag=g==='drag',n=drag?3:+g[0],h=g.endsWith('h'),both=h||g.endsWith('v'),reverse=both&&t>.5
 if(both){let f=t*2%1;u=ease((f-.13)/.61);alpha=1-clamp((f-.8)*6)}
 let dx=drag?146:h?reverse?-134:134:0,dy=drag?-72:h?0:g==='4d'||reverse?124:-124
 phase=alpha<.45?'Lift':drag?'Drag together':'Swipe '+(dx?dx>0?'right':'left':dy>0?'down':'up')
 if(g==='3p'){u=ease((t-.1)/.35);if(t>.45&&t<.8)phase='Pause for ½ second'}
 if(drag)zone='<g transform="translate('+(100+dx*u)+' '+(129+dy*u)+')"><rect width="183" height="116" rx="10" fill="#f7fcfc" stroke="#8ca5ae"/><path d="M0 24H183" stroke="#8ca5ae"/><circle cx="14" cy="12" r="4" fill="#16897c"/><path d="M16 48H158M16 64H128M16 80H144" stroke="#c9dada" stroke-width="7"/></g>'
 for(let j=0;j<n;j++){let offset=j-(n-1)/2,x=260+offset*47-dx/2,y=140+Math.abs(offset)*10-dy/2;dot(x,y,x+dx,y+dy)}
 }
 $('#phase').textContent=phase;$('#result').textContent=res;$('#zone').innerHTML=zone;$('#paths').innerHTML=paths;$('#dots').innerHTML=dots;$('.track i').style.width=t*100+'%'
}

const buttons=[...document.querySelectorAll('[data-id]')]
const library=$('#list'), pad=$('#preview')
let visible=buttons, running=!matchMedia('(prefers-reduced-motion: reduce)').matches
let elapsed=running?0:2100,last=0,frame=0,inView=true
function sync(){
 cancelAnimationFrame(frame)
 $('#play').textContent=running?'Pause':'Play'
 if(running&&inView&&!document.hidden)frame=requestAnimationFrame(tick)
}
function tick(now){
 if(now-last>32){
   elapsed=(elapsed+Math.min(now-last,100))%4800
   last=now
   draw(elapsed/4800)
 }
 frame=requestAnimationFrame(tick)
}
function choose(b,scroll=false){
 if(!b)return
 idx=Number(b.dataset.id)
 buttons.forEach(x=>x.setAttribute('aria-pressed',String(x===b)))
 const a=lessons[idx]
 $('#method').textContent=a.method
 if($('#tip'))$('#tip').textContent=a.tip
 elapsed=running?0:2100
 draw(elapsed/4800)
 if(library&&scroll){
   history.replaceState(null,'','#'+b.closest('article').id)
   if(matchMedia('(max-width: 800px)').matches)pad.scrollIntoView({block:'start'})
   else b.scrollIntoView({block:'nearest'})
 }
}
buttons.forEach(b=>b.onclick=()=>choose(b,true))
$('#play').onclick=()=>{running=!running;sync()}
if(library){
 function change(delta){
   const i=visible.findIndex(b=>Number(b.dataset.id)===idx)
   choose(visible[(i+delta+visible.length)%visible.length],true)
 }
 $('#next').onclick=()=>change(1)
 $('#prev').onclick=()=>change(-1)
 const norm=s=>s.toLowerCase().replace(/\b(one|two|three|four|five)\b/g,w=>['','one','two','three','four','five'].indexOf(w)).replace(/fingers/g,'finger').replaceAll('-',' ')
 const haystack=buttons.map(b=>norm(b.closest('article').textContent+' '+lessons[b.dataset.id].group))
 $('#find').oninput=e=>{
   const terms=norm(e.target.value).trim().split(/\s+/)
   visible=buttons.filter((b,i)=>{
     const ok=terms.every(t=>haystack[i].includes(t))
     b.closest('article').hidden=!ok
     return ok
   })
   for(const section of library.children)section.hidden=!section.querySelector('article:not([hidden])')
   $('#count').textContent=visible.length?visible.length+' of 46':'No matches'
   $('.sticky').hidden=!visible.length
   history.replaceState(null,'',location.pathname)
   choose(visible[0])
 }
}
const linked=document.getElementById(location.hash.slice(1))
choose(linked?.querySelector('button[data-id]')||buttons[0])
document.addEventListener('visibilitychange',sync)
new IntersectionObserver(entries=>{inView=entries[0].isIntersecting;sync()}).observe(pad)
sync()
