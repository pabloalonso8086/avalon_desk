import type { ITheme, Terminal } from "@xterm/xterm";
import "@xterm/xterm/css/xterm.css";
import { useCallback, useEffect, useRef, useState } from "react";
import type { MouseEvent } from "react";
import type { ContextMenuPoint } from "~/components/context-menu/ContextMenu";
import type { AgentState } from "~/lib/api/terminal";
import { closeTerminal, openTerminal, resizeTerminal, writeTerminal } from "~/lib/api/terminal";
import { TerminalContextMenu } from "./TerminalContextMenu";

/** Terminal colors and font, from the variables of the active theme. */
function themeOf(element: HTMLElement): { theme: ITheme; fontFamily: string } {
  const style = getComputedStyle(element);
  const read = (name: string) => style.getPropertyValue(name).trim();
  return {
    fontFamily: read("--theme-font-family-mono") || "monospace",
    theme: {
      background: read("--theme-color-terminal-bg"),
      foreground: read("--theme-color-terminal-text"),
      cursor: read("--theme-color-terminal-cursor"),
      selectionBackground: read("--theme-color-terminal-selection-bg"),
    },
  };
}

/**
 * One terminal (xterm.js) connected to a PowerShell session opened in `cwd`.
 * The session lives as long as the component: unmounting it ends the shell. Hidden
 * terminals keep running; the size is adapted when they are shown again.
 * xterm.js is loaded on demand: it only works in the browser (not in the prerender).
 * Right click (or the context menu key) opens `TerminalContextMenu` instead of the native
 * menu.
 */
export function TerminalView({
  projectId,
  repoId,
  cwd,
  visible,
  onExit,
  onError,
  onAgent,
  onInput,
  onOpen,
}: {
  /** Project whose workspace Claude gets when launched from the menu. */
  projectId: number;
  /** Repository of the terminal. */
  repoId: number;
  cwd: string;
  visible: boolean;
  /** The shell is open, with this backend session id (to write to it from elsewhere). */
  onOpen: (sessionId: number) => void;
  /** The shell has ended (e.g. `exit`). */
  onExit: () => void;
  /** The session could not be opened. */
  onError: () => void;
  /** The state of Claude Code in the terminal changed. */
  onAgent: (state: AgentState) => void;
  /** The user typed in the terminal. */
  onInput: () => void;
}) {
  const ref = useRef<HTMLDivElement>(null);
  const terminalRef = useRef<Terminal | null>(null);
  const callbacks = useRef({ onExit, onError, onAgent, onInput, onOpen });
  const [menu, setMenu] = useState<{ at: ContextMenuPoint; selection: string } | null>(null);

  useEffect(() => {
    callbacks.current = { onExit, onError, onAgent, onInput, onOpen };
  }, [onExit, onError, onAgent, onInput, onOpen]);

  useEffect(() => {
    const container = ref.current;
    if (!container) return;
    let cleanup: (() => void) | null = null;
    let unmounted = false;
    void Promise.all([import("@xterm/xterm"), import("@xterm/addon-fit")]).then(([{ Terminal }, { FitAddon }]) => {
      if (unmounted) return;
      cleanup = start(container, Terminal, FitAddon);
    });
    return () => {
      unmounted = true;
      cleanup?.();
    };
  }, [cwd]);

  /** Creates the terminal and its session. Returns what undoes it. */
  function start(
    container: HTMLDivElement,
    TerminalClass: typeof import("@xterm/xterm").Terminal,
    FitAddonClass: typeof import("@xterm/addon-fit").FitAddon,
  ): () => void {
    const { theme, fontFamily } = themeOf(container);
    const terminal = new TerminalClass({ theme, fontFamily, fontSize: 13, cursorBlink: true });
    const fit = new FitAddonClass();
    terminal.loadAddon(fit);
    terminal.open(container);
    terminalRef.current = terminal;

    let id: number | null = null;
    let disposed = false;

    // A hidden terminal has no size: it is fitted when it is shown again.
    const fitNow = () => {
      if (container.offsetWidth === 0 || container.offsetHeight === 0) return;
      fit.fit();
      if (id !== null) resizeTerminal(id, terminal.cols, terminal.rows).catch(() => {});
    };
    fitNow();

    openTerminal(cwd, terminal.cols, terminal.rows, (event) => {
      if (disposed) return;
      if (event.kind === "output") terminal.write(event.data);
      else if (event.kind === "agent") callbacks.current.onAgent(event.state);
      else callbacks.current.onExit();
    })
      .then((newId) => {
        if (disposed) {
          void closeTerminal(newId);
          return;
        }
        id = newId;
        callbacks.current.onOpen(newId);
        fitNow();
        terminal.focus();
      })
      .catch(() => {
        if (!disposed) callbacks.current.onError();
      });

    const input = terminal.onData((data) => {
      if (id !== null) writeTerminal(id, data).catch(() => {});
      callbacks.current.onInput();
    });
    const observer = new ResizeObserver(fitNow);
    observer.observe(container);
    // Theme changed in Settings: the terminal takes the new colors.
    const themeObserver = new MutationObserver(() => {
      terminal.options.theme = themeOf(container).theme;
    });
    themeObserver.observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });

    return () => {
      disposed = true;
      observer.disconnect();
      themeObserver.disconnect();
      input.dispose();
      terminal.dispose();
      terminalRef.current = null;
      if (id !== null) void closeTerminal(id);
    };
  }

  useEffect(() => {
    if (visible) terminalRef.current?.focus();
  }, [visible]);

  function openMenu(event: MouseEvent<HTMLDivElement>) {
    event.preventDefault();
    setMenu({ at: { x: event.clientX, y: event.clientY }, selection: terminalRef.current?.getSelection() ?? "" });
  }

  const closeMenu = useCallback(() => {
    setMenu(null);
    terminalRef.current?.focus();
  }, []);

  return (
    <>
      <div ref={ref} className="terminal-view" hidden={!visible} onContextMenu={openMenu} />
      {menu && (
        <TerminalContextMenu
          at={menu.at}
          projectId={projectId}
          repoId={repoId}
          selection={menu.selection}
          paste={(text) => terminalRef.current?.paste(text)}
          notice={(message) => terminalRef.current?.write(`\r\n\x1b[33m${message}\x1b[0m\r\n`)}
          onClose={closeMenu}
        />
      )}
    </>
  );
}
