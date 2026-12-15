"""F-KEY-1 (TECHNICAL 4): the binary import guard checks imported instance types."""
import os
import subprocess
import tempfile
import unittest

import preview_judge


class AdvS551(unittest.TestCase):
    def test_adv_S551_swapped_resource_handle_is_refused(self):
        original = os.path.join(preview_judge.ROOT, 'logic.wasm')
        wat = preview_judge.wasm_tools('print', original)
        old = ('(alias export $wasi:cli/terminal-output@0.3.0 "terminal-output" '
               '(type $terminal-output (;19;)))')
        new = ('(alias export $wasi:cli/terminal-input@0.3.0 "terminal-input" '
               '(type $terminal-output (;19;)))')
        self.assertEqual(wat.count(old), 1)
        with tempfile.TemporaryDirectory() as tmp:
            component = os.path.join(tmp, 'swapped-resource.wasm')
            subprocess.run(['wasm-tools', 'parse', '-', '-o', component],
                           input=wat.replace(old, new, 1), text=True,
                           capture_output=True, check=True)
            subprocess.run(['wasm-tools', 'validate', component], check=True)
            self.assertEqual(preview_judge.top_level_imports(
                preview_judge.wasm_tools('print', component)),
                preview_judge.top_level_imports(wat))
            with self.assertRaisesRegex(AssertionError, 'wasi:cli/terminal-stdout@0.3.0'):
                preview_judge.assert_component_imports(component)


if __name__ == '__main__':
    unittest.main()
