import { useEffect, useRef, useState, type ReactNode } from "react";
import {
  diagnosticReport,
  getAdultContent,
  getCharacterGrowth,
  getNotify,
  getUiSettings,
  listCopies,
  restartSafe,
  setAdultContent,
  setCharacterGrowth,
  setNotify,
  setUiSetting,
  toUiError,
  type UiError,
} from "../api";
import { applyAppearance, type UiSettings } from "../appearance";
import { strings } from "../strings";
import { ErrorNote } from "./ErrorNote";
import { LicensesView } from "./LicensesView";
import { UpdateSettings } from "./Updates";
import { Backups, Storage } from "./DataSettings";

/** The Windows notification when a download ends in the background. */
function NotifyToggle() {
  const [on, setOn] = useState<boolean | null>(null);
  useEffect(() => {
    void getNotify().then(setOn);
  }, []);
  if (on === null) return null;
  return (
    <label className="check-confirm">
      <input
        type="checkbox"
        checked={on}
        onChange={(e) => {
          const next = e.target.checked;
          setOn(next);
          void setNotify(next);
        }}
      />
      {strings.welcome.notifyLabel}
    </label>
  );
}

/** Settings > Characters: character growth, off at install. */
function GrowthToggle() {
  const s = strings.settings;
  const [on, setOn] = useState<boolean | null>(null);
  const [error, setError] = useState<UiError | null>(null);
  useEffect(() => {
    getCharacterGrowth()
      .then(setOn)
      .catch((e: unknown) => {
        setError(toUiError(e));
      });
  }, []);
  if (on === null) return error ? <ErrorNote error={error} /> : null;
  return (
    <>
      <label className="check-confirm">
        <input
          type="checkbox"
          checked={on}
          onChange={(e) => {
            const next = e.target.checked;
            setError(null);
            setCharacterGrowth(next)
              .then(() => {
                setOn(next);
              })
              .catch((err: unknown) => {
                setError(toUiError(err));
              });
          }}
        />
        {s.growthSwitch}
      </label>
      <p className="field-hint">{s.growthHint}</p>
      {error && <ErrorNote error={error} />}
    </>
  );
}

/** Settings > Characters: adult content, off at install. Turning it on asks first. */
function AdultToggle() {
  const s = strings.settings;
  const [on, setOn] = useState<boolean | null>(null);
  const ask = useRef<HTMLDialogElement>(null);
  const [error, setError] = useState<UiError | null>(null);
  useEffect(() => {
    getAdultContent()
      .then(setOn)
      .catch((e: unknown) => {
        setError(toUiError(e));
      });
  }, []);
  const save = (next: boolean) => {
    ask.current?.close();
    setError(null);
    setAdultContent(next)
      .then(() => {
        setOn(next);
      })
      .catch((e: unknown) => {
        setError(toUiError(e));
      });
  };
  if (on === null) return error ? <ErrorNote error={error} /> : null;
  return (
    <>
      <label className="check-confirm">
        <input
          type="checkbox"
          checked={on}
          onChange={(e) => {
            if (e.target.checked) ask.current?.showModal();
            else save(false);
          }}
        />
        {s.adultLabel}
      </label>
      <p className="field-hint">{s.adultHint}</p>
      {/* The first button has the focus, so Enter and Escape both keep it off. */}
      <dialog ref={ask} className="ask" role="alertdialog" aria-labelledby="adult-ask" aria-describedby="adult-ask-text">
        <h2 id="adult-ask">{s.adultAsk}</h2>
        <p id="adult-ask-text">{s.adultAskText}</p>
        <div className="safe-actions">
          <button
            type="button"
            className="button"
            onClick={() => {
              ask.current?.close();
            }}
          >
            {s.adultNo}
          </button>
          <button
            type="button"
            className="button button-quiet"
            onClick={() => {
              save(true);
            }}
          >
            {s.adultYes}
          </button>
        </div>
      </dialog>
      {error && <ErrorNote error={error} />}
    </>
  );
}

/** One setting as a row of choices. */
function Choices({
  label,
  name,
  value,
  options,
  onPick,
}: {
  label: string;
  name: string;
  value: string;
  options: [string, string][];
  onPick: (value: string) => void;
}) {
  return (
    <fieldset className="choices">
      <legend className="field-label">{label}</legend>
      {options.map(([v, text]) => (
        <label key={v} className="choice">
          <input
            type="radio"
            name={name}
            checked={value === v}
            onChange={() => {
              onPick(v);
            }}
          />
          {text}
        </label>
      ))}
    </fieldset>
  );
}

/** One tab at a time. The others stay mounted, so a folder move or an export
 * keeps its progress while the user looks at another tab. */
function Tabs({ tabs }: { tabs: { id: string; label: string; content: ReactNode }[] }) {
  const [open, setOpen] = useState(tabs[0]?.id);
  return (
    <>
      <div
        role="tablist"
        className="settings-tabs"
        aria-label={strings.settings.title}
        onKeyDown={(e) => {
          const step = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : 0;
          if (step === 0) return;
          const at = tabs.findIndex((t) => t.id === open);
          const next = tabs.at((at + step) % tabs.length);
          if (!next) return;
          setOpen(next.id);
          document.getElementById(`tab-${next.id}`)?.focus();
        }}
      >
        {tabs.map((t) => (
          <button
            key={t.id}
            id={`tab-${t.id}`}
            type="button"
            role="tab"
            aria-selected={open === t.id}
            aria-controls={`panel-${t.id}`}
            tabIndex={open === t.id ? 0 : -1}
            onClick={() => {
              setOpen(t.id);
            }}
          >
            {t.label}
          </button>
        ))}
      </div>
      {tabs.map((t) => (
        <div key={t.id} id={`panel-${t.id}`} role="tabpanel" aria-labelledby={`tab-${t.id}`} hidden={open !== t.id}>
          {t.content}
        </div>
      ))}
    </>
  );
}

export function SettingsScreen({ onTour }: { onTour: () => void }) {
  const s = strings.settings;
  const [ui, setUi] = useState<UiSettings | null>(null);
  const [copies, setCopies] = useState<number | null>(null);
  const [askRestart, setAskRestart] = useState(false);
  const [copied, setCopied] = useState<boolean | null>(null);
  const [error, setError] = useState<UiError | null>(null);
  useEffect(() => {
    getUiSettings()
      .then(setUi)
      .catch((e: unknown) => {
        setError(toUiError(e));
      });
    listCopies()
      .then((list) => {
        setCopies(list.length);
      })
      .catch(() => {
        setCopies(null);
      });
  }, []);

  const pick = (key: string) => (value: string) => {
    if (!ui) return;
    const next = { ...ui, [key]: value };
    setUi(next);
    applyAppearance(next);
    setUiSetting(key, value).catch((e: unknown) => {
      setError(toUiError(e));
    });
  };

  const general = (
    <>
      {ui && (
        <section className="settings-group" aria-label={s.appearance}>
          <h2>{s.appearance}</h2>
          <Choices
            label={s.theme}
            name="theme"
            value={ui.ui_theme ?? "system"}
            options={s.themes}
            onPick={pick("ui_theme")}
          />
          <Choices
            label={s.textSize}
            name="text-size"
            value={ui.ui_text_size ?? "normal"}
            options={s.textSizes}
            onPick={pick("ui_text_size")}
          />
          <label className="check-confirm">
            <input
              type="checkbox"
              checked={ui.ui_motion === "reduce"}
              onChange={(e) => {
                pick("ui_motion")(e.target.checked ? "reduce" : "system");
              }}
            />
            {s.reduceMotion}
          </label>
          <p className="field-hint">{s.reduceMotionHint}</p>
        </section>
      )}
      <section className="settings-group" aria-label={s.notifications}>
        <h2>{s.notifications}</h2>
        <NotifyToggle />
      </section>
      <section className="settings-group" aria-label={strings.updates.title}>
        <h2>{strings.updates.title}</h2>
        <UpdateSettings />
      </section>
    </>
  );
  const characters = (
    <>
      <section className="settings-group" aria-label={s.growthLabel}>
        <h2>{s.growthLabel}</h2>
        <GrowthToggle />
      </section>
      <section className="settings-group" aria-label={s.content}>
        <h2>{s.content}</h2>
        <AdultToggle />
      </section>
    </>
  );
  const backups = (
    <>
      <Backups />
      <section className="settings-group" aria-label={s.safety}>
        <h2>{s.safety}</h2>
        <p>{copies === null ? s.copiesUnknown : s.copies(copies)}</p>
        {!askRestart ? (
          <button
            type="button"
            className="button button-quiet"
            onClick={() => {
              setAskRestart(true);
            }}
          >
            {s.restartSafe}
          </button>
        ) : (
          <div role="alertdialog" aria-label={s.restartSafe}>
            <p>{s.restartAsk}</p>
            <div className="safe-actions">
              <button
                type="button"
                className="button"
                onClick={() => {
                  restartSafe().catch((e: unknown) => {
                    setError(toUiError(e));
                  });
                }}
              >
                {s.restartYes}
              </button>
              <button
                type="button"
                className="button button-quiet"
                onClick={() => {
                  setAskRestart(false);
                }}
              >
                {strings.safe.cancel}
              </button>
            </div>
          </div>
        )}
      </section>
    </>
  );
  const help = (
    <>
      <section className="settings-group" aria-label={strings.tour.title}>
        <h2>{strings.tour.title}</h2>
        <button type="button" className="button button-quiet" onClick={onTour}>
          {strings.tour.start}
        </button>
      </section>
      <section className="settings-group" aria-label={s.problem}>
        <h2>{s.problem}</h2>
        <button
          type="button"
          className="button button-quiet"
          onClick={() => {
            diagnosticReport()
              .then((report) => navigator.clipboard.writeText(report))
              .then(() => {
                setCopied(true);
              })
              .catch(() => {
                setCopied(false);
              });
          }}
        >
          {strings.safe.copyReport}
        </button>
        {copied === true && <p className="field-hint">{strings.safe.copied}</p>}
        {copied === false && <p className="field-hint warn">{strings.safe.copyFailed}</p>}
        <p className="field-hint">{strings.safe.reportHint}</p>
      </section>
      <section className="settings-group" aria-label={s.licenses}>
        <h2>{s.licenses}</h2>
        <LicensesView />
      </section>
    </>
  );

  return (
    <section className="page settings">
      <h1>{s.title}</h1>
      {error && <ErrorNote error={error} />}
      <Tabs
        tabs={[
          { id: "general", label: s.general, content: general },
          { id: "characters", label: s.characters, content: characters },
          { id: "storage", label: s.storage, content: <Storage /> },
          { id: "backups", label: s.backups, content: backups },
          { id: "help", label: s.help, content: help },
        ]}
      />
    </section>
  );
}
