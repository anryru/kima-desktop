import { useEffect, useState } from "react";
import ReactDOM from "react-dom/client";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import "./setup.css";

const appWindow = getCurrentWindow();

/**
 * First launch / "change address" window.
 *
 * The site address is not shipped with the app - it is entered here once and
 * stored by the Rust side in `settings.json`.
 */
function Setup() {
  const [address, setAddress] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  // Windows uses the custom in-page chrome; other desktops keep the native
  // window frame, so the page must not draw its own titlebar there.
  const [nativeFrame, setNativeFrame] = useState(false);

  useEffect(() => {
    let disposed = false;

    appWindow
      .isDecorated()
      .then((decorated) => {
        if (!disposed) setNativeFrame(decorated);
      })
      .catch(() => {});

    const refresh = () => {
      invoke<string | null>("get_app_url")
        .then((current) => {
          if (!disposed && current) setAddress(current);
        })
        .catch(() => {});
    };

    refresh();
    // The window is reused, so pick up the stored address every time it is shown.
    const stopListening = listen("setup-opened", refresh);

    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") appWindow.close().catch(() => {});
    };
    window.addEventListener("keydown", onKeyDown);

    return () => {
      disposed = true;
      window.removeEventListener("keydown", onKeyDown);
      stopListening.then((stop) => stop()).catch(() => {});
    };
  }, []);

  const submit = async (event: React.FormEvent) => {
    event.preventDefault();
    if (busy) return;

    setBusy(true);
    setError(null);
    try {
      await invoke("submit_app_url", { url: address });
      // The Rust side closes this window once the app window is ready.
    } catch (reason) {
      setError(typeof reason === "string" ? reason : "Не удалось сохранить адрес");
      setBusy(false);
    }
  };

  return (
    <div className={`setup-shell${nativeFrame ? " setup-shell--native" : ""}`}>
      <header className="setup-chrome" data-tauri-drag-region onContextMenu={(event) => event.preventDefault()}>
        <div className="setup-chrome-left" data-tauri-drag-region>
          <img className="setup-chrome-mark" src="/kima-mark.png" alt="" draggable={false} />
          <span className="setup-chrome-title">KIMA</span>
        </div>
        <button
          className="setup-close"
          type="button"
          title="Закрыть"
          aria-label="Закрыть"
          onClick={() => appWindow.close().catch(() => {})}
        >
          <svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true">
            <path d="M2 2 L10 10 M10 2 L2 10" stroke="currentColor" strokeWidth="1.4" />
          </svg>
        </button>
      </header>

      <main className="setup-body">
        <img className="setup-logo" src="/kima-mark.png" alt="Kima" draggable={false} />
        <h1 className="setup-title">Подключите Kima</h1>
        <p className="setup-text">
          Укажите адрес вашего сайта — приложение сохранит его и будет открывать при каждом
          запуске.
        </p>

        <form className="setup-form" onSubmit={submit}>
          <input
            className="setup-input"
            type="text"
            inputMode="url"
            spellCheck={false}
            autoComplete="off"
            autoFocus
            placeholder="https://ваш-сайт.ru"
            value={address}
            disabled={busy}
            onChange={(event) => {
              setAddress(event.target.value);
              if (error) setError(null);
            }}
          />
          <button className="setup-submit" type="submit" disabled={busy || address.trim() === ""}>
            {busy ? "Подключаю…" : "Подключиться"}
          </button>
        </form>

        {error ? (
          <p className="setup-error" role="alert">
            {error}
          </p>
        ) : (
          <p className="setup-hint">Можно изменить позже: иконка в трее → «Изменить адрес сайта».</p>
        )}
      </main>
    </div>
  );
}

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(<Setup />);
