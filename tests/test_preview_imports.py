"""F-KEY-1: the declared and compiled imports stay within the gateway path."""
import os
import shutil
import subprocess
import tempfile
import unittest

import preview_judge
from test_adv_S505 import component_with


class ImportGuardTests(unittest.TestCase):
    def test_ac1_uses_built_component(self):
        preview_judge.assert_component_imports(os.path.join(preview_judge.ROOT, 'logic.wasm'))

    def test_ac1_f_key_1_rejects_allowed_name_with_wrong_instance_type(self):
        original = os.path.join(preview_judge.ROOT, 'logic.wasm')
        wat = subprocess.run(['wasm-tools', 'print', original], text=True,
                             capture_output=True, check=True).stdout
        old = '(field "method" string)'
        self.assertEqual(wat.count(old), 1)
        with tempfile.TemporaryDirectory() as tmp:
            component = os.path.join(tmp, 'wrong-type.wasm')
            subprocess.run(['wasm-tools', 'parse', '-', '-o', component],
                           input=wat.replace(old, '(field "method" u8)', 1),
                           text=True, capture_output=True, check=True)
            # The allowed import names are unchanged; only the gateway instance type differs.
            self.assertEqual(preview_judge.top_level_imports(
                preview_judge.wasm_tools('print', component)),
                preview_judge.top_level_imports(wat))
            with self.assertRaisesRegex(AssertionError, 'mods:gateway/send@0.1.0'):
                preview_judge.assert_component_imports(component)

    def test_ac2_rejects_resolved_include(self):
        with tempfile.TemporaryDirectory() as tmp:
            wit = os.path.join(tmp, 'wit')
            shutil.copytree(os.path.join(preview_judge.ROOT, 'wit'), wit)
            world = os.path.join(wit, 'world.wit')
            with open(world) as f:
                original = f.read()
            changed = original.replace(
                'world system-one {',
                'world extra { import watane:host/host-info@0.2.0; }\n'
                'world system-one { include extra;')
            with open(world, 'w') as f:
                f.write(changed)
            with self.assertRaisesRegex(AssertionError, 'host-info'):
                preview_judge.assert_declared_imports(wit)

    def test_ac2_rejects_named_inline_interface(self):
        with tempfile.TemporaryDirectory() as tmp:
            wit = os.path.join(tmp, 'wit')
            shutil.copytree(os.path.join(preview_judge.ROOT, 'wit'), wit)
            world = os.path.join(wit, 'world.wit')
            with open(world) as f:
                original = f.read()
            changed = original.replace(
                '  import mods:gateway/send@0.1.0;',
                '  import mods:gateway/send@0.1.0;\n'
                '  import danger: interface { read: func(); }')
            with open(world, 'w') as f:
                f.write(changed)
            with self.assertRaisesRegex(AssertionError, 'inline world import'):
                preview_judge.assert_declared_imports(wit)

    def test_ac2_rejects_raw_component_function_import(self):
        with tempfile.TemporaryDirectory() as tmp:
            component = component_with('\n  (import "raw-extern" (func))', tmp)
            with self.assertRaisesRegex(AssertionError, 'raw-extern'):
                preview_judge.assert_component_imports(component)


if __name__ == '__main__':
    unittest.main()
