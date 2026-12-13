"""C8 on the real Jev mod through gateway's C12 scripted fake (P26, ST7b).

The fake is a local provider: it checks the approved host scope and supplies whole-body
answers without a vault, network, or key. Each preview starts with empty state.
"""
import json
import os
import subprocess
import urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def serve(folder=ROOT):
    out = subprocess.run(['watane-dev', 'serve', '--json', '--dir', folder],
                         text=True, capture_output=True, check=True)
    result = json.loads(out.stdout.splitlines()[-1])
    if not result['ok']:
        raise AssertionError('serve failed: ' + json.dumps(result['errors'])[:2000])
    return result['result']


def stop(folder=ROOT):
    subprocess.run(['watane-dev', 'serve', '--stop', '--dir', folder], check=True,
                   stdout=subprocess.DEVNULL)


def call(preview, name, args=None, host='system-one'):
    origin = preview['mcp']['url']
    port = origin.split(':')[2].split('/')[0]
    local = f'http://{host}.localhost:{port}'
    req = urllib.request.Request('http://localhost:' + port + '/call',
                                 json.dumps({'fn': name, 'args': args or {}}).encode(),
                                 headers={'Host': f'{host}.localhost:{port}', 'Origin': local,
                                          'Content-Type': 'application/json'})
    reply = json.load(urllib.request.urlopen(req, timeout=60))
    if 'value' not in reply:
        raise AssertionError(f'{host}.{name} failed: {reply}')
    return reply['value']


def gateway_answer(preview, answer):
    got = call(preview, 'script.put', {'host': 'api.jev.ai', 'answer': answer}, 'gateway')
    assert got == {'ok': 'set api.jev.ai'}, got


def respond(body, status=200):
    return {'respond': {'status': status, 'headers': [],
                        'body': list(json.dumps(body).encode())}}


def request(id_, claim='The library is open'):
    return {'request': {'id': id_, 'claim': claim, 'context': None, 'basis': [
        {'id': 'source-1', 'text': 'The schedule says open', 'bearing': 'for',
         'answered-by-asker': False}]}}


def run_step(preview, where, step):
    got = call(preview, step['call'], step.get('args', {}))
    assert got == step['returns'], f'{where}: expected {step["returns"]!r}, got {got!r}'


def contract_file(name):
    with open(os.path.join(ROOT, 'fake', 'tests', name + '.json')) as f:
        steps = json.load(f)['steps']
    with open(os.path.join(ROOT, 'tests', 'preview', name + '.json')) as f:
        plays = json.load(f)['plays']
    preview = serve()
    try:
        gateway_answer(preview, respond(plays[0]['jev']))
        for i, step in enumerate(steps):
            if name == 'contract' and i == 1:
                # F-JDG-2: a replay must retain the first result although the upstream changes.
                gateway_answer(preview, respond(plays[1]['jev']))
            run_step(preview, f'{name} step {i+1}', step)
    finally:
        stop()
    print(f'preview gateway: C8 {name} passed on real Jev mod')


def error_cases():
    causes = [
        ('not-in-scope', 'consent-refused', True),
        ('missing-credential', 'no-account', True),
        ('vault-unavailable', 'judge-unavailable', True),
        ('bad-request', 'judge-unavailable', True),
        ('upstream-failure', 'judge-unavailable', False),
    ]
    for c12, c8, retry_sends in causes:
        preview = serve()
        try:
            gateway_answer(preview, {'fail': c12})
            step = {'call': 'judge.judge', 'args': request('retry'), 'returns': {'err': c8}}
            run_step(preview, c12, step)
            seen = call(preview, 'activity.read')['ok']['last-problem']
            assert seen == c12, (c12, seen)
            gateway_answer(preview, respond({'answers': {
                'holds': {'noul': 0.75}, 'item_1': {'noul': 0.9}}}))
            want = {'ok': {'stance': 'supports', 'score': 0.75,
                           'reasons': [{'text': 'The schedule says open',
                                        'basis-ids': ['source-1']}]}}
            run_step(preview, c12 + ' retry', {**step, 'returns':
                     want if retry_sends else {'err': 'judge-unavailable'}})
        finally:
            stop()
    print('preview gateway: all five C12 errors mapped and replay classified')


def model_failures():
    # F-JDG-6: a response from the gateway that Jev refuses or that cannot be read is
    # recorded under the request key, so a later repeat cannot spend a second time.
    for label, answer in [('non-200', respond({'detail': 'bad request'}, 400)),
                          ('unreadable', {'respond': {'status': 200, 'headers': [],
                                                     'body': list(b'not json')}})]:
        preview = serve()
        try:
            gateway_answer(preview, answer)
            step = {'call': 'judge.judge', 'args': request(label),
                    'returns': {'err': 'judge-unavailable'}}
            run_step(preview, label, step)
            gateway_answer(preview, respond({'answers': {
                'holds': {'noul': 0.75}, 'item_1': {'noul': 0.9}}}))
            run_step(preview, label + ' replay', step)
        finally:
            stop()
    print('preview gateway: Jev failures recorded before their C8 reply')


def manifests():
    # F-KEY-1 / P26: this mod has a scoped gateway call and no credential-reading import.
    with open(os.path.join(ROOT, 'mod.toml')) as f:
        manifest = f.read()
    with open(os.path.join(ROOT, 'wit', 'world.wit')) as f:
        world = f.read()
    assert '"mods:gateway/send" = "api.jev.ai"' in manifest
    assert 'judge = true' not in manifest
    assert '[http]' not in manifest
    assert 'mods:gateway/send@0.1.0' in world
    assert 'accounts' not in world
    assert 'mods:gateway/send' not in open(os.path.join(ROOT, 'fake', 'wit', 'world.wit')).read()


def main():
    manifests()
    contract_file('contract')
    contract_file('unsettled')
    error_cases()
    model_failures()


if __name__ == '__main__':
    main()
