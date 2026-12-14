"""Preview tool failures retain useful causes (F-KEY-1, F-TRY-1)."""
import json
import subprocess
import unittest
from unittest.mock import patch

import preview_judge


class PreviewHelpersS509(unittest.TestCase):
    def test_ac3_wrong_wasm_tools_version_is_clear(self):
        version = subprocess.CompletedProcess(['wasm-tools', '--version'], 0,
                                              stdout='wasm-tools 1.263.0\n', stderr='')
        with patch.object(preview_judge.subprocess, 'run', return_value=version) as run:
            with self.assertRaisesRegex(preview_judge.WasmToolsError, '1.264.0'):
                preview_judge.wasm_tools('print', 'logic.wasm')
        run.assert_called_once()

    def test_ac3_S517_wasm_tools_failure_keeps_stderr(self):
        version = subprocess.CompletedProcess(['wasm-tools', '--version'], 0,
                                              stdout='wasm-tools 1.264.0\n', stderr='')
        failure = subprocess.CalledProcessError(1, ['wasm-tools', 'print'],
                                                output='', stderr='bad component')
        with patch.object(preview_judge.subprocess, 'run', side_effect=[version, failure]):
            with self.assertRaisesRegex(preview_judge.WasmToolsError, 'bad component'):
                preview_judge.wasm_tools('print', 'logic.wasm')

    def test_ac3_serve_refusal_keeps_reason(self):
        refusal = {'ok': False, 'errors': [{'code': 'mod.symlink',
                                           'message': 'ui-src/node_modules contains a symlink'}]}
        failure = subprocess.CalledProcessError(1, ['watane-dev'],
                                                output=json.dumps(refusal) + '\n', stderr='')
        with patch.object(preview_judge.subprocess, 'run', side_effect=failure):
            with self.assertRaisesRegex(AssertionError, 'mod.symlink'):
                preview_judge.serve('/example')

    def test_ac3_serve_non_json_fallback(self):
        failure = subprocess.CalledProcessError(1, ['watane-dev'],
                                                output='plain failure\n', stderr='')
        with patch.object(preview_judge.subprocess, 'run', side_effect=failure):
            with self.assertRaisesRegex(AssertionError, 'plain failure'):
                preview_judge.serve('/example')

    def test_ac3_version_with_trailing_build_text(self):
        version = subprocess.CompletedProcess(['wasm-tools', '--version'], 0,
                                              stdout='wasm-tools 1.264.0 (build detail)\n', stderr='')
        result = subprocess.CompletedProcess(['wasm-tools', 'print'], 0, stdout='ok', stderr='')
        with patch.object(preview_judge.subprocess, 'run', side_effect=[version, result]):
            self.assertEqual(preview_judge.wasm_tools('print'), 'ok')
