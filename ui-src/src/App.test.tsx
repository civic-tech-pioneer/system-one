// @vitest-environment jsdom
import { afterEach, expect, it, vi } from 'vitest';
import { render } from 'solid-js/web';
import App from './App';

let dispose: (() => void) | undefined;
afterEach(() => { dispose?.(); document.body.innerHTML = ''; });

it('ac2_sends_typed_basis_and_shows_retained_verdict', async () => {
  const calls: { name: string; args: unknown }[] = [];
  window.watane = { call: vi.fn(async (name, args) => {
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
  expect(request.basis[0]).toMatchObject({ id: 'schedule', bearing: 'for' });
  button('Poll result').click();
  await vi.waitFor(() => expect(root.textContent).toContain('Basis: schedule'));
  expect(root.textContent).toContain('0.75');
});

const mount = (call: (name: string, args: any) => Promise<unknown>) => {
  const calls: { name: string; args: any }[] = [];
  window.watane = { call: vi.fn(async (name: string, args: any) => { calls.push({ name, args }); return call(name, args); }) } as any;
  const root = document.createElement('div'); document.body.append(root);
  dispose = render(() => <App />, root);
  const button = (text: string) => Array.from(root.querySelectorAll('button')).find(b => b.textContent === text)!;
  return { root, calls, button };
};
it('edited_request_after_start_gets_a_fresh_id', async () => {
  const { root, calls, button } = mount(async (name, args) => ({ ok: args.request?.id ?? null }));
  button('Send to judge').click();
  await vi.waitFor(() => expect(calls).toHaveLength(1));
  await vi.waitFor(() => expect(button('Send to judge').disabled).toBe(false));
  const claim = root.querySelector('input[aria-label="Claim"]') as HTMLInputElement;
  claim.value = 'The bridge is safe'; claim.dispatchEvent(new InputEvent('input', { bubbles: true }));
  button('Send to judge').click();
  await vi.waitFor(() => expect(calls).toHaveLength(2));
  expect(calls[1].args.request.id).not.toBe(calls[0].args.request.id);
});
it('refused_start_does_not_enable_poll', async () => {
  const { root, button } = mount(async () => ({ err: 'basis-refused' }));
  button('Send to judge').click();
  await vi.waitFor(() => expect(root.textContent).toContain('basis-refused'));
  expect(button('Poll result').disabled).toBe(true);
});
