import { useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import "./App.css";

const appWindow = getCurrentWindow();

/**
 * Native window chrome for the Kima desktop shell.
 *
 * This page is rendered by the local `titlebar` webview that sits above the
 * site webview. The window is undecorated, so everything here - dragging,
 * minimizing to tray, maximizing and closing - is the only chrome the user gets.
 */
export default function App() {
  const [isMaximized, setIsMaximized] = useState(false);

  useEffect(() => {
    let disposed = false;
    let unlisten: (() => void) | undefined;

    const refresh = () => {
      appWindow
        .isMaximized()
        .then((value) => {
          if (!disposed) setIsMaximized(value);
        })
        .catch(() => {});
    };

    refresh();
    appWindow
      .onResized(() => refresh())
      .then((stop) => {
        if (disposed) stop();
        else unlisten = stop;
      })
      .catch(() => {});

    return () => {
      disposed = true;
      unlisten?.();
    };
  }, []);

  const minimizeToTray = () => {
    appWindow.hide().catch(() => {});
  };

  const toggleMaximize = () => {
    appWindow.toggleMaximize().catch(() => {});
  };

  const close = () => {
    appWindow.close().catch(() => {});
  };

  return (
    <header
      className="titlebar"
      data-tauri-drag-region
      onContextMenu={(event) => event.preventDefault()}
    >
      <div className="titlebar-left" data-tauri-drag-region>
        <img className="titlebar-mark" src="/kima-mark.png" alt="" draggable={false} />
        <span className="titlebar-logo">KIMA</span>
      </div>

      <div className="titlebar-buttons">
        <button
          className="tb-btn"
          type="button"
          title="Свернуть в трей"
          aria-label="Свернуть в трей"
          onClick={minimizeToTray}
        >
          <svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true">
            <rect x="1" y="9" width="10" height="1.5" fill="currentColor" />
          </svg>
        </button>

        <button
          className="tb-btn"
          type="button"
          title={isMaximized ? "Восстановить" : "Развернуть"}
          aria-label={isMaximized ? "Восстановить" : "Развернуть"}
          onClick={toggleMaximize}
        >
          {isMaximized ? (
            <svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true">
              <rect x="1.5" y="3.5" width="7" height="7" fill="none" stroke="currentColor" strokeWidth="1.4" />
              <path d="M3.5 3.5 V1.5 H10.5 V8.5 H8.5" fill="none" stroke="currentColor" strokeWidth="1.4" />
            </svg>
          ) : (
            <svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true">
              <rect x="1.5" y="1.5" width="9" height="9" fill="none" stroke="currentColor" strokeWidth="1.4" />
            </svg>
          )}
        </button>

        <button
          className="tb-btn tb-close"
          type="button"
          title="Закрыть"
          aria-label="Закрыть"
          onClick={close}
        >
          <svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true">
            <path d="M2 2 L10 10 M10 2 L2 10" stroke="currentColor" strokeWidth="1.4" />
          </svg>
        </button>
      </div>
    </header>
  );
}
