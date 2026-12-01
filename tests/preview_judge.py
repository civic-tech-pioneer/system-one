"""Run C8's contract files on the real System One mod in a preview against watane's scripted
judge (host 19.9, dev 18.4), and check that each failure of the judge is `judge-unavailable`.

The files are the fake's (`fake/tests/`): each runs in a fresh preview of the repository root
whose scripted judge answers with the Jev plays of `tests/preview/`. Steps compare as
`watane-dev test` compares them, with one difference: a `poll` that expects anything but
`pending` polls again while the mod answers `pending` (the verdict arrives through a stream).

A scripted judge needs a development build of `watane` (host 19.9). With a release build the
preview has none: this script then says so and stops, unless REQUIRE_SCRIPTED_JUDGE=1, which the
CI job `preview-judge` sets.
"""
import json
import os
import subprocess
import sys
import tempfile
import time
import urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PLAYS = os.path.join(ROOT, 'tests', 'preview')
CONTRACT = ['contract', 'limit', 'refusals', 'unsettled']
WAIT_S = 10


class NoScriptedJudge(Exception):
    pass


def serve(script):
    args = ['watane-dev', 'serve', '--json', '--dir', ROOT]
    if script is not None:
        path = os.path.join(tempfile.mkdtemp(), 'script.json')
        with open(path, 'w') as f:
            json.dump(script, f)
        args += ['--script', path]
    out = subprocess.run(args, text=True, capture_output=True)
    result = json.loads(out.stdout.splitlines()[-1])
    if script is not None and not result['ok'] \
            and [e['code'] for e in result['errors']] == ['env.preview_start']:
        # dev 18.4: a release watane, or no scripted-responses, cannot run a supplied script.
        raise NoScriptedJudge(result['errors'][0]['message'])
    if not result['ok']:
        raise AssertionError('serve failed: ' + json.dumps(result['errors'])[:2000])
    preview = result['result']
    if script is not None and script.get('plays') and not preview.get('judge_origin'):
        stop()
        raise NoScriptedJudge(json.dumps(result.get('warnings')))
    return preview


def stop():
    subprocess.run(['watane-dev', 'serve', '--stop', '--dir', ROOT], check=True,
                   stdout=subprocess.DEVNULL)


def call(preview, name, args):
    origin = preview['pages'][0]['url'].rstrip('/')
    port = origin.rsplit(':', 1)[1].split('/')[0]
    host = origin.split('//', 1)[1].split('/')[0]
    req = urllib.request.Request('http://localhost:' + port + '/call',
                                 json.dumps({'fn': name, 'args': args}).encode(),
                                 headers={'Host': host, 'Origin': origin,
                                          'Content-Type': 'application/json'})
    reply = json.load(urllib.request.urlopen(req))
    if 'value' not in reply:
        raise AssertionError(f'{name} failed: {reply}')
    return reply['value']


def run_step(preview, where, step):
    name, args = step['call'], step.get('args', {})
    got = call(preview, name, args)
    if 'returns' not in step:
        return got
    want = step['returns']
    deadline = time.monotonic() + WAIT_S
    while name == 'judge.poll' and want != {'ok': 'pending'} and got == {'ok': 'pending'} \
            and time.monotonic() < deadline:
        time.sleep(0.1)
        got = call(preview, name, args)
    if got != want:
        raise AssertionError(f'{where} ({name}): expected {json.dumps(want)}, got {json.dumps(got)}')
    return got


def raw(play):
    """`{"jev": answer}` and `{"jev-status": [status, body]}` as dev 18.3's `raw` play."""
    if isinstance(play, dict) and ('jev' in play or 'jev-status' in play):
        status, body = play.get('jev-status') or (200, play['jev'])
        return {'raw': {'status': status, 'headers': [['content-type', 'application/json']],
                        'body': list(json.dumps(body).encode())}}
    if isinstance(play, dict) and 'slow' in play:
        return {'slow': {'ms': play['slow']['ms'], 'then': raw(play['slow']['then'])}}
    return play


def plays(name):
    """The script of `tests/preview/<name>.json`, its Jev answers written as JSON."""
    with open(os.path.join(PLAYS, name + '.json')) as f:
        script = json.load(f)
    script['plays'] = [raw(p) for p in script['plays']]
    return script


def contract_file(name):
    with open(os.path.join(ROOT, 'fake', 'tests', name + '.json')) as f:
        steps = json.load(f)['steps']
    preview = serve(plays(name))
    try:
        for i, step in enumerate(steps, 1):
            run_step(preview, f'fake/tests/{name}.json step {i}', step)
    finally:
        stop()
    print(f'preview judge: fake/tests/{name}.json passed on the real mod ({len(steps)} steps)')


def request(id_, claim='The library is open'):
    return {'request': {'id': id_, 'claim': claim, 'context': None, 'basis': [
        {'id': 'source-1', 'text': 'The schedule says open', 'bearing': 'for',
         'answered-by-asker': False}]}}


def unavailable(preview, id_, problem):
    run_step(preview, id_, {'call': 'judge.start', 'args': request(id_), 'returns': {'ok': id_}})
    run_step(preview, id_, {'call': 'judge.poll', 'args': {'id': id_},
                            'returns': {'err': 'judge-unavailable'}})
    seen = call(preview, 'activity.read', {})['ok']['last-problem']
    if seen != problem:
        raise AssertionError(f'{id_}: last problem {seen!r}, expected {problem!r}')


def failures():
    preview = serve(plays('failures'))
    try:
        # The plays answer in this order: down, a Jev error, an unreadable 200, then a verdict.
        unavailable(preview, 'down', 'failed')
        unavailable(preview, 'jev-error', 'the judge answered 400')
        unavailable(preview, 'unreadable', "the judge's answer was unreadable")
        run_step(preview, 'after', {'call': 'judge.start', 'args': request('after'),
                                    'returns': {'ok': 'after'}})
        run_step(preview, 'after', {'call': 'judge.poll', 'args': {'id': 'after'}, 'returns': {
            'ok': {'ready': {'stance': 'supports', 'score': 0.75, 'reasons': [
                {'text': 'The schedule says open', 'basis-ids': ['source-1']}]}}}})
        callers = call(preview, 'activity.read', {})['ok']['callers']
        if [(c['caller'], c['recent'], c['open']) for c in callers] != [('page', 4, 4)]:
            raise AssertionError(f'activity: {callers}')
    finally:
        stop()
    print('preview judge: down, a Jev error and an unreadable answer are judge-unavailable')
    preview = serve(None)
    try:
        unavailable(preview, 'no-account', 'no-account')
    finally:
        stop()
    print('preview judge: no account is judge-unavailable')


def main():
    try:
        for name in CONTRACT:
            contract_file(name)
    except NoScriptedJudge as e:
        if os.environ.get('REQUIRE_SCRIPTED_JUDGE') == '1':
            raise
        print('preview judge: NOT RUN here: this watane has no scripted judge (a release build); '
              'the CI job preview-judge runs it. ' + str(e))
        return
    failures()


if __name__ == '__main__':
    main()
    sys.exit(0)
