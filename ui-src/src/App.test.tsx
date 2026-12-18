// @vitest-environment jsdom
import { afterEach, expect, it, vi } from 'vitest';
import { render } from 'solid-js/web';
import App from './App';
let dispose: (() => void) | undefined;
afterEach(() => { dispose?.(); document.body.innerHTML = ''; });
const quiet = { callers: [], 'last-problem': null };
const mount = (reply: (args: any) => Promise<unknown>, overview: () => unknown = () => quiet) => {
  const calls: { name: string; args: any }[] = [];
  window.watane = { call: vi.fn(async (name: string, args: any) => {
    if (name === 'activity.read') return { ok: overview() };
    calls.push({ name, args }); return reply(args);
  }) } as any;
  const root = document.createElement('div'); document.body.append(root);
  dispose = render(() => <App />, root);
  const button = (text: string) => Array.from(root.querySelectorAll('button')).find(b => b.textContent === text)!;
  return { root, calls, button };
};
const supports = { ok: { stance: 'supports', score: 0.75, reasons: [{ text: 'Schedule says open', 'basis-ids': ['schedule'] }] } };
it('f_try_1_ac1_one_awaited_call_shows_verdict_and_basis', async () => {
  const { root, calls, button } = mount(async () => supports);
  button('Send to judge').click();
  await vi.waitFor(() => expect(root.textContent).toContain('Basis: schedule'));
  expect(calls).toHaveLength(1);
  // F-TRY-1: the page gets a typed verdict through one awaited call.
  expect(calls[0].name).toBe('judge.judge');
  expect(calls[0].args.request.basis[0]).toMatchObject({ id:'schedule', bearing:'for' });
  expect(root.textContent).toContain('0.75');
  expect(root.textContent).not.toContain('Poll result');
});
it('f_try_1_ac2_edits_get_a_new_request_key', async () => {
  const { root, calls, button } = mount(async () => supports);
  button('Send to judge').click();
  await vi.waitFor(() => expect(root.textContent).toContain('Verdict ready.'));
  const claim = root.querySelector('input[aria-label="Claim"]') as HTMLInputElement;
  claim.value = 'The bridge is safe'; claim.dispatchEvent(new InputEvent('input', { bubbles:true }));
  expect(root.textContent).toContain('Stale:');
  button('Send to judge').click();
  await vi.waitFor(() => expect(calls).toHaveLength(2));
  expect(calls[1].args.request.id).not.toBe(calls[0].args.request.id);
});
it('f_jdg_3_ac3_shows_typed_refusal', async () => {
  const { root, button } = mount(async () => ({ err:'judge-unavailable' }));
  button('Send to judge').click();
  await vi.waitFor(() => expect(root.textContent).toContain('Refused: judge-unavailable'));
});
it('f_see_1_ac4_lists_callers_without_content', async () => {
  const { root } = mount(async () => supports, () => ({ callers:[{ caller:'local/deliberation', recent:3, open:1, 'last-at':1764633600000 }], 'last-problem':null }));
  await vi.waitFor(() => expect(root.textContent).toContain('local/deliberation'));
  // F-SEE-1: activity names the caller without showing request content.
  expect(root.textContent).toContain('Used by');
  expect(root.textContent).not.toContain('secret claim');
});
it('f_key_1_ac4_explains_where_the_key_lives', async () => {
  // The legacy account-backed mod may have left this notice in state.
  const { root } = mount(async () => supports, () => ({ ...quiet, 'last-problem':'no-account' }));
  await vi.waitFor(() => expect(root.textContent).toContain('No Jev credential yet'));
  expect(root.textContent).toContain('route for api.typesafe.ai');
  expect(root.textContent).toContain('Jev');
});
it('f_see_1_s453_ac2_explains_a_full_share_refusal', async () => {
  const { root } = mount(async () => supports, () => ({ ...quiet, 'last-problem':'share-full' }));
  await vi.waitFor(() => expect(root.textContent).toContain('share is full'));
});
it('f_try_1_ac5_basis_items_get_unused_stable_ids', () => {
  const { root, button } = mount(async () => supports);
  button('Add item').click(); button('Add item').click();
  const ids = () => Array.from(root.querySelectorAll<HTMLInputElement>('input[aria-label$="ID"]')).map(e => e.value);
  expect(ids()).toEqual(['schedule','item-1','item-2']);
});
it('regress_S492_page_hint_for_missing_credential', async () => {
  const { root } = mount(async () => supports, () => ({ ...quiet, 'last-problem':'missing-credential' }));
  await vi.waitFor(() => expect(root.textContent).toContain('No Jev credential yet'));
});
it('f_key_1_explains_unapproved_gateway_scope', async () => {
  const { root } = mount(async () => supports, () => ({ ...quiet, 'last-problem':'not-in-scope' }));
  await vi.waitFor(() => expect(root.textContent).toContain('Approve the api.typesafe.ai request scope'));
});
