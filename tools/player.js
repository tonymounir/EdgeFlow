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
