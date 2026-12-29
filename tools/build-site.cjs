const fs = require('node:fs')
const path = require('node:path')
process.chdir(path.join(__dirname, '..'))
const app = fs.readFileSync('guide.html','utf8').replace(/\r\n/g,'\n')
const js = app.split('<script>')[1].split('</script>')[0]
// Reuse the desktop guide's lesson definitions and animation renderer.
const lessons = new Function(js.split('const pages=')[0]+';return lessons')()
const draw = js.match(/const clamp=.*\n/)[0]+js.slice(js.indexOf('function draw(t)'),js.indexOf('let guidePending')).replace(/\s*\$\('#scrub'\).value=.*?\n/,'\n')
if (lessons.length !== 46 || !draw.includes('function draw')) throw Error('Check guide structure')
const repo='https://github.com/tonymounir/EdgeFlow'
const url='https://tonymounir.github.io/EdgeFlow/'
const download=repo+'/releases/latest/download/EdgeFlow-Windows-x64.zip'
const version=fs.readFileSync('Cargo.toml','utf8').match(/^version = "([^"]+)"/m)[1]
const esc=s=>s.replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('"','&quot;')
const slug=a=>a.name.toLowerCase().replace(/[^a-z0-9]+/g,'-')+(a.name==='Quick Settings'&&a.group==='Corner controls'?'-corner':'')
const write=(file,text)=>fs.writeFileSync('docs/'+file,text+'\n')
const icon='<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 40"><rect width="40" height="40" rx="12" fill="#16383c"/><path d="M8 20Q15 7 21 14T33 11" stroke="#76f4cf" stroke-width="4" stroke-linecap="round" fill="none"/><path d="M8 29Q15 16 21 23T33 20" stroke="#abafff" stroke-width="4" stroke-linecap="round" fill="none"/></svg>'
write('icon.svg',icon)
const page=(file,title,description,body)=>{
 const link=url+(file==='index.html'?'':file)
 const schema=file==='index.html'?{'@type':'SoftwareApplication',name:'EdgeFlow',operatingSystem:'Windows x64',applicationCategory:'UtilitiesApplication',author:{'@type':'Person',name:'Tony Mounir'},softwareVersion:version,downloadUrl:download,license:repo+'/blob/main/LICENSE',offers:{'@type':'Offer',price:'0',priceCurrency:'USD'}}:{'@type':'TechArticle',headline:title,author:{'@type':'Person',name:'Tony Mounir'}}
 write(file,`<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>${title}</title><meta name="description" content="${description}">
<link rel="canonical" href="${link}"><link rel="icon" href="icon.svg"><link rel="stylesheet" href="site.css">
<meta property="og:image" content="${url}media/cover.png?v=voice1"><meta property="og:title" content="${title}"><meta property="og:description" content="${description}"><meta property="og:url" content="${link}"><meta property="og:type" content="website">
<script type="application/ld+json">${JSON.stringify({'@context':'https://schema.org',url:link,description,...schema})}</script>
<script defer src="preview.js"></script></head>
<body><header><a class="brand" href="./"><img width="38" height="38" src="icon.svg" alt="">EdgeFlow</a><nav><a href="gestures.html">Gestures</a><a href="./#tour">Tour</a><a href="./#setup">Setup</a><a href="${repo}">GitHub ↗</a></nav></header>
<main>${body}</main>
<footer><div>Developed by <a href="https://github.com/tonymounir">Tony Mounir</a> · <a href="${repo}/blob/main/LICENSE">MIT license</a> · <a href="${repo}/issues">Report an issue</a></div><a class="donate" href="https://paypal.me/TonyMonire"><img src="donate.svg" width="308" height="66" loading="lazy" alt="Donate with PayPal"></a></footer></body></html>`)
}
const preview=`<div class="pad" id="preview"><div class="line"><strong id="result">Drag the window</strong><button id="play">Play</button></div>
${app.match(/<svg viewBox="0 0 520[\s\S]*?<\/svg>/)[0]}
<div class="track"><i></i></div><div class="line"><span id="phase">Place fingers</span><span id="method">3 fingers · move together</span></div></div>`
const button=(a,label)=>`<button data-id="${lessons.indexOf(a)}" aria-pressed="false">${esc(label)}</button>`
const picks=['Drag and drop','Volume','Brightness','Pinch and pause']
page('index.html','Custom Windows Touchpad Gestures | EdgeFlow','Try Mac-style three-finger drag, volume and brightness edge controls, and per-app shortcuts. Download EdgeFlow for free on Windows x64.',`
<section class="hero"><div><div class="eyebrow">WINDOWS X64 &nbsp; / &nbsp; FREE &amp; OPEN SOURCE</div>
<h1>Custom Windows<br>touchpad gestures</h1>
<p>Drag windows with three fingers. Slide along the left edge for volume or the right for brightness. EdgeFlow turns your Windows Precision Touchpad into a set of shortcuts you can change for each app.</p>
<a class="cta" href="${download}">↓ &nbsp; Download for Windows</a>
<small>v${version} · Unsigned ZIP · <a href="${repo}/releases/latest">Verify the checksum</a></small></div>
<div>${preview}<div class="choices">${picks.map((name,i)=>button(lessons.find(a=>a.name===name),['Drag','Volume','Brightness','Task View'][i])).join('')}</div>
<p id="tip">${esc(lessons[0].tip)}</p></div></section>
<section id="tour" aria-labelledby="tour-title"><div class="eyebrow">38-SECOND TOUR</div>
<h2 id="tour-title">See EdgeFlow in action</h2>
<div class="film">
<video controls muted playsinline preload="metadata" width="1280" height="720" aria-label="EdgeFlow feature tour" src="media/tour.mp4?v=voice1"><track kind="subtitles" srclang="en" label="English" src="media/tour.vtt?v=voice1"><a href="media/tour.mp4?v=voice1">Open the video</a></video>
<div class="line"><button type="button" id="tour-sound" hidden>Turn on sound</button><span id="chapter-title">Meet EdgeFlow</span><a id="try-step" href="gestures.html">Explore gestures →</a></div>
</div>
<div class="chapters" aria-label="Tour chapters"><a href="media/tour.mp4?v=voice1#t=0" data-start="0" data-lesson="gestures.html" aria-current="true"><time>00:00</time><span>Meet EdgeFlow</span></a>
<a href="media/tour.mp4?v=voice1#t=6" data-start="6" data-lesson="gestures.html#split-an-edge"><time>00:06</time><span>Customize your touchpad</span></a>
<a href="media/tour.mp4?v=voice1#t=11.5" data-start="11.5" data-lesson="gestures.html#drag-and-drop"><time>00:11</time><span>Three-finger drag</span></a>
<a href="media/tour.mp4?v=voice1#t=16.25" data-start="16.25" data-lesson="gestures.html#volume"><time>00:16</time><span>Volume, brightness and media</span></a>
<a href="media/tour.mp4?v=voice1#t=21" data-start="21" data-lesson="gestures.html#browser-history"><time>00:21</time><span>Per-app shortcuts</span></a>
<a href="media/tour.mp4?v=voice1#t=26" data-start="26" data-lesson="gestures.html"><time>00:26</time><span>Explore 46 demos</span></a>
<a href="media/tour.mp4?v=voice1#t=31.5" data-start="31.5" data-lesson="https://github.com/tonymounir/EdgeFlow/releases/latest"><time>00:31</time><span>Get EdgeFlow</span></a></div>
<div class="tour-notes"><details><summary>Read the timed script</summary><p><a href="media/tour.mp4?v=voice1#t=0" data-start="0">00:00</a> &nbsp; Meet EdgeFlow. Turn your Windows touchpad into a fully customizable experience.</p>
<p><a href="media/tour.mp4?v=voice1#t=6" data-start="6">00:06</a> &nbsp; Personalize every edge, corner, and gesture to match the way you work.</p>
<p><a href="media/tour.mp4?v=voice1#t=11.5" data-start="11.5">00:11</a> &nbsp; Drag windows effortlessly with three fingers, just like on a Mac.</p>
<p><a href="media/tour.mp4?v=voice1#t=16.25" data-start="16.25">00:16</a> &nbsp; Control your volume, brightness, and media with a simple swipe.</p>
<p><a href="media/tour.mp4?v=voice1#t=21" data-start="21">00:21</a> &nbsp; Create custom shortcuts and unique gesture profiles for your favorite apps.</p>
<p><a href="media/tour.mp4?v=voice1#t=26" data-start="26">00:26</a> &nbsp; Explore forty-six interactive demonstrations and fine-tune your controls.</p>
<p><a href="media/tour.mp4?v=voice1#t=31.5" data-start="31.5">00:31</a> &nbsp; Free, open source, and built for Windows. EdgeFlow. Your touchpad, your rules.</p></details>
<small>English voice-over and subtitles · <a href="media/tour.mp4?v=voice1">Open MP4</a> · <a href="gestures.html">Try all 46 demos</a></small></div>
<script defer src="tour.js?v=2"></script></section>
<section id="setup"><div class="eyebrow">GET STARTED</div><h2>How do I enable three-finger drag?</h2>
<ol><li>Extract the ZIP to a folder you plan to keep. This build is unsigned. Windows may show a warning. Only run a copy you trust.</li>
<li>In Windows Touchpad settings, set <b>Three-finger gestures → Swipes</b> to <b>Nothing</b> to prevent duplicate actions.</li>
<li>Run <b>EdgeFlow.exe</b> as a standard user. Select a movement cell in the three-finger row and enable <b>Three-finger drag in all apps</b>.</li>
<li>Place your pointer on a window title bar. Move three fingers together, then lift to drop the window.</li></ol>
<a href="gestures.html#drag-and-drop">See the drag demonstration →</a></section>
<section><h2>Which gesture profile should I use?</h2><p>Choose one three-finger mode at a time. Export your settings first because importing a profile replaces your mappings.</p>
<table><thead><tr><th>Goal</th><th>Included profile</th><th>Try it</th></tr></thead><tbody>
<tr><td>Move windows or select text</td><td>Mac-and-iPad.json</td><td><a href="gestures.html#drag-and-drop">Drag</a></td></tr>
<tr><td>Switch apps, open Start or search</td><td>iPad-navigation.json</td><td><a href="gestures.html#app-switcher">Task View</a></td></tr></tbody></table>
<a href="gestures.html">Explore all 46 animated lessons →</a></section>
<section><h2>Will EdgeFlow work on my laptop?</h2><p>You need x64 Windows and a Precision Touchpad. Check the orange dots on the dashboard to see how many fingers your hardware reports. Brightness control requires a supported built-in display.</p>
<h3>Do I need EdgeFlow to switch desktops?</h3><p>Windows already supports desktop switching. Use EdgeFlow for extra actions like <a href="gestures.html#split-an-edge">splitting an edge</a> or <a href="gestures.html#browser-history">browser history shortcuts</a>.</p>
<h3>How do I stop or remove it?</h3><p>Closing the window leaves gestures running. Disable Start with Windows, quit from the tray, and remove the extracted folder. Profiles stay in <code>%APPDATA%\\EdgeFlow</code>.</p></section>`)
const groups=[...new Set(lessons.map(a=>a.group))]
page('gestures.html','46 Windows Touchpad Gesture Demos | EdgeFlow','Find touchpad gestures by action or finger count. Preview three-finger drag, edge controls, pinch, browser navigation and Windows shortcuts.',`
<section class="intro"><a href="./">← EdgeFlow for Windows</a><h1>46 touchpad gesture demos</h1>
<p>Search by action or finger count. These examples combine Windows defaults, optional shortcuts and different EdgeFlow profiles. Previews only animate the diagram.</p>
<div class="line"><input type="search" id="find" aria-label="Search gesture lessons" placeholder="Try three fingers, volume or PDF"><output id="count" aria-live="polite">46 lessons</output></div></section>
<div class="library"><div class="sticky">${preview}<div class="line"><button id="prev">← Previous</button><button id="next">Next →</button></div><a class="cta" href="${download}">Download EdgeFlow</a></div>
<div id="list">${groups.map(g=>`<section><h2>${g}</h2>${lessons.filter(a=>a.group===g).map(a=>`<article id="${slug(a)}"><h3>${button(a,a.name)}</h3><b>${esc(a.method)} → ${esc(a.result)}</b><p>${esc(a.tip)}</p></article>`).join('\n')}</section>`).join('\n')}</div></div>`)
write('sitemap.xml',`<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"><url><loc>${url}</loc></url><url><loc>${url}gestures.html</loc></url></urlset>`)
write('.nojekyll','')
write('preview.js',`const lessons=${JSON.stringify(lessons)}
const $=s=>document.querySelector(s)
let idx=0
${draw}
`+fs.readFileSync('tools/player.js','utf8').trimEnd())
