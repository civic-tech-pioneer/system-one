import { createSignal, For, onMount, Show } from 'solid-js';
import { Provenance, Subject } from './kit';

type Item = { id: string; text: string; bearing: 'for' | 'against' | 'context'; 'answered-by-asker': boolean };
type Verdict = { stance: string; score: number | null; reasons: { text: string; 'basis-ids': string[] }[] };
type Reply<T> = { ok: T } | { err: string };
type CallerActivity = { caller: string; recent: number; open: number; 'last-at': number };
type Overview = { callers: CallerActivity[]; 'last-problem': string | null };
const problemHint = (problem: string) => problem === 'no-account'
  ? 'No judge key yet. Enter Jev\'s key and origin in the app, on System One\'s manager page, under Judge key.'
  : `The last request that failed: ${problem}.`;
const when = (ms: number) => ms ? new Date(ms).toLocaleString() : '—';
declare global { interface Window { watane: { call: (name: string, args: unknown) => Promise<Reply<unknown>> } } }
const value = <T,>(reply: Reply<unknown>): T => { if ('err' in reply) throw new Error(reply.err); return reply.ok as T; };
const newId = () => globalThis.crypto?.randomUUID?.() ?? `request-${Date.now()}`;
const nextFreeItemId = (items: Item[]) => {
  const taken = new Set(items.map(item => item.id));
  let number = 1;
  while (taken.has(`item-${number}`)) number += 1;
  return `item-${number}`;
};

export default function App() {
  const [claim, setClaim] = createSignal('The library is open');
  const [items, setItems] = createSignal<Item[]>([{ id: 'schedule', text: 'The published schedule says it is open today.', bearing: 'for', 'answered-by-asker': false }]);
  const [context, setContext] = createSignal('');
  const [requestId, setRequestId] = createSignal('');
  const [status, setStatus] = createSignal('Ready to ask');
  const [verdict, setVerdict] = createSignal<Verdict | null>(null);
  const [busy, setBusy] = createSignal(false);
  const [activity, setActivity] = createSignal<Overview | null>(null);
  let lastAttempt: { signature: string; id: string } | undefined;
  const fields = () => ({ claim: claim(), basis: items(), context: context() || null });
  const [sent, setSent] = createSignal<{ signature: string; claim: string } | null>(null);
  const stale = () => { const s = sent(); return s && s.signature !== JSON.stringify(fields()) ? s : null; };
  const refresh = async () => {
    try { setActivity(value<Overview>(await window.watane.call('activity.read', {}))); } catch { /* the page shows the last view */ }
  };
  onMount(refresh);
  const update = (index: number, patch: Partial<Item>) => setItems(current => current.map((item, i) => i === index ? { ...item, ...patch } : item));
  const run = async (action: 'start' | 'poll' | 'cancel') => {
    setBusy(true);
    try {
      if (action === 'start') {
        const asked = fields();
        const signature = JSON.stringify(asked);
        const id = lastAttempt?.signature === signature && !verdict() ? lastAttempt.id : newId();
        lastAttempt = { signature, id };
        const replaced = requestId();
        if (replaced && replaced !== id) {
          try { await window.watane.call('judge.cancel', { id: replaced }); } catch { /* best effort */ }
        }
        if (id !== requestId()) { setRequestId(''); setVerdict(null); }
        value<string>(await window.watane.call('judge.start', { request: { id, ...asked } }));
        setRequestId(id); setSent({ signature, claim: asked.claim });
        setStatus(`Request ${id} started. Poll for the verdict.`);
        setVerdict(null);
      } else if (action === 'poll') {
        const result = value<'pending' | { ready: Verdict }>(await window.watane.call('judge.poll', { id: requestId() }));
        if (result === 'pending') setStatus('Still judging. Poll again.');
        else { setVerdict(result.ready); setStatus('Verdict ready. It remains available for another poll.'); }
      } else {
        value<null>(await window.watane.call('judge.cancel', { id: requestId() }));
        setStatus('Request cancelled or released.'); setVerdict(null); setRequestId(''); setSent(null); lastAttempt = undefined;
      }
    } catch (error) { setStatus(`Refused: ${error instanceof Error ? error.message : String(error)}`); }
    finally { setBusy(false); void refresh(); }
  };
  return <main class="shell"><header><p class="eyebrow">SYSTEM ONE · PLAYGROUND</p><h1>Try the judge</h1><p>Give the judge a claim and the evidence it may use. The answer is advice, based only on what you provide.</p><p class="note">System One asks Jev with the key you enter in the app, on this mod's manager page under Judge key; no mod ever sees it. The mods that may ask are listed there too, under Used by.</p></header>
    <section class="panel"><label>Query type<select aria-label="Query type"><option>Judge</option></select></label>
      <label>Claim<input aria-label="Claim" value={claim()} onInput={e => setClaim(e.currentTarget.value)} /></label>
      <div class="section-heading"><h2>Basis items</h2><button type="button" class="quiet" onClick={() => setItems(current => [...current, { id: nextFreeItemId(current), text: '', bearing: 'context', 'answered-by-asker': false }])}>Add item</button></div>
      <For each={items()}>{(item, index) => <fieldset class="item"><legend>Item {index() + 1}</legend><label>Stable ID<input aria-label={`Item ${index() + 1} ID`} value={item.id} onInput={e => update(index(), { id: e.currentTarget.value })} /></label><label>Text<textarea aria-label={`Item ${index() + 1} text`} value={item.text} onInput={e => update(index(), { text: e.currentTarget.value })} /></label><label>Bearing<select aria-label={`Item ${index() + 1} bearing`} value={item.bearing} onChange={e => update(index(), { bearing: e.currentTarget.value as Item['bearing'] })}><option value="for">For</option><option value="against">Against</option><option value="context">Context</option></select></label><label class="check"><input type="checkbox" checked={item['answered-by-asker']} onChange={e => update(index(), { 'answered-by-asker': e.currentTarget.checked })} /> Answered by the asker</label><button type="button" class="quiet" onClick={() => setItems(current => current.filter((_, i) => i !== index()))}>Remove</button></fieldset>}</For>
      <label>Optional context<textarea aria-label="Optional context" value={context()} onInput={e => setContext(e.currentTarget.value)} /></label>
      <div class="actions"><button class="pri" disabled={busy()} onClick={() => run('start')}>Send to judge</button><button disabled={busy() || !requestId()} onClick={() => run('poll')}>Poll result</button><button disabled={busy() || !requestId()} onClick={() => run('cancel')}>Cancel / release</button></div><p class="note">Closing or reloading this page leaves a request open until it expires, 24 hours after you sent it. Cancel / release it first to free it now.</p>
    </section><section class="panel response" aria-live="polite"><div class="section-heading"><h2>Response</h2><Provenance capability="System One judge" source="Jev" /></div><p role="status">{status()}</p><Show when={requestId()}><p><Subject id={requestId()} title="Request" /></p></Show><Show when={verdict()}>{result => <><Show when={stale()}>{old => <p class="note stale" role="note">Stale: this verdict judged "{old().claim}" (request {requestId()}), not your edit. Send to judge to ask about the edit.</p>}</Show><p class="stance">{result().stance}</p><p>Score: {result().score === null ? '—' : result().score}</p><h3>Reasons</h3><Show when={result().reasons.length} fallback={<p>No basis item settles this claim.</p>}><ul><For each={result().reasons}>{reason => <li>{reason.text} <small>Basis: {reason['basis-ids'].join(', ')}</small></li>}</For></ul></Show></>}</Show></section>
    <section class="panel" aria-label="Recent requests"><div class="section-heading"><h2>Recent requests by mod</h2><button type="button" class="quiet" onClick={() => void refresh()}>Refresh</button></div><p>Who asked in the last 24 hours. Only counts: never a claim, a basis or a verdict.</p>
      <Show when={activity()?.['last-problem']}>{problem => <p class="problem" role="note">{problemHint(problem())}</p>}</Show>
      <Show when={activity()?.callers.length} fallback={<p>No requests yet.</p>}><table><thead><tr><th>Asked by</th><th>Last 24 hours</th><th>Open</th><th>Last asked</th></tr></thead><tbody><For each={activity()?.callers}>{c => <tr><td>{c.caller === 'page' ? 'This page' : c.caller}</td><td>{c.recent}</td><td>{c.open}</td><td>{when(c['last-at'])}</td></tr>}</For></tbody></table></Show>
    </section></main>;
}
