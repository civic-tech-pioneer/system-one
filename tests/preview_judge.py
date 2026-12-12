"""Run C8's contract files on the real System One mod in a preview against watane's scripted
judge (host 19.9, dev 18.4), and check the typed account cause and recorded model failures.

The files are the fake's (`fake/tests/`): each runs in a fresh preview of the repository root
whose scripted judge answers with the Jev plays of `tests/preview/`. Steps compare as `watane-dev test` compares them.

Each preview with plays runs `scripted-responses` with `--log` (a wrapper that
WATANE_SCRIPTED_RESPONSES names, dev 18.4), and the judge's own receipts must show that every request
reached it as `POST /v1/systemone` with exactly one `authorization`, the host's fixture key
(the plays' `judge_key`): the mod adds none of its own (TECHNICAL 4, "The key"). No reply of the
mod to any call (`judge.*`, `activity.read`) holds that key or the judge's origin (F-KEY-1).

A scripted judge needs a development build of `watane` (host 19.9). With a release build the
preview has none: this script then says so and stops, unless REQUIRE_SCRIPTED_JUDGE=1, which the
CI job `preview-judge` sets.
"""
import json
import os
import shutil
import subprocess
import sys
import tempfile
import urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PLAYS = os.path.join(ROOT, 'tests', 'preview')
CONTRACT = ['contract', 'unsettled']


class NoScriptedJudge(Exception):
    pass


def scripted_program():
    """The `scripted-responses` that dev would run (dev 18.4), or None."""
    named = os.environ.get('WATANE_SCRIPTED_RESPONSES')
    if named:
        return os.path.realpath(named)
    dev = shutil.which('watane-dev')
    beside = dev and os.path.join(os.path.dirname(os.path.realpath(dev)), 'scripted-responses')
    if beside and os.access(beside, os.X_OK):
        return beside
    found = shutil.which('scripted-responses')
    return found and os.path.realpath(found)


def logging_program(log):
    """A wrapper that runs the scripted judge with `--log <log>`. The host clears the
    environment of the child (host 19.9), so every path in it is absolute."""
    program = scripted_program()
    if not program:
        raise NoScriptedJudge('no scripted-responses beside watane-dev or on PATH')
    path = os.path.join(tempfile.mkdtemp(), 'scripted-responses')
    with open(path, 'w') as f:
        f.write("#!/bin/sh\nexec '%s' \"$@\" --log '%s'\n" % (program, log))
    os.chmod(path, 0o755)
    return path


def check_receipts(receipts, key):
    """Every request that reached the judge is `POST /v1/systemone` with exactly one
    `authorization`, `Bearer <key>`: the host's key and none of the mod's."""
    if not receipts:
        raise AssertionError('the scripted judge received no request')
    for name, r in receipts:
        auth = [v for k, v in r['headers'] if k.lower() == 'authorization']
        # F-KEY-1: the host adds the participant's key; the mod never holds or adds one.
        if auth != ['Bearer ' + key]:
            raise AssertionError(f'judge request {name}: authorization {auth}, expected the '
                                 f"host's fixture key once")
        if (r['method'], r['path']) != ('POST', '/v1/systemone'):
            raise AssertionError(f"judge request {name}: {r['method']} {r['path']}")


def check_replies(replies, key, origin):
    """No reply of the mod holds the key or the entered origin: neither reaches a caller."""
    if not replies:
        raise AssertionError('the mod gave no reply to check')
    for reply in replies:
        # F-KEY-1: the key and the origin are never shown again, to a mod or the page.
        for secret, what in ((key, 'key'), (origin, 'origin')):
            if secret and secret in reply:
                raise AssertionError(f"a reply of the mod holds the judge's {what}: {reply[:500]}")


def read_receipts(log):
    folder = os.path.join(log, 'judge')
    names = sorted(os.listdir(folder), key=lambda n: int(n.split('.')[0])) \
        if os.path.isdir(folder) else []
    receipts = []
    for name in names:
        with open(os.path.join(folder, name)) as f:
            receipts.append((name, json.load(f)))
    return receipts


def receipts_checked(preview, script):
    receipts = read_receipts(preview['receipts'])
    check_receipts(receipts, script['judge_key'])
    check_replies(preview['replies'], script['judge_key'], preview['judge_origin'])
    return len(receipts)


def self_test():
    """check_receipts refuses another key, a second authorization and a wrong route."""
    good = {'method': 'POST', 'path': '/v1/systemone',
            'headers': [['content-type', 'application/json'], ['Authorization', 'Bearer k']]}
    check_receipts([('1.json', good)], 'k')
    bad = [
        [],
        [('1.json', {**good, 'headers': [['authorization', 'Bearer other']]})],
        [('1.json', {**good, 'headers': good['headers'] + [['authorization', 'Bearer k']]})],
        [('1.json', {**good, 'headers': [['content-type', 'application/json']]})],
        [('1.json', {**good, 'path': '/v1/other'})],
    ]
    for receipts in bad:
        try:
            check_receipts(receipts, 'k')
        except AssertionError:
            continue
        raise AssertionError(f'check_receipts accepted {receipts}')
    check_replies(['{"ok": "r1"}'], 'k-secret', 'http://judge.test:1')
    for replies in ([], ['{"ok": "k-secret"}'], ['{"err": "http://judge.test:1 refused"}']):
        try:
            check_replies(replies, 'k-secret', 'http://judge.test:1')
        except AssertionError:
            continue
        raise AssertionError(f'check_replies accepted {replies}')


def serve(script):
    args = ['watane-dev', 'serve', '--json', '--dir', ROOT]
    env = dict(os.environ)
    log = None
    if script is not None:
        path = os.path.join(tempfile.mkdtemp(), 'script.json')
        with open(path, 'w') as f:
            json.dump(script, f)
        args += ['--script', path]
        if script.get('plays'):
            log = tempfile.mkdtemp()
            env['WATANE_SCRIPTED_RESPONSES'] = logging_program(log)
    out = subprocess.run(args, text=True, capture_output=True, env=env)
    result = json.loads(out.stdout.splitlines()[-1])
    if script is not None and not result['ok'] \
            and [e['code'] for e in result['errors']] == ['env.preview_start']:
        # dev 18.4: a release watane, or no scripted-responses, cannot run a supplied script.
        raise NoScriptedJudge(result['errors'][0]['message'])
    if not result['ok']:
        raise AssertionError('serve failed: ' + json.dumps(result['errors'])[:2000])
    preview = result['result']
    preview['receipts'] = log
    preview['replies'] = []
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
    raw_reply = urllib.request.urlopen(req).read().decode()
    preview['replies'].append(raw_reply)
    reply = json.loads(raw_reply)
    if 'value' not in reply:
        raise AssertionError(f'{name} failed: {reply}')
    return reply['value']


def run_step(preview, where, step):
    name, args = step['call'], step.get('args', {})
    got = call(preview, name, args)
    if 'returns' not in step:
        return got
    want = step['returns']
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
    script = plays(name)
    preview = serve(script)
    try:
        for i, step in enumerate(steps, 1):
            run_step(preview, f'fake/tests/{name}.json step {i}', step)
    finally:
        stop()
    n = receipts_checked(preview, script)
    if name == 'contract' and n != 2:  # F-JDG-2: r1 repeated, r2 new
        raise AssertionError(f'F-JDG-2: r1 was repeated; judge got {n} requests, expected 2')
    print(f'preview judge: fake/tests/{name}.json passed on the real mod ({len(steps)} steps); '
          f"the judge got the host's key on each of its {n} requests")


def request(id_, claim='The library is open'):
    return {'request': {'id': id_, 'claim': claim, 'context': None, 'basis': [
        {'id': 'source-1', 'text': 'The schedule says open', 'bearing': 'for',
         'answered-by-asker': False}]}}


def regress_S453_replay_keeps_failure_notice():
    # F-SEE-1: a stored verdict does not prove a later failure has been resolved.
    # Preview restarts reset state, so an HTTP failure proves the same last-problem path.
    ok = {'ok': {'stance': 'supports', 'score': 0.75,
                 'reasons': [{'text': 'The schedule says open', 'basis-ids': ['source-1']}]}}
    script = {'judge_key': 'fixture-judge-key', 'plays': [
        raw({'jev': {'answers': {'holds': {'noul': 0.75}, 'item_1': {'noul': 0.9}}}}),
        raw({'jev-status': [400, {'detail': 'bad request'}]})]}
    preview = serve(script)
    try:
        run_step(preview, 'kept', {'call': 'judge.judge', 'args': request('kept'), 'returns': ok})
        run_step(preview, 'failed', {'call': 'judge.judge', 'args': request('failed'),
                                     'returns': {'err': 'judge-unavailable'}})
        run_step(preview, 'kept replay', {'call': 'judge.judge', 'args': request('kept'),
                                          'returns': ok})
        seen = call(preview, 'activity.read', {})['ok']['last-problem']
        if seen != 'the judge answered 400':
            raise AssertionError(f'regress_S453_replay_keeps_failure_notice: {seen!r}')
    finally:
        stop()


def regress_S453_full_share_notice_reaches_page():
    # F-SEE-1: a real full-share refusal must persist its cause for activity.read.
    with open(os.path.join(ROOT, 'fake', 'tests', 'state_full.json')) as f:
        steps = json.load(f)['steps']
    answers = {'holds': {'noul': 0.75}}
    answers.update({f'item_{i}': {'noul': 0.9} for i in range(1, 33)})
    script = {'judge_key': 'fixture-judge-key',
              'plays': [raw({'jev': {'answers': answers}}) for _ in steps[:-1]]}
    preview = serve(script)
    try:
        for i, step in enumerate(steps[:-1]):
            got = call(preview, step['call'], step['args'])
            if 'ok' not in got:
                raise AssertionError(f'full share step {i}: {got!r}')
        run_step(preview, 'full share', steps[-1])
        seen = call(preview, 'activity.read', {})['ok']['last-problem']
        if seen != 'share-full':
            raise AssertionError(f'regress_S453_full_share_notice_reaches_page: {seen!r}')
    finally:
        stop()


def unavailable(preview, id_, problem):
    run_step(preview, id_, {'call': 'judge.judge', 'args': request(id_),
                            'returns': {'err': 'judge-unavailable'}})
    seen = call(preview, 'activity.read', {})['ok']['last-problem']
    if problem not in seen:
        raise AssertionError(f'{id_}: last problem {seen!r}, expected {problem!r}')


def failures():
    script = plays('failures')
    preview = serve(script)
    try:
        unavailable(preview, 'down', 'failed')
        # F-JDG-6: the failed model call was recorded before its reply; replay
        # under the same caller and key must consume no next scripted answer.
        run_step(preview, 'down replay', {'call': 'judge.judge',
                                         'args': request('down'),
                                         'returns': {'err': 'judge-unavailable'}})
        unavailable(preview, 'jev-error', 'the judge answered 400')
        unavailable(preview, 'unreadable', "the judge's answer was unreadable")
        run_step(preview, 'after', {'call':'judge.judge','args':request('after'),
                  'returns':{'ok':{'stance':'supports','score':0.75,'reasons':[
                    {'text':'The schedule says open','basis-ids':['source-1']}]}}})
        # F-SEE-1 / regress_S355_stale_no_account: a later successful call clears the old failure notice.
        if call(preview, 'activity.read', {})['ok']['last-problem'] is not None:
            raise AssertionError('regress_S355_stale_no_account: success kept the old failure notice')
        callers = call(preview, 'activity.read', {})['ok']['callers']
        if [(c['caller'],c['recent'],c['open']) for c in callers] != [('page',4,0)]:
            raise AssertionError(f'activity: {callers}')
    finally:
        stop()
    n = receipts_checked(preview, script)
    print(f'preview judge: model failures are typed; the host supplied the key for {n} requests')
    preview = serve(None)
    try:
        run_step(preview, 'no-account', {'call': 'judge.judge', 'args': request('no-account'), 'returns': {'err': 'no-account'}})
        seen = call(preview, 'activity.read', {})['ok']['last-problem']
        if 'no-account' not in seen: raise AssertionError(f'no-account: last problem {seen!r}')
    finally:
        stop()
    # F-JDG-3: entering the account later lets the same request key reach Jev once.
    script = plays('contract')
    preview = serve(script)
    try:
        expected = {'call': 'judge.judge', 'args': request('no-account'),
                    'returns': {'ok': {'stance': 'supports', 'score': 0.75,
                                       'reasons': [{'text': 'The schedule says open',
                                                    'basis-ids': ['source-1']}]}}}
        run_step(preview, 'after-account', expected)
        run_step(preview, 'after-account repeat', expected)
    finally:
        stop()
    n = receipts_checked(preview, script)
    if n != 1:
        raise AssertionError(f'F-JDG-3: same key after account entry reached Jev {n} times')
    print('preview judge: no account released the key; entry judged its retry once')


def declares_judge(folder):
    """Whether `watane-dev check` reads `judge = true` in the mod of `folder` (pkg 4.2)."""
    out = subprocess.run(['watane-dev', 'check', '--json', '--dir', folder], text=True,
                         capture_output=True)
    result = json.loads(out.stdout.splitlines()[-1])
    if not result['ok']:
        raise AssertionError('check failed: ' + json.dumps(result['errors'])[:2000])
    return result['result']['judge'] is True


def manifests():
    # F-KEY-1: the real mod declares the judge key, so the app shows its Judge key section where
    # the participant enters, replaces and removes the key and origin (TECHNICAL 2, app 19.4).
    if not declares_judge(ROOT):
        raise AssertionError('F-KEY-1: the real mod must declare judge = true')
    # F-KEY-1 / F-MAKE-1: the scripted fake asks for no key at all.
    if declares_judge(os.path.join(ROOT, 'fake')):
        raise AssertionError('the scripted fake must not declare judge = true')
    print('preview judge: the real mod declares the judge key; the fake does not')


def main():
    self_test()
    manifests()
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
    regress_S453_replay_keeps_failure_notice()
    regress_S453_full_share_notice_reaches_page()


if __name__ == '__main__':
    main()
    sys.exit(0)
