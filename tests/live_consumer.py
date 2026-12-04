"""Exercise C8 through a real preview host, including a withdrawn Call grant: on the scripted
fake (`fake/`), then on the real mod (the repository root) against watane's scripted judge.

The consumer fixture is the same for both; only the folder that its `.watane-dev.json` names
as the provider `system-one` differs (TECHNICAL 2). The real mod's run needs a development
`watane` (see `tests/preview_judge.py`); without one it is reported as not run, unless
REQUIRE_SCRIPTED_JUDGE=1.
"""
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
import urllib.request

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import preview_judge  # noqa: E402

ROOT = preview_judge.ROOT
FIXTURE = os.path.join(ROOT, 'tests', 'fixtures', 'consumer')


def call(preview, name, args=None):
    body = {'jsonrpc': '2.0', 'id': 1, 'method': 'tools/call', 'params': {
        'name': 'judge-consumer_probe_' + name, 'arguments': args or {}}}
    req = urllib.request.Request(preview['mcp']['url'], json.dumps(body).encode(), headers={
        'Authorization': 'Bearer ' + preview['mcp']['token'], 'Content-Type': 'application/json'})
    return json.load(urllib.request.urlopen(req))


def value(response):
    assert 'error' not in response and not response['result'].get('isError'), response
    text = response['result']['content'][0]['text']
    try:
        return json.loads(text)
    except json.JSONDecodeError:
        return text


def page(preview, name, args):
    origin = [p['url'] for p in preview['pages'] if '//system-one.' in (p['url'] or '')][0].rstrip('/')
    port = preview['mcp']['url'].split(':')[2].split('/')[0]
    req = urllib.request.Request('http://localhost:' + port + '/call',
                                 json.dumps({'fn': name, 'args': args}).encode(),
                                 headers={'Host': 'system-one.localhost:' + port,
                                          'Origin': origin, 'Content-Type': 'application/json'})
    return json.load(urllib.request.urlopen(req))


def consumer(provider):
    """A copy of the consumer fixture whose provider `system-one` is the folder `provider`."""
    folder = os.path.join(tempfile.mkdtemp(), 'consumer')
    shutil.copytree(FIXTURE, folder, ignore=shutil.ignore_patterns('target', 'logic.wasm'))
    with open(os.path.join(folder, '.watane-dev.json'), 'w') as f:
        json.dump({'local_providers': {'system-one': provider}}, f)
    return folder


ADVICE_END = ' That is advice; I approve nothing on it.'
FAKE_ADVICE = ('My judge thinks "The library is open" holds (0.75), because: Schedule says open.'
               + ADVICE_END)


def is_advice(text, exact):
    """The consumer's result is its own advice, never a decision (F-JDG-4)."""
    if exact is not None:
        return text == exact
    return isinstance(text, str) and text.startswith('My judge thinks "The library is open" holds (') \
        and text.endswith(ADVICE_END)


def journey(folder, script, with_page, advice=None):
    args = ['watane-dev', 'serve', '--json', '--dir', folder]
    if script is not None:
        path = os.path.join(tempfile.mkdtemp(), 'script.json')
        with open(path, 'w') as f:
            json.dump(script, f)
        args += ['--script', path]
    out = subprocess.run(args, text=True, capture_output=True)
    result = json.loads(out.stdout.splitlines()[-1])
    if script is not None and not result['ok'] \
            and [e['code'] for e in result['errors']] == ['env.preview_start']:
        raise preview_judge.NoScriptedJudge(result['errors'][0]['message'])
    assert result['ok'], result['errors']
    preview = result['result']
    try:
        if script is not None and not preview.get('judge_origin'):
            raise preview_judge.NoScriptedJudge(json.dumps(result['warnings']))
        if with_page:
            own = page(preview, 'judge.start', {'request': {'id': 'live-1',
                'claim': 'The bridge is safe', 'basis': [{'id': 'inspection',
                'text': 'Inspection found damage', 'bearing': 'against',
                'answered-by-asker': False}], 'context': None}})
            assert own['value'] == {'ok': 'live-1'}, own
        # F-JDG-1: a granted consumer starts a request and reads its result later.
        assert value(call(preview, 'start', {'id': 'live-1'})) is True
        for _ in range(200):
            # F-JDG-4: the consumer shows the verdict as advice in its own agent voice.
            if is_advice(value(call(preview, 'read-result')), advice):
                break
            time.sleep(0.05)
        else:
            raise AssertionError('consumer timer did not read the judge verdict: '
                                 + repr(call(preview, 'read-result')))
        assert value(call(preview, 'withdraw')) is True
        denied = call(preview, 'start', {'id': 'live-denied'})
        # F-GRANT-1 / F-JDG-3: the host's withdrawn-grant refusal reaches the caller.
        assert denied['result'].get('isError'), denied
        assert 'not_granted' in str(denied) or 'not granted' in str(denied), denied
    finally:
        subprocess.run(['watane-dev', 'serve', '--stop', '--dir', folder], check=True,
                       stdout=subprocess.DEVNULL)


def main():
    # F-MAKE-1: the same consumer fixture runs against the scripted provider.
    journey(consumer(os.path.join(ROOT, 'fake')), None, with_page=False, advice=FAKE_ADVICE)
    print('live consumer (fake): timer read, the verdict shown as advice, and host grant refusal '
          'passed')
    try:
        journey(consumer(ROOT), preview_judge.plays('contract'), with_page=True)
    except preview_judge.NoScriptedJudge as e:
        if os.environ.get('REQUIRE_SCRIPTED_JUDGE') == '1':
            raise
        print('live consumer (real mod): NOT RUN here: this watane has no scripted judge; '
              'the CI job preview-judge runs it. ' + str(e))
        return
    print('live consumer (real mod): page isolation, timer read and host grant refusal passed')


if __name__ == '__main__':
    main()
