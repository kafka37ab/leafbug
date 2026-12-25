type Handlers = { tap: () => void; longPress: () => void; dragOver: (id: number) => void };

export function bookGestures(node: HTMLElement, handlers: Handlers) {
  let hold: number | undefined;
  let start: { x: number; y: number } | null = null;
  const cancel = () => { clearTimeout(hold); start = null; };

  let frame = 0;
  let point = { x: 0, y: 0 };
  const track = (e: PointerEvent) => { point = { x: e.clientX, y: e.clientY }; };
  const noSelect = (e: Event) => e.preventDefault();

  function scroller(): Element {
    for (let el = node.parentElement; el; el = el.parentElement) {
      if (el.scrollHeight > el.clientHeight && /auto|scroll/.test(getComputedStyle(el).overflowY)) return el;
    }
    return document.scrollingElement!;
  }

  function startDrag() {
    const box = scroller();
    const step = () => {
      if (point.y < 80) box.scrollTop -= 12;
      else if (point.y > window.innerHeight - 80) box.scrollTop += 12;
      const card = document.elementFromPoint(point.x, point.y)?.closest<HTMLElement>("[data-book]");
      if (card) handlers.dragOver(Number(card.dataset.book));
      frame = requestAnimationFrame(step);
    };
    window.addEventListener("pointermove", track);
    window.addEventListener("pointerup", endDrag);
    window.addEventListener("pointercancel", endDrag);
    window.addEventListener("blur", endDrag);
    document.addEventListener("selectstart", noSelect);
    frame = requestAnimationFrame(step);
  }

  function endDrag() {
    cancelAnimationFrame(frame);
    window.removeEventListener("pointermove", track);
    window.removeEventListener("pointerup", endDrag);
    window.removeEventListener("pointercancel", endDrag);
    window.removeEventListener("blur", endDrag);
    document.removeEventListener("selectstart", noSelect);
  }

  function down(e: PointerEvent) {
    if (document.documentElement.dataset.mobile || e.button !== 0 || e.ctrlKey) return;
    if ((e.target as Element).closest("button")) return;
    start = { x: e.clientX, y: e.clientY };
    point = start;
    hold = window.setTimeout(() => { start = null; handlers.longPress(); startDrag(); }, 500);
  }
  function move(e: PointerEvent) {
    if (start && Math.hypot(e.clientX - start.x, e.clientY - start.y) > 8) cancel();
  }
  function up() {
    if (!start) return;
    cancel();
    handlers.tap();
  }
  const block = (e: Event) => e.preventDefault();

  node.addEventListener("pointerdown", down);
  node.addEventListener("pointermove", move);
  node.addEventListener("pointerup", up);
  node.addEventListener("pointercancel", cancel);
  node.addEventListener("pointerleave", cancel);
  node.addEventListener("dragstart", block);
  node.style.setProperty("-webkit-user-select", "none");

  return {
    update(next: Handlers) { handlers = next; },
    destroy() {
      cancel();
      endDrag();
      node.removeEventListener("pointerdown", down);
      node.removeEventListener("pointermove", move);
      node.removeEventListener("pointerup", up);
      node.removeEventListener("pointercancel", cancel);
      node.removeEventListener("pointerleave", cancel);
      node.removeEventListener("dragstart", block);
    },
  };
}
