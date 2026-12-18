"""C8 on the real Jev mod through gateway's C12 scripted fake (P26, ST7b).

The fake is a local provider: it checks the approved host scope and supplies whole-body
answers without a vault, network, or key. Each preview starts with empty state.
"""
import json
import os
import re
import shutil
import subprocess
import sys
import tomllib
import urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ALLOWED_IMPORTS = {
    'watane:host/refusal@0.2.0',
    'watane:host/state@0.2.0',
    'watane:host/caller@0.2.0',
    'mods:gateway/send@0.1.0',
    # Rust's WASI 0.3 standard library imports (TECHNICAL 4, R3.a).
    'wasi:cli/environment@0.3.0',
    'wasi:cli/exit@0.3.0',
    'wasi:cli/types@0.3.0',
    'wasi:cli/stdin@0.3.0',
    'wasi:cli/stdout@0.3.0',
    'wasi:cli/stderr@0.3.0',
    'wasi:cli/terminal-input@0.3.0',
    'wasi:cli/terminal-output@0.3.0',
    'wasi:cli/terminal-stdin@0.3.0',
    'wasi:cli/terminal-stdout@0.3.0',
    'wasi:cli/terminal-stderr@0.3.0',
    'wasi:clocks/types@0.3.0',
    'wasi:clocks/monotonic-clock@0.3.0',
    'wasi:clocks/system-clock@0.3.0',
}
DECLARED_IMPORTS = {
    'watane:host/refusal@0.2.0',
    'watane:host/state@0.2.0',
    'watane:host/caller@0.2.0',
    'mods:gateway/send@0.1.0',
}


class WasmToolsError(RuntimeError):
    """The WIT tool failed before an import-guard verdict could be reached."""


def wasm_tools(*args):
    try:
        version = subprocess.run(['wasm-tools', '--version'], capture_output=True,
                                 text=True, check=True).stdout.strip()
        if version.split()[:2] != ['wasm-tools', '1.264.0']:
            raise WasmToolsError(
                f'wasm-tools 1.264.0 is required on PATH (found {version})')
        return subprocess.run(['wasm-tools', *args], capture_output=True,
                              text=True, check=True).stdout
    except FileNotFoundError as exc:
        raise WasmToolsError('wasm-tools 1.264.0 is required on PATH') from exc
    except subprocess.CalledProcessError as exc:
        raise WasmToolsError(f'wasm-tools failed: {exc.stderr or exc.stdout or exc}') from exc


def require_imports(actual, allowed, source):
    extra = set(actual) - allowed
    missing = allowed - set(actual)
    assert not extra and not missing, (
        f'{source} imports differ: unexpected {sorted(extra)}, missing {sorted(missing)}')


def declared_imports(wit_dir):
    """Use wasm-tools' resolved WIT graph, so world includes are expanded."""
    graph = json.loads(wasm_tools('component', 'wit', '--json', wit_dir))
    packages = graph['packages']
    package = next(p for p in packages if p['name'] == 'mods:system-one@0.1.0')
    world = graph['worlds'][package['worlds']['system-one']]
    names = []
    for imported in world['imports'].values():
        assert 'interface' in imported, f'unexpected world import: {imported}'
        interface = graph['interfaces'][imported['interface']['id']]
        assert interface['name'] is not None, 'unexpected inline world import'
        package_name = packages[interface['package']]['name']
        namespace, version = package_name.split('@', 1)
        names.append(f'{namespace}/{interface["name"]}@{version}')
    return names


def assert_declared_imports(wit_dir):
    require_imports(declared_imports(wit_dir), DECLARED_IMPORTS, 'declared world')


def component_imports(wit):
    """Read imports from the component's decoded WIT, rejecting unknown syntax."""
    if re.search(r'\binclude\b', wit):
        raise AssertionError('component WIT contains an unresolved include')
    statements = re.findall(r'\bimport\b[^;]*;', wit)
    imports = []
    for statement in statements:
        match = re.fullmatch(r'\s*import\s+(?:(?:[\w-]+)\s*:\s*)?'
                             r'([\w-]+:[\w-]+/[\w-]+@[\w.\-]+)\s*;', statement)
        if not match:
            raise AssertionError('unrecognized component import: ' + statement)
        imports.append(match.group(1))
    return imports


def top_level_imports(wat):
    """Read depth-one imports from canonical `wasm-tools print` output."""
    lines = re.findall(r'^  \(import\b[^\n]*', wat, re.MULTILINE)
    names = []
    for line in lines:
        match = re.match(r'^  \(import\s+"([^"\n]+)"\s+\(', line)
        assert match, f'unrecognized top-level binary import: {line}'
        names.append(match.group(1))
    return names


def interface_types(graph, name):
    """Resolve an imported interface to a structural, index-independent signature."""
    match = re.fullmatch(r'([^/]+)/([^@]+)@([^@]+)', name)
    assert match, f'unrecognized component import name: {name}'
    namespace, interface_name, version = match.groups()
    package_name = f'{namespace}@{version}'
    package = next((p for p in graph['packages'] if p['name'] == package_name), None)
    assert package is not None, f'missing component import package: {name}'
    assert interface_name in package['interfaces'], f'missing component import interface: {name}'
    interface = graph['interfaces'][package['interfaces'][interface_name]]

    def type_of(ref):
        if not isinstance(ref, int):
            return ref
        kind = graph['types'][ref]['kind']
        if kind == 'resource':
            resource = graph['types'][ref]
            owner = graph['interfaces'][resource['owner']['interface']]
            owner_package = graph['packages'][owner['package']]['name']
            return ('resource', owner_package, owner['name'], resource['name'])
        if isinstance(kind, str):
            return kind
        tag, value = next(iter(kind.items()))
        if tag == 'type':
            return type_of(value)
        if tag in ('list', 'option', 'future', 'stream'):
            return (tag, type_of(value))
        if tag == 'handle':
            direction, target = next(iter(value.items()))
            return (tag, direction, type_of(target))
        if tag == 'result':
            return (tag, type_of(value['ok']), type_of(value['err']))
        if tag == 'tuple':
            return (tag, tuple(type_of(t) for t in value['types']))
        if tag == 'record':
            return (tag, tuple((f['name'], type_of(f['type'])) for f in value['fields']))
        if tag in ('enum', 'flags'):
            members = value['cases'] if tag == 'enum' else value['flags']
            return (tag, tuple(c['name'] for c in members))
        if tag == 'variant':
            return (tag, tuple((c['name'], type_of(c['type'])) for c in value['cases']))
        raise AssertionError(f'unrecognized import type: {tag}')

    def function_kind(kind):
        if isinstance(kind, str):
            return kind
        tag, resource = next(iter(kind.items()))
        return (tag, type_of(resource))

    return (
        {member: type_of(ref) for member, ref in interface['types'].items()},
        {member: (function_kind(func['kind']),
                  tuple((p['name'], type_of(p['type'])) for p in func['params']),
                  type_of(func.get('result')))
         for member, func in interface['functions'].items()},
    )


def assert_component_imports(component):
    imports = component_imports(wasm_tools('component', 'wit', component))
    require_imports(imports, ALLOWED_IMPORTS, 'decoded component')
    binary_imports = top_level_imports(wasm_tools('print', component))
    require_imports(binary_imports, ALLOWED_IMPORTS, 'binary component')
    built = json.loads(wasm_tools('component', 'wit', '--json', component))
    expected = json.loads(wasm_tools('component', 'wit', '--json', os.path.join(ROOT, 'wit')))
    for name in sorted(ALLOWED_IMPORTS):
        try:
            actual_types, actual_funcs = interface_types(built, name)
            expected_types, expected_funcs = interface_types(expected, name)
            for kind, actual, allowed in (('type', actual_types, expected_types),
                                          ('function', actual_funcs, expected_funcs)):
                for member, signature in actual.items():
                    assert allowed.get(member) == signature, (
                        f'binary component import type differs: {name}.{member} ({kind})')
        except (KeyError, IndexError, TypeError, ValueError) as exc:
            raise AssertionError(f'unrecognized binary component import type: {name}') from exc


def serve(folder=ROOT):
    try:
        out = subprocess.run(['watane-dev', 'serve', '--json', '--dir', folder],
                             text=True, capture_output=True, check=True)
    except subprocess.CalledProcessError as exc:
        output = exc.stdout or exc.stderr or ''
        try:
            result = json.loads(output.splitlines()[-1])
            errors = result.get('errors', [])
        except (json.JSONDecodeError, IndexError, AttributeError):
            errors = output
        raise AssertionError('serve failed: ' + json.dumps(errors)[:2000]) from exc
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
    got = call(preview, 'script.put', {'host': 'api.typesafe.ai', 'answer': answer}, 'gateway')
    assert got == {'ok': 'set api.typesafe.ai'}, got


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
    preview = serve()
    try:
        for c12, c8, retry_sends in causes:
            gateway_answer(preview, {'fail': c12})
            step = {'call': 'judge.judge', 'args': request('retry-' + c12),
                    'returns': {'err': c8}}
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
            seen = call(preview, 'activity.read')['ok']['last-problem']
            expected = ('the judge answered 400' if label == 'non-200'
                        else "the judge's answer was unreadable")
            assert seen == expected, (label, seen)
            gateway_answer(preview, respond({'answers': {
                'holds': {'noul': 0.75}, 'item_1': {'noul': 0.9}}}))
            run_step(preview, label + ' replay', step)
        finally:
            stop()
    print('preview gateway: Jev failures recorded before their C8 reply')


GOOD = respond({'answers': {'holds': {'noul': 0.75}, 'item_1': {'noul': 0.9}}})
OK = {'ok': {'stance': 'supports', 'score': 0.75,
             'reasons': [{'text': 'The schedule says open', 'basis-ids': ['source-1']}]}}


def regress_S453_replay_keeps_failure_notice():
    # F-SEE-1: replaying a stored verdict cannot erase a later failure notice.
    pv = serve()
    try:
        gateway_answer(pv, GOOD)
        run_step(pv, 'kept', {'call': 'judge.judge', 'args': request('kept'), 'returns': OK})
        gateway_answer(pv, respond({'detail': 'bad request'}, 400))
        run_step(pv, 'failed', {'call': 'judge.judge', 'args': request('failed'),
                                'returns': {'err': 'judge-unavailable'}})
        run_step(pv, 'kept replay', {'call': 'judge.judge', 'args': request('kept'), 'returns': OK})
        assert call(pv, 'activity.read')['ok']['last-problem'] == 'the judge answered 400'
    finally:
        stop()


def regress_S355_success_clears_notice_and_retry_sends_once():
    # F-JDG-3 / F-SEE-1: a fixed credential permits one send and clears the old notice.
    pv = serve()
    try:
        gateway_answer(pv, {'fail': 'missing-credential'})
        run_step(pv, 'na', {'call': 'judge.judge', 'args': request('na'),
                            'returns': {'err': 'no-account'}})
        gateway_answer(pv, GOOD)
        run_step(pv, 'na retry', {'call': 'judge.judge', 'args': request('na'), 'returns': OK})
        gateway_answer(pv, respond({'answers': {
            'holds': {'noul': 0.25}, 'item_1': {'noul': 0.1}}}))
        run_step(pv, 'na repeat', {'call': 'judge.judge', 'args': request('na'), 'returns': OK})
        ov = call(pv, 'activity.read')['ok']
        assert ov['last-problem'] is None, ov
        assert [(c['caller'], c['recent'], c['open']) for c in ov['callers']] == [('page', 1, 0)], ov
    finally:
        stop()


def regress_S453_full_share_notice_reaches_page():
    # F-SEE-1: share-full remains visible even after many successful calls.
    with open(os.path.join(ROOT, 'fake', 'tests', 'state_full.json')) as f:
        steps = json.load(f)['steps']
    answers = {'holds': {'noul': 0.75}}
    answers.update({f'item_{i}': {'noul': 0.9} for i in range(1, 33)})
    pv = serve()
    try:
        gateway_answer(pv, respond({'answers': answers}))
        for i, step in enumerate(steps[:-1]):
            assert 'ok' in call(pv, step['call'], step['args']), i
        run_step(pv, 'full share', steps[-1])
        assert call(pv, 'activity.read')['ok']['last-problem'] == 'share-full'
    finally:
        stop()


def manifests():
    # F-KEY-1 / P26: this mod has a scoped gateway call and no credential-reading import.
    try:
        with open(os.path.join(ROOT, 'mod.toml'), 'rb') as f:
            manifest = tomllib.load(f)
    except tomllib.TOMLDecodeError as exc:
        raise AssertionError(f'unexpected request_scopes or invalid mod.toml: {exc}') from exc
    assert manifest.get('request_scopes') == {'mods:gateway/send': 'api.typesafe.ai'}, (
        f'unexpected request_scopes: {manifest.get("request_scopes")}')
    assert 'judge' not in manifest, 'unexpected judge setting'
    assert 'http' not in manifest, 'unexpected http setting'
    # F2.1: only the gateway may carry Jev requests; adding another direct import
    # changes this boundary even if no code calls it yet. Inspect the resolved world,
    # decoded component and binary imports so all three surfaces stay within scope.
    assert_declared_imports(os.path.join(ROOT, 'wit'))
    assert_component_imports(os.path.join(ROOT, 'logic.wasm'))
    fake = os.path.join(ROOT, 'fake')
    try:
        with open(os.path.join(fake, 'mod.toml'), 'rb') as f:
            fake_manifest = tomllib.load(f)
    except tomllib.TOMLDecodeError as exc:
        raise AssertionError(f'invalid fake/mod.toml: {exc}') from exc
    assert 'request_scopes' not in fake_manifest, 'fake has unexpected request_scopes'
    fake_imports = declared_imports(os.path.join(fake, 'wit'))
    assert not any(name.startswith('mods:gateway/') for name in fake_imports), (
        f'fake imports gateway: {fake_imports}')


def main():
    # watane-dev rejects links anywhere in the mod; npm ci creates them here.
    ui_modules = os.path.join(ROOT, 'ui-src', 'node_modules')
    removed_modules = False
    if os.path.islink(ui_modules):
        os.unlink(ui_modules)
        removed_modules = True
    elif os.path.isdir(ui_modules):
        shutil.rmtree(ui_modules)
        removed_modules = True
    if removed_modules:
        print('preview removed ui-src/node_modules to avoid mod symlinks', file=sys.stderr)
    contract_file('contract')
    manifests()
    contract_file('unsettled')
    error_cases()
    model_failures()
    regress_S453_replay_keeps_failure_notice()
    regress_S355_success_clears_notice_and_retry_sends_once()
    regress_S453_full_share_notice_reaches_page()


if __name__ == '__main__':
    main()
