# Live C8 consumer fixture

From the System One repository root, run `watane-dev serve --json --dir tests/fixtures/consumer`.
The preview installs System One as the local provider, grants the consumer
`Call { interface: mods:system-one/judge@0.1.0, provider: local/system-one }`,
and exposes `judge-consumer_probe_start` through its MCP preview. `probe.start`
asks the judge and arms the consumer's timer; `probe.read-result` reads the
result stored by the timer callback: the verdict as advice in the consumer's own voice
("My judge thinks ... That is advice; I approve nothing on it.", F-JDG-4). `probe.withdraw` removes its Call grant;
the next `probe.start` is refused by the host. `python3 tests/live_consumer.py`
runs this journey and stops the preview.
