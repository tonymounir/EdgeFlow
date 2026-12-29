(() => {
  const tour = document.querySelector('#tour')
  const video = tour.querySelector('video')
  const chapters = [...tour.querySelectorAll('.chapters a')]
  const demo = tour.querySelector('#try-step')
  const sound = tour.querySelector('#tour-sound')
  const reduced = matchMedia('(prefers-reduced-motion: reduce)')
  let resume = !reduced.matches
  let visible = false
  const audible = () => !video.muted && video.volume > 0
  function labelSound() {
    sound.textContent = audible() ? 'Mute' : 'Turn on sound'
  }
  sound.hidden = false
  labelSound()
  video.addEventListener('volumechange', labelSound)
  sound.addEventListener('click', () => {
    if (audible()) {
      video.muted = true
    } else {
      video.muted = false
      if (!video.volume) video.volume = 1
      video.play().catch(() => video.focus())
    }
  })
  function syncPlayback() {
    if (!visible || document.hidden) {
      if (!video.paused && !video.ended) {
        resume = !reduced.matches
        video.pause()
      }
    } else if (resume && !video.ended && !reduced.matches) {
      resume = false
      video.play().catch(() => {})
    }
  }
  document.addEventListener('visibilitychange', syncPlayback)
  function checkPosition() {
    const box = video.getBoundingClientRect()
    visible = box.height > 0 && Math.min(box.bottom, innerHeight) - Math.max(0, box.top) >= box.height * 0.45
    syncPlayback()
  }
  window.addEventListener('load', () => setTimeout(checkPosition, 0))
  window.addEventListener('hashchange', checkPosition)
  if ('IntersectionObserver' in window) {
    new IntersectionObserver(([entry]) => {
      visible = entry.intersectionRatio >= 0.45
      syncPlayback()
    }, { threshold: [0, 0.45] }).observe(video)
  } else {
    window.addEventListener("scroll", checkPosition, { passive: true })
  }
  function update() {
    const active = chapters.filter(a => Number(a.dataset.start) <= video.currentTime).pop() || chapters[0]
    if (active.getAttribute('aria-current') === 'true') return
    for (const chapter of chapters) chapter.removeAttribute('aria-current')
    active.setAttribute('aria-current', 'true')
    tour.querySelector('#chapter-title').textContent = active.querySelector('span').textContent
    demo.href = active.dataset.lesson
    demo.textContent = demo.href.includes('/releases/') ? 'View release →' : 'Explore gestures →'
  }
  for (const a of tour.querySelectorAll('a[data-start]')) {
    a.addEventListener('click', e => {
      if (e.ctrlKey || e.metaKey || e.shiftKey || e.altKey || video.error) return
      e.preventDefault()
      video.currentTime = Number(a.dataset.start)
      update()
      video.play().catch(() => video.focus())
    })
  }
  for (const event of ['timeupdate','seeked','loadedmetadata']) video.addEventListener(event, update)
  demo.addEventListener('click', () => video.pause())
})()
