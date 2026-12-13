"""F-KEY-1: the effective component import set stays within the gateway path."""
import unittest
from unittest.mock import patch

import preview_judge


BASE = ('world root {\n' + '\n'.join(
    f'  import {name};' for name in sorted(preview_judge.ALLOWED_IMPORTS)) + '\n}')


class ImportGuardTests(unittest.TestCase):
    def test_ac1_uses_built_component(self):
        with patch.object(preview_judge.subprocess, 'run') as run:
            run.return_value.stdout = BASE
            preview_judge.assert_component_imports('logic.wasm')
            run.assert_called_once_with(
                ['wasm-tools', 'component', 'wit', 'logic.wasm'],
                capture_output=True, text=True, check=True)

    def test_ac2_rejects_include(self):
        with self.assertRaises(AssertionError):
            preview_judge.component_imports(BASE + '\ninclude other-world;')

    def test_ac2_rejects_named_and_multiline_extra_import(self):
        wit = BASE + '\nimport forbidden:\n wasi:filesystem/types@0.2.0;'
        with patch.object(preview_judge.subprocess, 'run') as run:
            run.return_value.stdout = wit
            with self.assertRaises(AssertionError):
                preview_judge.assert_component_imports('logic.wasm')

    def test_ac2_rejects_raw_extern_in_compiled_component(self):
        wit = BASE + '\nimport wasi:cli/environment@0.2.0;'
        with patch.object(preview_judge.subprocess, 'run') as run:
            run.return_value.stdout = wit
            with self.assertRaises(AssertionError):
                preview_judge.assert_component_imports('logic.wasm')


if __name__ == '__main__':
    unittest.main()
