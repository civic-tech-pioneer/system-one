// @vitest-environment jsdom
import { afterEach, expect, it, vi } from 'vitest';
import { render } from 'solid-js/web';
import App from './App';

let dispose: (() => void) | undefined;
afterEach(() => { dispose?.(); document.body.innerHTML = ''; });

it('ac2_sends_typed_basis_and_shows_retained_verdict', async () => {
  const calls: { name: string; args: unknown }[] = [];
  window.watane = { call: vi.fn(async (name, args) => {
    if (name === 'activity.read') return { ok: { callers: [], 'last-problem': null } };
    calls.push({ name, args });
    if (name === 'judge.start') return { ok: (args as { request: { id: string } }).request.id };
    return { ok: { ready: { stance: 'supports', score: 0.75, reasons: [{ text: 'Schedule says open', 'basis-ids': ['schedule'] }] } } };
  }) };
  const root = document.createElement('div'); document.body.append(root);
  dispose = render(() => <App />, root);
  const button = (text: string) => Array.from(root.querySelectorAll('button')).find(b => b.textContent === text)!;
  button('Send to judge').click();
  await vi.waitFor(() => expect(calls).toHaveLength(1));
  const request = (calls[0].args as { request: { basis: { id: string; bearing: string }[] } }).request;
  // F-TRY-1: the page sends a typed Jev judgment request.
  expect(request.basis[0]).toMatchObject({ id: 'schedule', bearing: 'for' });
  button('Poll result').click();
  await vi.waitFor(() => expect(root.textContent).toContain('Basis: schedule'));
  expect(root.textContent).toContain('0.75');
});

const quiet = { callers: [], 'last-problem': null };
const mount = (call: (name: string, args: any) => Promise<unknown>, overview: () => unknown = () => quiet) => {
  const calls: { name: string; args: any }[] = [];
  const reads: number[] = [];
  window.watane = { call: vi.fn(async (name: string, args: any) => {
    if (name === 'activity.read') { reads.push(Date.now()); return { ok: overview() }; }
    calls.push({ name, args }); return call(name, args);
  }) } as any;
  const root = document.createElement('div'); document.body.append(root);
  dispose = render(() => <App />, root);
  const button = (text: string) => Array.from(root.querySelectorAll('button')).find(b => b.textContent === text)!;
  return { root, calls, button, reads };
};
it('edited_request_after_start_gets_a_fresh_id', async () => {
  const { root, calls, button } = mount(async (name, args) => ({ ok: args.request?.id ?? null }));
  button('Send to judge').click();
  await vi.waitFor(() => expect(calls).toHaveLength(1));
  await vi.waitFor(() => expect(button('Send to judge').disabled).toBe(false));
  const claim = root.querySelector('input[aria-label="Claim"]') as HTMLInputElement;
  claim.value = 'The bridge is safe'; claim.dispatchEvent(new InputEvent('input', { bubbles: true }));
  button('Send to judge').click();
  await vi.waitFor(() => expect(calls.filter(call => call.name === 'judge.start')).toHaveLength(2));
  expect(calls.filter(call => call.name === 'judge.start')[1].args.request.id).not.toBe(calls[0].args.request.id);
});
it('unchanged_request_after_start_reuses_its_id', async () => {
  const { calls, button } = mount(async (_name, args) => ({ ok: args.request.id }));
  button('Send to judge').click();
  await vi.waitFor(() => expect(button('Send to judge').disabled).toBe(false));
  button('Send to judge').click();
  await vi.waitFor(() => expect(calls).toHaveLength(2));
  expect(calls[1].args.request.id).toBe(calls[0].args.request.id);
});
it('refused_start_does_not_enable_poll', async () => {
  const { root, button } = mount(async () => ({ err: 'basis-refused' }));
  button('Send to judge').click();
  await vi.waitFor(() => expect(root.textContent).toContain('basis-refused'));
  expect(button('Poll result').disabled).toBe(true);
});

it('ac2_shows_refusal_cause_and_retry_resends_same_request', async () => {
  let attempts = 0;
  const { root, calls, button } = mount(async (_name, args) => {
    attempts += 1;
    return attempts === 1 ? { err: 'judge-unavailable' } : { ok: args.request.id };
  });
  button('Send to judge').click();
  await vi.waitFor(() => expect(root.textContent).toContain('judge-unavailable'));
  expect(button('Poll result').disabled).toBe(true);
  button('Send to judge').click();
  await vi.waitFor(() => expect(calls).toHaveLength(2));
  expect(calls[1].args.request.id).toBe(calls[0].args.request.id);
  await vi.waitFor(() => expect(button('Poll result').disabled).toBe(false));
});

it('ac2_cancel_calls_judge_cancel_and_clears_request', async () => {
  const { root, calls, button } = mount(async (name, args) => name === 'judge.start' ? { ok: args.request.id } : { ok: null });
  button('Send to judge').click();
  await vi.waitFor(() => expect(button('Cancel / release').disabled).toBe(false));
  button('Cancel / release').click();
  await vi.waitFor(() => expect(calls).toHaveLength(2));
  expect(calls[1]).toMatchObject({ name: 'judge.cancel', args: { id: calls[0].args.request.id } });
  await vi.waitFor(() => expect(root.textContent).toContain('Request cancelled or released.'));
  await vi.waitFor(() => expect(button('Poll result').disabled).toBe(true));
  expect(root.textContent).not.toContain('Request ' + calls[0].args.request.id);
});

it('send_after_verdict_gets_a_fresh_id', async () => {
  const { root, calls, button } = mount(async (name, args) => name === 'judge.start'
    ? { ok: args.request.id }
    : { ok: { ready: { stance: 'supports', score: 0.75, reasons: [] } } });
  button('Send to judge').click();
  await vi.waitFor(() => expect(button('Poll result').disabled).toBe(false));
  button('Poll result').click();
  await vi.waitFor(() => expect(calls).toHaveLength(2));
  await vi.waitFor(() => expect(root.textContent).toContain('Verdict ready.'));
  await vi.waitFor(() => expect(button('Send to judge').disabled).toBe(false));
  button('Send to judge').click();
  await vi.waitFor(() => expect(calls.filter(call => call.name === 'judge.start')).toHaveLength(2));
  expect(calls.filter(call => call.name === 'judge.start')[1].args.request.id).not.toBe(calls[0].args.request.id);
});

it('new_request_releases_the_one_it_replaces', async () => {
  const { root, calls, button } = mount(async (name, args) => name === 'judge.start'
    ? { ok: args.request.id }
    : name === 'judge.poll' ? { ok: { ready: { stance: 'supports', score: 0.75, reasons: [] } } } : { ok: null });
  button('Send to judge').click();
  await vi.waitFor(() => expect(button('Poll result').disabled).toBe(false));
  button('Poll result').click();
  await vi.waitFor(() => expect(root.textContent).toContain('Verdict ready.'));
  const first = calls[0].args.request.id;
  button('Send to judge').click();
  await vi.waitFor(() => expect(calls.filter(c => c.name === 'judge.start')).toHaveLength(2));
  expect(calls).toContainEqual({ name: 'judge.cancel', args: { id: first } });
});

it('refused_cancel_does_not_block_the_replacement_start', async () => {
  const { root, calls, button } = mount(async (name, args) => name === 'judge.start'
    ? { ok: args.request.id }
    : name === 'judge.poll' ? { ok: { ready: { stance: 'supports', score: 0.75, reasons: [] } } }
    : { err: 'unknown-request-id' });
  button('Send to judge').click();
  await vi.waitFor(() => expect(button('Poll result').disabled).toBe(false));
  button('Poll result').click();
  await vi.waitFor(() => expect(root.textContent).toContain('Verdict ready.'));
  button('Send to judge').click();
  await vi.waitFor(() => expect(calls.filter(call => call.name === 'judge.start')).toHaveLength(2));
  expect(calls.map(call => call.name)).toEqual(['judge.start', 'judge.poll', 'judge.cancel', 'judge.start']);
});

it('add_uses_the_next_free_basis_item_number', () => {
  const { root, button } = mount(async () => ({ ok: null }));
  button('Add item').click();
  button('Add item').click();
  const items = () => Array.from(root.querySelectorAll<HTMLInputElement>('input[aria-label$="ID"]')).map(input => input.value);
  expect(items()).toEqual(['schedule', 'item-1', 'item-2']);
  const second = root.querySelectorAll('fieldset.item')[1];
  (second.querySelector('button') as HTMLButtonElement).click();
  button('Add item').click();
  expect(items()).toEqual(['schedule', 'item-2', 'item-1']);
});

it('ac2_lists_recent_requests_by_mod_without_content', async () => {
  const { root } = mount(async () => ({ ok: null }), () => ({ callers: [
    { caller: 'local/deliberation', recent: 3, open: 1, 'last-at': 1764633600000 },
    { caller: 'page', recent: 1, open: 0, 'last-at': 1764633500000 }], 'last-problem': null }));
  await vi.waitFor(() => expect(root.textContent).toContain('local/deliberation'));
  const rows = Array.from(root.querySelectorAll('tbody tr')).map(tr => Array.from(tr.querySelectorAll('td')).slice(0, 3).map(td => td.textContent));
  // F-SEE-1: recent requests are grouped by caller without content.
  expect(rows).toEqual([['local/deliberation', '3', '1'], ['This page', '1', '0']]);
});

it('ac2_says_where_the_key_goes_and_who_may_ask_and_names_jev', async () => {
  const { root } = mount(async () => ({ ok: null }), () => ({ callers: [], 'last-problem': 'no-account' }));
  await vi.waitFor(() => expect(root.textContent).toContain('No judge key yet'));
  expect(root.textContent).toContain('under Judge key');
  // F-SEE-1: the page points to the manager's granted-mod list.
  expect(root.textContent).toContain('Used by');
  expect(root.textContent).toContain('Jev');
  expect(root.textContent).toContain('No requests yet.');
});

it('ac2_refreshes_the_activity_after_each_request', async () => {
  const { button, reads } = mount(async (_name, args) => ({ ok: args.request.id }));
  await vi.waitFor(() => expect(reads).toHaveLength(1));
  button('Send to judge').click();
  await vi.waitFor(() => expect(reads).toHaveLength(2));
});

it('poll_after_an_unsent_edit_marks_the_verdict_stale', async () => {
  const { root, calls, button } = mount(async (name, args) => name === 'judge.start'
    ? { ok: args.request.id }
    : { ok: { ready: { stance: 'supports', score: 0.75, reasons: [] } } });
  const stale = () => root.querySelector('.stale');
  const claim = root.querySelector('input[aria-label="Claim"]') as HTMLInputElement;
  const edit = (text: string) => { claim.value = text; claim.dispatchEvent(new InputEvent('input', { bubbles: true })); };
  button('Send to judge').click();
  await vi.waitFor(() => expect(button('Poll result').disabled).toBe(false));
  button('Poll result').click();
  await vi.waitFor(() => expect(root.textContent).toContain('Verdict ready.'));
  expect(stale()).toBeNull();
  edit('The bridge is safe');
  await vi.waitFor(() => expect(button('Poll result').disabled).toBe(false));
  button('Poll result').click();
  await vi.waitFor(() => expect(calls.filter(c => c.name === 'judge.poll')).toHaveLength(2));
  const id = calls[0].args.request.id;
  await vi.waitFor(() => expect(stale()?.textContent).toBe(
    `Stale: this verdict judged "The library is open" (request ${id}), not your edit. Send to judge to ask about the edit.`));
  expect(root.textContent).toContain('supports');
  edit('The library is open');
  await vi.waitFor(() => expect(stale()).toBeNull());
});

it('s307_1_ac2_explains_request_lifetime_beside_actions', () => {
  const { root } = mount(async () => ({ ok: null }));
  expect(root.querySelector('.actions')?.nextElementSibling?.textContent).toBe('Closing or reloading this page leaves a request open until it expires, 24 hours after you sent it. Cancel / release it first to free it now.');
  expect(root.querySelector('.actions')?.nextElementSibling?.classList.contains('note')).toBe(true);
});

it('s307_2_ac1_marks_only_send_as_primary', () => {
  const { root, button } = mount(async () => ({ ok: null }));
  expect(button('Send to judge').classList.contains('pri')).toBe(true);
  expect(Array.from(root.querySelectorAll('button.pri'))).toEqual([button('Send to judge')]);
});
