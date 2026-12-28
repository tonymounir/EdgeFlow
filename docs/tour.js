(() => {
  const tour = document.querySelector('#tour')
  const video = tour.querySelector('video')
  const chapters = [...tour.querySelectorAll('.chapters a')]
  const demo = tour.querySelector('#try-step')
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
