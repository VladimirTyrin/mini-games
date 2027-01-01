import { onBeforeUnmount, onMounted } from "vue";

/**
 * Returns `true` when the key was used (default action is then prevented). `key` names a letter
 * key by where it is, as its Latin letter ("w" under a Russian layout too, where it types «ц»);
 * other keys as the browser names them. What a key types is `event.key`.
 */
export type KeyHandler = (key: string, event: KeyboardEvent) => boolean;

/** A letter key by its place on the keyboard, any other key by its name. */
export function gameKey(event: KeyboardEvent): string {
  const letter = /^Key([A-Z])$/.exec(event.code)?.[1];
  return letter ? letter.toLowerCase() : event.key;
}

export interface GameKeyOptions {
  allowRepeat?: boolean;
  /** Key released; also called for keys pressed while typing, so a hold can always end. */
  release?: (key: string) => void;
  /** The window lost focus: keyups will not arrive, treat every key as released. */
  releaseAll?: () => void;
}

function isTyping(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  return target.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName);
}

/** Enter and Space press a focused button or follow a focused link; that is all they do then. */
function pressesFocusedControl(target: EventTarget | null, key: string): boolean {
  if (key !== "Enter" && key !== " ") return false;
  return target instanceof HTMLElement && target.closest("button, a[href], [role='button']") !== null;
}

/** Behind How to play or a question the game is out of reach of the mouse, so of the keys too. */
function isBehindDialog(): boolean {
  return document.querySelector('[aria-modal="true"]') !== null;
}

/**
 * Game keyboard input with the filters every board needs: ignores auto-repeat, modifier
 * shortcuts (Ctrl+F must stay browser find), keys typed into inputs such as the chat and
 * everything while a dialog is open over the game.
 */
export function useGameKeys(handler: KeyHandler, options: GameKeyOptions = {}): void {
  const down = (event: KeyboardEvent) => {
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    if (event.repeat && !options.allowRepeat) return;
    if (isTyping(event.target) || pressesFocusedControl(event.target, event.key)) return;
    if (isBehindDialog()) return;
    if (handler(gameKey(event), event)) event.preventDefault();
  };
  const up = (event: KeyboardEvent) => options.release?.(gameKey(event));
  const blur = () => options.releaseAll?.();
  onMounted(() => {
    window.addEventListener("keydown", down);
    window.addEventListener("keyup", up);
    window.addEventListener("blur", blur);
  });
  onBeforeUnmount(() => {
    window.removeEventListener("keydown", down);
    window.removeEventListener("keyup", up);
    window.removeEventListener("blur", blur);
  });
}
