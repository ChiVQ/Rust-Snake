export function setScore(element: HTMLElement | null, score: number) {
  if (!element) {
    throw new Error('Score element is missing from the page.')
  }

  element.textContent = String(score)
}
