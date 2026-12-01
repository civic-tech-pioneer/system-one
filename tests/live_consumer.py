"""Exercise C8 through a real preview host, including a withdrawn Call grant."""
import json
import subprocess
import time
import urllib.request

FIXTURE = 'tests/fixtures/consumer'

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
    origin = preview['pages'][0]['url'].rstrip('/')
    port = preview['mcp']['url'].split(':')[2].split('/')[0]
    req = urllib.request.Request('http://localhost:' + port + '/call',
                                 json.dumps({'fn': name, 'args': args}).encode(),
                                 headers={'Host': 'system-one.localhost:' + port,
                                          'Origin': origin, 'Content-Type': 'application/json'})
    return json.load(urllib.request.urlopen(req))

def main():
    preview = None
    try:
        output = subprocess.check_output(['watane-dev', 'serve', '--json', '--dir', FIXTURE], text=True)
        preview = json.loads(output.splitlines()[-1])['result']
        own = page(preview, 'judge.start', {'request': {'id': 'live-1', 'claim': 'The bridge is safe',
            'basis': [{'id': 'inspection', 'text': 'Inspection found damage',
                       'bearing': 'against', 'answered-by-asker': False}], 'context': None}})
        assert own['value'] == {'ok': 'live-1'}, own
        assert value(call(preview, 'start', {'id': 'live-1'})) is True
        for _ in range(80):
            if value(call(preview, 'read-result')) == 'Stance::Supports':
                break
            time.sleep(0.05)
        else:
            raise AssertionError('consumer timer did not read the judge verdict: ' + repr(call(preview, 'read-result')))
        assert value(call(preview, 'withdraw')) is True
        denied = call(preview, 'start', {'id': 'live-denied'})
        assert denied['result'].get('isError'), denied
        assert 'not_granted' in str(denied) or 'not granted' in str(denied), denied
        print('live consumer: timer read and host grant refusal passed')
    finally:
        if preview is not None:
            subprocess.run(['watane-dev', 'serve', '--stop', '--dir', FIXTURE], check=True,
                           stdout=subprocess.DEVNULL)

if __name__ == '__main__':
    main()
