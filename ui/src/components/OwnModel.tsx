import { useState } from "react";
import { downloadModel, lookUpModel, openModelLibrary, toUiError, type ModelOffer, type UiError } from "../api";
import { strings } from "../strings";
import { ErrorNote } from "./ErrorNote";
import { Icon } from "./Icon";

/** A chat model by link: find it, see its size and if it fits, then download. */
export function OwnModel({ busy }: { busy: boolean }) {
  const s = strings.models;
  const [text, setText] = useState("");
  const [checking, setChecking] = useState(false);
  const [offer, setOffer] = useState<ModelOffer | null>(null);
  const [error, setError] = useState<UiError | null>(null);
  const fail = (e: unknown) => {
    setError(toUiError(e));
  };
  const size = offer ? (offer.size_bytes / 1_000_000_000).toFixed(1) : "";
  const speed = offer ? { good: s.fitsGood, slow: s.fitsSlow, too_big: s.fitsNot }[offer.speed] : "";
  return (
    <>
      <ol className="own-steps">
        <li>
          {s.ownStepFind}{" "}
          <button
            type="button"
            className="button button-quiet"
            onClick={() => {
              openModelLibrary().catch(fail);
            }}
          >
            {s.openLibrary}
          </button>
        </li>
        <li>{s.ownStepCopy}</li>
        <li>{s.ownStepPaste}</li>
        <li>{s.ownStepUse}</li>
      </ol>
      <form
        className="by-name"
        onSubmit={(e) => {
          e.preventDefault();
          if (checking || text.trim() === "") return;
          setChecking(true);
          setError(null);
          setOffer(null);
          lookUpModel(text)
            .then(setOffer)
            .catch(fail)
            .finally(() => {
              setChecking(false);
            });
        }}
      >
        <label className="field">
          <span className="field-label">{s.byName}</span>
          <input
            type="text"
            value={text}
            placeholder="https://ollama.com/library/llama3.1"
            spellCheck={false}
            onChange={(e) => {
              setText(e.target.value);
              setOffer(null);
              setError(null);
            }}
          />
        </label>
        <button type="submit" className="button" disabled={checking || text.trim() === ""}>
          {checking ? s.lookingUp : s.lookUp}
        </button>
      </form>
      <div aria-live="polite">
        {offer && (
          <div className="recommended-card">
            <p className="model-name">{offer.name}</p>
            <p className="card-tagline">
              {s.size(size)} · {speed}
            </p>
            {!offer.enough_space && <p className="field-hint warn">{s.noSpace}</p>}
            <div className="model-actions">
              {offer.installed ? (
                <span className="badge">{s.installed}</span>
              ) : (
                <button
                  type="button"
                  className="button"
                  disabled={busy || !offer.enough_space}
                  onClick={() => {
                    downloadModel(offer.id)
                      .then(() => {
                        setText("");
                        setOffer(null);
                      })
                      .catch(fail);
                  }}
                >
                  <Icon name="download" />
                  {`${s.download} (${size} GB)`}
                </button>
              )}
            </div>
          </div>
        )}
      </div>
      {error && <ErrorNote error={error} />}
    </>
  );
}
