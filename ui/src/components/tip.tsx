// One shared tooltip for the charts. Follows the pointer and stays inside the window.
import { createContext } from 'preact';
import { useContext, useRef, useState } from 'preact/hooks';
import type { ComponentChildren } from 'preact';

type Show = (e: MouseEvent, content: ComponentChildren) => void;
const Ctx = createContext<{ show: Show; hide: () => void }>({ show: () => {}, hide: () => {} });
export const useTip = () => useContext(Ctx);

export function TipProvider({ children }: { children: ComponentChildren }) {
  const [tip, setTip] = useState<{ x: number; y: number; c: ComponentChildren } | null>(null);
  const el = useRef<HTMLDivElement>(null);
  const show: Show = (e, c) => {
    const w = el.current?.offsetWidth ?? 200,
      h = el.current?.offsetHeight ?? 40;
    let x = e.clientX + 14,
      y = e.clientY + 14;
    if (x + w > innerWidth - 8) x = e.clientX - w - 14;
    if (y + h > innerHeight - 8) y = e.clientY - h - 14;
    setTip({ x, y, c });
  };
  return (
    <Ctx.Provider value={{ show, hide: () => setTip(null) }}>
      {children}
      <div
        ref={el}
        role="tooltip"
        class="pointer-events-none fixed z-50 max-w-64 rounded-md bg-gray-900 px-2.5 py-1.5 text-xs leading-snug text-white shadow-lg transition-opacity duration-100 dark:bg-neutral-100 dark:text-neutral-900"
        style={{ left: tip?.x ?? -999, top: tip?.y ?? -999, opacity: tip ? 1 : 0 }}
      >
        {tip?.c}
      </div>
    </Ctx.Provider>
  );
}
