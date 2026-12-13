"""F-KEY-1: the declared and compiled imports stay within the gateway path."""
import os
import shutil
import tempfile
import unittest

import preview_judge
from test_adv_S505 import component_with


class ImportGuardTests(unittest.TestCase):
    def test_ac1_uses_built_component(self):
        preview_judge.assert_component_imports(os.path.join(preview_judge.ROOT, 'logic.wasm'))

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
