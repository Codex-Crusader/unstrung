import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { strings } from "../strings";

const STEPS = ["home", "chats", "personas", "models", "pictures", "settings"] as const;
export type TourStop = (typeof STEPS)[number];

/**
 * A short look at each part of the app, after the first setup and from
 * Settings > Help. It opens each screen behind a light on its menu entry.
 * Escape and Skip both end it.
 */
export function Tour({ onShow, onDone }: { onShow: (stop: TourStop) => void; onDone: () => void }) {
  const s = strings.tour;
  const dialog = useRef<HTMLDialogElement>(null);
  const [at, setAt] = useState(0);
  const [box, setBox] = useState<DOMRect | null>(null);
  const stop = STEPS.at(at) ?? "home";
  const text = s.stops.get(stop);
  const last = at === STEPS.length - 1;

  useEffect(() => {
    const d = dialog.current;
    if (d && !d.open) d.showModal();
  }, []);
  // The menu entry of the stop. Again after a resize, because it can move.
  useLayoutEffect(() => {
    const measure = () => {
      setBox(document.getElementById(`nav-${stop}`)?.getBoundingClientRect() ?? null);
    };
    measure();
    window.addEventListener("resize", measure);
    return () => {
      window.removeEventListener("resize", measure);
    };
  }, [stop]);

  const go = (next: number) => {
    setAt(next);
    onShow(STEPS.at(next) ?? "home");
  };
  return (
    <dialog ref={dialog} className="tour" aria-labelledby="tour-title" aria-describedby="tour-text" onClose={onDone}>
      {box && (
        <div
          className="tour-light"
          aria-hidden="true"
          style={{ left: box.left, top: box.top, width: box.width, height: box.height }}
        />
      )}
      <div
        className="tour-card"
        style={box ? { left: box.right + 16, top: Math.min(box.top, window.innerHeight - 240) } : undefined}
      >
        <p className="field-hint">{s.stepOf(at + 1, STEPS.length)}</p>
        <div aria-live="polite">
          <h2 id="tour-title">{text?.[0]}</h2>
          <p id="tour-text">{text?.[1]}</p>
        </div>
        <div className="safe-actions">
          <button
            type="button"
            className="button"
            autoFocus
            onClick={() => {
              if (last) dialog.current?.close();
              else go(at + 1);
            }}
          >
            {last ? s.done : s.next}
          </button>
          {at > 0 && (
            <button
              type="button"
              className="button button-quiet"
              onClick={() => {
                go(at - 1);
              }}
            >
              {s.back}
            </button>
          )}
          {!last && (
            <button
              type="button"
              className="link-button"
              onClick={() => {
                dialog.current?.close();
              }}
            >
              {s.skip}
            </button>
          )}
        </div>
      </div>
    </dialog>
  );
}
