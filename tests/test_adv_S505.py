"""Real component fixtures for imports omitted by decoded WIT (F-KEY-1)."""
import os
import subprocess
import tempfile
import unittest

import preview_judge


def component_with(extra, folder):
    original = os.path.join(preview_judge.ROOT, 'logic.wasm')
    wat = subprocess.run(['wasm-tools', 'print', original], text=True,
                         capture_output=True, check=True).stdout.rstrip()
    assert wat.endswith(')')
    changed = os.path.join(folder, 'changed.wasm')
    subprocess.run(['wasm-tools', 'parse', '-', '-o', changed], input=wat[:-1] + extra + '\n)\n',
                   text=True, capture_output=True, check=True)
    return changed


class AdversaryS505(unittest.TestCase):
    def test_adv_S505_world_resource_functions_hidden(self):
        resource = '''
  (import "vault" (type $vault-extra (sub resource)))
  (type $extra-func (func))
  (import "[static]vault.read-key" (func (type $extra-func)))'''
        with tempfile.TemporaryDirectory() as tmp:
            component = component_with(resource, tmp)
            with self.assertRaisesRegex(AssertionError, 'read-key'):
                preview_judge.assert_component_imports(component)

    def test_adv_S505_core_module_and_component_imports_hidden(self):
        for extra in ('(import "raw-core" (core module))',
                      '(import "raw-component" (component))'):
            with self.subTest(extra=extra), tempfile.TemporaryDirectory() as tmp:
                component = component_with('\n  ' + extra, tmp)
                with self.assertRaisesRegex(AssertionError, 'raw-core|raw-component'):
                    preview_judge.assert_component_imports(component)
