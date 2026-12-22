// The questions the leads have for the user (teamwire ADR 0071), with a reply
// box while actions are on. The lead's texts are shown as plain text.

import { useState } from "react";
import { MAX_ANSWER_CHARS } from "../shared/api.ts";
import type { Ask } from "../shared/teamwire.ts";
import { ActionDialog, errorOutcome, OutcomeLine } from "./Actions.tsx";
import { useClient } from "./hooks.ts";
import { answerOutcome, type Outcome } from "./model/actions.ts";
import { safeHref } from "./model/markdown.ts";
import { href } from "./model/route.ts";
import { spanText } from "./model/status.ts";

/**
 * `showTeam` is off on a team's own page. `problem` says why the list may lack
 * a question, so an empty or short list never passes for a whole one.
 */
export function Asks({ asks, problem, actions, showTeam }: { asks: readonly Ask[]; problem: string | null; actions: boolean; showTeam: boolean }) {
  // Kept here, not in the row, so the result stays on screen after the answered ask leaves the list.
  const [open, setOpen] = useState<Ask | null>(null);
  return (
    // The dialog keeps its own place in the tree: moving it when the list empties would restart it.
    <>
      {problem !== null && <p className="note error">Some questions for you may be missing here: {problem}</p>}
      {asks.length > 0 && <AskList asks={asks} actions={actions} showTeam={showTeam} onAnswer={setOpen} />}
      {open && <AnswerDialog ask={open} onClose={() => setOpen(null)} />}
    </>
  );
}

function AskList({ asks, actions, showTeam, onAnswer }: { asks: readonly Ask[]; actions: boolean; showTeam: boolean; onAnswer: (a: Ask) => void }) {
  return (
    <section className="asks" aria-labelledby="asks-h">
      <h2 id="asks-h">
        Questions for you <span className="count">{asks.length}</span>
      </h2>
      <ul>
        {asks.map((a) => {
          const url = safeHref(a.link);
          return (
            <li key={`${a.team}/${a.display_id}`}>
              <div className="ask-body">
                <p className="ask-text">{a.text}</p>
                <p>
                  <strong>The lead recommends:</strong> {a.recommend}
                </p>
                <p>
                  <strong>Waiting on this:</strong> {a.blocks}
                </p>
                <p className="sub">
                  {showTeam && (
                    <>
                      <a href={href.team(a.team)}>{a.title}</a> ·{" "}
                    </>
                  )}
                  <code>{a.display_id}</code> · asked {spanText(a.age_s)} ago
                  {a.link !== null && (
                    <>
                      {" · "}
                      {url ? (
                        <a href={url} target="_blank" rel="noreferrer noopener">
                          {a.link}
                        </a>
                      ) : (
                        <code>{a.link}</code>
                      )}
                    </>
                  )}
                </p>
              </div>
              {actions && (
                <button className="btn" aria-label={`Answer ${a.display_id} of ${a.title}`} onClick={() => onAnswer(a)}>
                  Answer
                </button>
              )}
            </li>
          );
        })}
      </ul>
    </section>
  );
}

function AnswerDialog({ ask, onClose }: { ask: Ask; onClose: () => void }) {
  const client = useClient();
  const [text, setText] = useState("");
  const [busy, setBusy] = useState(false);
  const [outcome, setOutcome] = useState<Outcome | null>(null);
  const chars = [...text].length;
  const valid = text.trim() !== "" && chars <= MAX_ANSWER_CHARS && !text.includes("\0");

  const send = async () => {
    setBusy(true);
    try {
      setOutcome(answerOutcome(await client.answer(ask.team, { id: ask.display_id, text }), ask.team));
    } catch (e) {
      setOutcome(errorOutcome(e));
    }
    setBusy(false);
  };

  return (
    <ActionDialog title={`Answer ${ask.display_id} of ${ask.title}`} busy={busy} onClose={onClose}>
      <p className="ask-text">{ask.text}</p>
      <p className="sub">The lead recommends: {ask.recommend}</p>
      {outcome ? (
        <>
          <OutcomeLine outcome={outcome} />
          <div className="dialog-buttons">
            <button className="btn" onClick={onClose} autoFocus>
              Close
            </button>
          </div>
        </>
      ) : (
        <form
          onSubmit={(e) => {
            e.preventDefault();
            if (valid && !busy) void send();
          }}
        >
          <label className="field">
            Your answer
            <textarea value={text} rows={4} autoFocus disabled={busy} onChange={(e) => setText(e.target.value)} />
          </label>
          <p className={chars > MAX_ANSWER_CHARS ? "note error" : "sub"}>
            {chars} of {MAX_ANSWER_CHARS} characters. It approves only what this question asks, and it cannot be changed after you send it.
          </p>
          <div className="dialog-buttons">
            <button type="submit" className="btn primary" disabled={!valid || busy}>
              {busy ? "Sending…" : "Send answer"}
            </button>
            <button type="button" className="btn" onClick={onClose} disabled={busy}>
              Cancel
            </button>
          </div>
        </form>
      )}
    </ActionDialog>
  );
}
